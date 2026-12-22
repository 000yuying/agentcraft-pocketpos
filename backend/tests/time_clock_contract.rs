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
async fn time_clock_responses_match_documented_schemas(app: Application) -> laravel::Result<()> {
    let manager = create!(User {
        name: "manager",
        email: "manager",
        role: "manager",
        password: "test-password-only"
    })
    .await?;
    let punch = |key: &str, kind: &str, time: &str| {
        json!({"request_key": key, "kind": kind, "device_code": "POS-01",
            "occurred_at": format!("2026-12-22T{time}Z")})
    };
    for (key, kind, time) in [("a", "clock_in", "07:00:00"), ("b", "clock_out", "08:00:00")] {
        let response = app
            .post("/pos-time-clock")
            .acting_as(&manager)
            .json(punch(key, kind, time))
            .await;
        response.assert_ok();
        assert_response("/pos-time-clock", "post", "200", &response.json());
    }
    let status = app.get("/pos-time-clock").acting_as(&manager).await;
    status.assert_ok();
    assert_response("/pos-time-clock", "get", "200", &status.json());
    let by_id = app
        .get(format!("/pos-time-clock/users/{}", manager.id))
        .acting_as(&manager)
        .await;
    by_id.assert_ok();
    assert_response("/pos-time-clock/users/{user}", "get", "200", &by_id.json());
    let spec_value = spec();
    let allowed = spec_value["components"]["schemas"]["TimeClockStatus"]["properties"]["state"]["enum"]
        .as_array()
        .unwrap();
    assert!(allowed.contains(&status.json()["state"]), "state 不在契約列舉內");
    let conflict = app
        .post("/pos-time-clock")
        .acting_as(&manager)
        .json(punch("a", "clock_in", "07:00:01"))
        .await;
    conflict.assert_status(409);
    assert_response("/pos-time-clock", "post", "409", &conflict.json());
    let invalid = app.post("/pos-time-clock").acting_as(&manager).json(json!({})).await;
    invalid.assert_status(422);
    // 檢查器不支援 additionalProperties，422 與班次契約測試相同只核對必填欄位。
    let spec = spec();
    for field in spec["components"]["schemas"]["ValidationError"]["required"]
        .as_array()
        .unwrap()
    {
        assert!(invalid.json().get(field.as_str().unwrap()).is_some());
    }
    Ok(())
}
