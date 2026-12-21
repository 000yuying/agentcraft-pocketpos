use app::models::User;
use laravel::model::create;
use laravel::testing::TestResponse;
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

fn assert_response(path: &str, method: &str, status: u16, response: TestResponse) -> Value {
    response.assert_status(status);
    let spec = spec();
    let schema = &spec["paths"][path][method]["responses"][status.to_string()]["content"]["application/json"]["schema"];
    let body: Value = response.json();
    assert_schema(&spec, schema, &body);
    body
}

#[laravel::test]
async fn catalog_api_responses_match_documented_schemas(app: Application) -> laravel::Result<()> {
    let owner = create!(User {
        name: "owner",
        email: "owner",
        role: "owner",
        password: "test-password-only"
    })
    .await?;
    let category = assert_response(
        "/pos-categories",
        "post",
        200,
        app.post("/pos-categories")
            .acting_as(&owner)
            .json(json!({"name": "咖啡"}))
            .await,
    )["id"]
        .as_i64()
        .unwrap();
    assert_response(
        "/pos-categories",
        "get",
        200,
        app.get("/pos-categories").acting_as(&owner).await,
    );
    assert_response(
        "/pos-categories/{category}",
        "put",
        200,
        app.put(format!("/pos-categories/{category}"))
            .acting_as(&owner)
            .json(json!({"name": "茶飲"}))
            .await,
    );
    assert_response(
        "/pos-category-order",
        "put",
        200,
        app.put("/pos-category-order")
            .acting_as(&owner)
            .json(json!({"category_ids": [category]}))
            .await,
    );
    let product = assert_response(
        "/pos-products",
        "post",
        200,
        app.post("/pos-products")
            .acting_as(&owner)
            .json(json!({"request_key": "tea", "category_id": category, "name": "紅茶", "price": 35}))
            .await,
    )["id"]
        .as_i64()
        .unwrap();
    for (price, effective) in [(40, "now"), (45, "tomorrow")] {
        assert_response(
            "/pos-products/{product}/prices",
            "post",
            200,
            app.post(format!("/pos-products/{product}/prices"))
                .acting_as(&owner)
                .json(json!({"price": price, "effective": effective}))
                .await,
        );
    }
    assert_response(
        "/pos-products",
        "get",
        200,
        app.get("/pos-products").acting_as(&owner).await,
    );
    assert_response(
        "/pos-products/{product}",
        "get",
        200,
        app.get(format!("/pos-products/{product}")).acting_as(&owner).await,
    );
    assert_response(
        "/pos-products/{product}",
        "put",
        200,
        app.put(format!("/pos-products/{product}"))
            .acting_as(&owner)
            .json(json!({"category_id": category, "name": "紅茶", "barcode": "1", "on_sale": false}))
            .await,
    );
    assert_response(
        "/pos-categories/{category}",
        "delete",
        409,
        app.delete(format!("/pos-categories/{category}"))
            .acting_as(&owner)
            .header("accept", "application/json")
            .await,
    );
    assert_response(
        "/pos-products/{product}",
        "delete",
        200,
        app.delete(format!("/pos-products/{product}")).acting_as(&owner).await,
    );
    assert_response(
        "/pos-categories/{category}",
        "delete",
        200,
        app.delete(format!("/pos-categories/{category}"))
            .acting_as(&owner)
            .await,
    );
    let spec = spec();
    let invalid = app.post("/pos-products").acting_as(&owner).json(json!({})).await;
    invalid.assert_status(422);
    for field in spec["components"]["schemas"]["ValidationError"]["required"]
        .as_array()
        .unwrap()
    {
        assert!(invalid.json().get(field.as_str().unwrap()).is_some());
    }
    Ok(())
}
