use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

fn spec() -> Value {
    serde_json::from_str(include_str!("../../docs/api/openapi.json")).unwrap()
}

// 僅核對此功能回應會使用的 schema 子集；不是完整 OpenAPI 語意驗證器。
fn assert_schema(spec: &Value, schema: &Value, value: &Value) {
    if let Some(reference) = schema["$ref"].as_str() {
        assert_schema(spec, spec.pointer(reference.strip_prefix('#').unwrap()).unwrap(), value);
        return;
    }
    if let Some(types) = schema["type"].as_array() {
        if value.is_null() {
            assert!(types.iter().any(|kind| kind == "null"));
            return;
        }
        let mut nonnull = schema.clone();
        nonnull["type"] = types.iter().find(|kind| *kind != "null").unwrap().clone();
        assert_schema(spec, &nonnull, value);
        return;
    }
    match schema["type"].as_str().unwrap() {
        "object" => {
            let object = value.as_object().expect("契約要求物件");
            for field in schema["required"].as_array().unwrap() {
                assert!(object.contains_key(field.as_str().unwrap()), "缺少欄位 {field}");
            }
            for (field, property) in schema["properties"].as_object().unwrap() {
                if let Some(value) = object.get(field) {
                    assert_schema(spec, property, value);
                }
            }
        }
        "array" => {
            for value in value.as_array().expect("契約要求陣列") {
                assert_schema(spec, &schema["items"], value);
            }
        }
        "integer" => {
            let number = value.as_i64().expect("契約要求有號 64 位元整數");
            assert!(number >= schema["minimum"].as_i64().unwrap());
            assert!(number <= schema["maximum"].as_i64().unwrap());
        }
        "string" => assert!(value.is_string()),
        other => panic!("尚未支援的契約型別 {other}"),
    }
}

fn assert_response(path: &str, method: &str, status: &str, value: &Value) {
    let spec = spec();
    let schema = &spec["paths"][path][method]["responses"][status]["content"]["application/json"]["schema"];
    assert_schema(&spec, schema, value);
}

#[laravel::test]
async fn shift_api_responses_match_documented_schemas(app: Application) -> laravel::Result<()> {
    let cashier = create!(User {
        name: "cashier",
        email: "cashier",
        role: "cashier",
        password: "test-password-only"
    })
    .await?;
    let opened = app
        .post("/pos-shifts")
        .acting_as(&cashier)
        .json(json!({"request_key":"contract", "opening_cash":0}))
        .await;
    opened.assert_ok();
    assert_response("/pos-shifts", "post", "200", &opened.json());
    let id = opened.json()["id"].as_i64().unwrap();
    let shifted = app.get(format!("/pos-shifts/{id}")).acting_as(&cashier).await;
    shifted.assert_ok();
    assert_response("/pos-shifts/{shift}", "get", "200", &shifted.json());
    let transaction = app
        .post(format!("/pos-shifts/{id}/transactions"))
        .acting_as(&cashier)
        .json(json!({"request_key":"cash", "cash_amount":10}))
        .await;
    transaction.assert_ok();
    assert_response("/pos-shifts/{shift}/transactions", "post", "200", &transaction.json());
    let transaction_id = transaction.json()["id"].as_i64().unwrap();
    let updated = app
        .put(format!("/pos-shifts/{id}/transactions/{transaction_id}"))
        .acting_as(&cashier)
        .json(json!({"cash_amount":0}))
        .await;
    updated.assert_ok();
    assert_response(
        "/pos-shifts/{shift}/transactions/{transaction}",
        "put",
        "200",
        &updated.json(),
    );
    let close = app
        .post(format!("/pos-shifts/{id}/close"))
        .acting_as(&cashier)
        .json(json!({"counts":[]}))
        .await;
    close.assert_ok();
    assert_response("/pos-shifts/{shift}/close", "post", "200", &close.json());
    let fetched = app.get(format!("/pos-shifts/{id}/close")).acting_as(&cashier).await;
    fetched.assert_ok();
    assert_response("/pos-shifts/{shift}/close", "get", "200", &fetched.json());
    let locked = app
        .put(format!("/pos-shifts/{id}/transactions/{transaction_id}"))
        .acting_as(&cashier)
        .json(json!({"cash_amount":1}))
        .await;
    locked.assert_status(409);
    assert_response(
        "/pos-shifts/{shift}/transactions/{transaction}",
        "put",
        "409",
        &locked.json(),
    );
    let invalid = app.post("/pos-shifts").acting_as(&cashier).json(json!({})).await;
    invalid.assert_status(422);
    let spec = spec();
    let validation = &spec["components"]["schemas"]["ValidationError"];
    assert!(invalid.json()["message"].is_string());
    assert!(invalid.json()["errors"].is_object());
    for field in validation["required"].as_array().unwrap() {
        assert!(invalid.json().get(field.as_str().unwrap()).is_some());
    }
    Ok(())
}
