use app::models::User;
use laravel::testing::prelude::*;
use laravel::{db, model::create};
use serde_json::Value;

async fn user(account: &str, role: &str) -> laravel::Result<User> {
    create!(User {
        name: account,
        email: account,
        role: role,
        password: "test-password-only"
    })
    .await
}

async fn open(app: &Application, user: &User, key: &str) -> i64 {
    let response = app
        .post("/pos-shifts")
        .acting_as(user)
        .json(json!({"request_key": key, "opening_cash": 100}))
        .await;
    response.assert_ok();
    response.json()["id"].as_i64().unwrap()
}

async fn day_close(app: &Application, user: &User, shift: i64) {
    app.post(format!("/pos-shifts/{shift}/close"))
        .acting_as(user)
        .json(json!({"counts": [{"denomination": 100, "quantity": 1}]}))
        .await
        .assert_ok();
}

#[laravel::test]
async fn end_is_rejected_until_day_close_and_then_idempotent(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier-a", "cashier").await?;
    let shift = open(&app, &cashier, "open-a").await;

    let status = app.get(format!("/pos-shifts/{shift}/end")).acting_as(&cashier).await;
    status.assert_ok();
    assert_eq!(status.json()["can_end"], false);
    assert_eq!(status.json()["missing"], json!(["shift_close"]));
    assert!(status.json()["ended_at"].is_null());

    app.post(format!("/pos-shifts/{shift}/end"))
        .acting_as(&cashier)
        .json(json!({}))
        .await
        .assert_status(409);
    app.assert_database_count("shift_ends", 0).await;

    day_close(&app, &cashier, shift).await;
    let status = app.get(format!("/pos-shifts/{shift}/end")).acting_as(&cashier).await;
    assert_eq!(status.json()["can_end"], true);
    assert_eq!(status.json()["missing"], json!([]));

    let first = app
        .post(format!("/pos-shifts/{shift}/end"))
        .acting_as(&cashier)
        .json(json!({}))
        .await;
    first.assert_ok();
    assert_eq!(first.json()["ended_by"], cashier.id);
    let again = app
        .post(format!("/pos-shifts/{shift}/end"))
        .acting_as(&cashier)
        .json(json!({}))
        .await;
    again.assert_ok();
    assert_eq!(again.json(), first.json());
    app.assert_database_count("shift_ends", 1).await;

    let status = app.get(format!("/pos-shifts/{shift}/end")).acting_as(&cashier).await;
    assert_eq!(status.json()["can_end"], false);
    assert_eq!(status.json()["ended_at"], first.json()["ended_at"]);
    Ok(())
}

#[laravel::test]
async fn end_enforces_ownership_authentication_and_missing_shift(app: Application) -> laravel::Result<()> {
    let owner = user("cashier-b", "cashier").await?;
    let other = user("cashier-c", "cashier").await?;
    let manager = user("manager-a", "manager").await?;
    let shift = open(&app, &owner, "open-b").await;
    day_close(&app, &owner, shift).await;

    app.post(format!("/pos-shifts/{shift}/end"))
        .acting_as(&other)
        .json(json!({}))
        .await
        .assert_status(403);
    app.get(format!("/pos-shifts/{shift}/end"))
        .acting_as(&other)
        .await
        .assert_status(403);
    app.post(format!("/pos-shifts/{shift}/end"))
        .json(json!({}))
        .await
        .assert_status(401);
    app.post("/pos-shifts/999999/end")
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_status(404);
    app.assert_database_count("shift_ends", 0).await;

    let ended = app
        .post(format!("/pos-shifts/{shift}/end"))
        .acting_as(&manager)
        .json(json!({}))
        .await;
    ended.assert_ok();
    assert_eq!(ended.json()["ended_by"], manager.id);
    Ok(())
}

#[laravel::test]
async fn database_rejects_end_without_day_close(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier-d", "cashier").await?;
    let shift = open(&app, &cashier, "open-d").await;
    let by = cashier.id;
    let now = laravel::now();
    let result = db::query!("INSERT INTO shift_ends (shift_id, ended_by, ended_at) VALUES ({shift}, {by}, {now})")
        .insert()
        .await;
    assert!(result.is_err());
    app.assert_database_count("shift_ends", 0).await;
    Ok(())
}

fn spec() -> Value {
    serde_json::from_str(include_str!("../../docs/api/openapi.json")).unwrap()
}

// 僅核對本功能回應用到的 schema 子集：型別、必填欄位、整數範圍與列舉。
fn assert_schema(schema: &Value, value: &Value) {
    if let Some(reference) = schema["$ref"].as_str() {
        assert_schema(spec().pointer(reference.strip_prefix('#').unwrap()).unwrap(), value);
        return;
    }
    if let Some(types) = schema["type"].as_array() {
        if value.is_null() {
            assert!(types.iter().any(|kind| kind == "null"));
            return;
        }
        let mut nonnull = schema.clone();
        nonnull["type"] = types.iter().find(|kind| *kind != "null").unwrap().clone();
        assert_schema(&nonnull, value);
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
                    assert_schema(property, value);
                }
            }
        }
        "array" => {
            for value in value.as_array().expect("契約要求陣列") {
                assert_schema(&schema["items"], value);
            }
        }
        "integer" => {
            let number = value.as_i64().expect("契約要求整數");
            assert!(number >= schema["minimum"].as_i64().unwrap());
            assert!(number <= schema["maximum"].as_i64().unwrap());
        }
        "boolean" => assert!(value.is_boolean()),
        "string" => {
            let text = value.as_str().expect("契約要求字串");
            if let Some(values) = schema["enum"].as_array() {
                assert!(values.iter().any(|allowed| allowed == text));
            }
        }
        other => panic!("尚未支援的契約型別 {other}"),
    }
}

fn assert_response(path: &str, method: &str, status: &str, value: &Value) {
    let spec = spec();
    let schema = &spec["paths"][path][method]["responses"][status]["content"]["application/json"]["schema"];
    assert!(schema.is_object(), "契約缺少 {method} {path} {status}");
    assert_schema(schema, value);
}

#[laravel::test]
async fn end_responses_match_documented_schemas(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier-e", "cashier").await?;
    let shift = open(&app, &cashier, "open-e").await;
    let path = "/pos-shifts/{shift}/end";

    let before = app.get(format!("/pos-shifts/{shift}/end")).acting_as(&cashier).await;
    assert_response(path, "get", "200", &before.json());
    let blocked = app
        .post(format!("/pos-shifts/{shift}/end"))
        .acting_as(&cashier)
        .json(json!({}))
        .await;
    blocked.assert_status(409);
    assert_response(path, "post", "409", &blocked.json());

    day_close(&app, &cashier, shift).await;
    let ended = app
        .post(format!("/pos-shifts/{shift}/end"))
        .acting_as(&cashier)
        .json(json!({}))
        .await;
    ended.assert_ok();
    assert_response(path, "post", "200", &ended.json());
    let after = app.get(format!("/pos-shifts/{shift}/end")).acting_as(&cashier).await;
    assert_response(path, "get", "200", &after.json());
    Ok(())
}
