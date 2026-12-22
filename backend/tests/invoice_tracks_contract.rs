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
        "boolean" => assert!(value.is_boolean()),
        other => panic!("尚未支援的契約型別 {other}"),
    }
}

fn assert_response(path: &str, method: &str, status: &str, value: &Value) {
    let spec = spec();
    let schema = &spec["paths"][path][method]["responses"][status]["content"]["application/json"]["schema"];
    assert_schema(&spec, schema, value);
}

#[laravel::test]
async fn invoice_track_responses_match_documented_schemas(app: Application) -> laravel::Result<()> {
    let manager = create!(User {
        name: "manager",
        email: "manager",
        role: "manager",
        password: "test-password-only"
    })
    .await?;
    let imported = app
        .post("/pos-invoice-tracks")
        .acting_as(&manager)
        .json(json!({"request_key":"contract", "track":"ZZ", "period":null, "start_number":1, "end_number":3}))
        .await;
    imported.assert_ok();
    assert_response("/pos-invoice-tracks", "post", "200", &imported.json());
    let id = imported.json()["id"].as_i64().unwrap();
    let number = app
        .post(format!("/pos-invoice-tracks/{id}/numbers"))
        .acting_as(&manager)
        .json(json!({"request_key":"n1"}))
        .await;
    number.assert_ok();
    assert_response("/pos-invoice-tracks/{track}/numbers", "post", "200", &number.json());
    for query in ["", "?low_threshold=5"] {
        let listed = app.get(format!("/pos-invoice-tracks{query}")).acting_as(&manager).await;
        listed.assert_ok();
        assert_response("/pos-invoice-tracks", "get", "200", &listed.json());
    }
    let overlap = app
        .post("/pos-invoice-tracks")
        .acting_as(&manager)
        .json(json!({"request_key":"other", "track":"ZZ", "start_number":2, "end_number":9}))
        .await;
    overlap.assert_status(409);
    assert_response("/pos-invoice-tracks", "post", "409", &overlap.json());
    let invalid = app
        .post("/pos-invoice-tracks")
        .acting_as(&manager)
        .json(json!({}))
        .await;
    invalid.assert_status(422);
    let spec = spec();
    for field in spec["components"]["schemas"]["ValidationError"]["required"]
        .as_array()
        .unwrap()
    {
        assert!(invalid.json().get(field.as_str().unwrap()).is_some());
    }
    Ok(())
}
