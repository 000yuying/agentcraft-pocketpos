use app::models::User;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

const DAY: &str = "2026-12-22T";

async fn user(account: &str, role: &str) -> laravel::Result<User> {
    create!(User {
        name: account,
        email: account,
        role: role,
        password: "test-password-only"
    })
    .await
}

fn punch(key: &str, kind: &str, time: &str) -> Value {
    json!({"request_key": key, "kind": kind, "device_code": "POS-01", "occurred_at": format!("{DAY}{time}Z")})
}

async fn send(app: &Application, user: &User, body: Value) -> TestResponse {
    app.post("/pos-time-clock").acting_as(user).json(body).await
}

#[laravel::test]
async fn full_day_flow_records_events_and_work_seconds(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let state = app.get("/pos-time-clock").acting_as(&cashier).await;
    state.assert_ok();
    assert_eq!(state.json()["state"], "off");
    assert_eq!(state.json()["allowed_actions"], json!(["clock_in"]));

    for (key, kind, time) in [
        ("a", "clock_in", "07:00:00"),
        ("b", "break_start", "10:30:00"),
        ("c", "break_end", "11:00:00"),
    ] {
        let response = send(&app, &cashier, punch(key, kind, time)).await;
        response.assert_ok();
        assert_eq!(response.json()["kind"], kind);
        assert_eq!(response.json()["device_code"], "POS-01");
        assert_eq!(response.json()["user_id"], cashier.id);
    }
    let working = app.get("/pos-time-clock").acting_as(&cashier).await.json();
    assert_eq!(working["state"], "working");
    assert_eq!(working["allowed_actions"], json!(["break_start", "clock_out"]));
    assert_eq!(working["completed_work_seconds"], 0);

    send(&app, &cashier, punch("d", "clock_out", "15:00:00"))
        .await
        .assert_ok();
    let done = app.get("/pos-time-clock").acting_as(&cashier).await.json();
    assert_eq!(done["state"], "off");
    // 08:00 在班，扣掉 30 分鐘休息。
    assert_eq!(done["completed_work_seconds"], 8 * 3600 - 1800);
    assert_eq!(done["events"].as_array().unwrap().len(), 4);

    // 下班後可再上班（分段班），已完成工時不變。
    send(&app, &cashier, punch("e", "clock_in", "18:00:00"))
        .await
        .assert_ok();
    let again = app.get("/pos-time-clock").acting_as(&cashier).await.json();
    assert_eq!(again["state"], "working");
    assert_eq!(again["completed_work_seconds"], 8 * 3600 - 1800);
    Ok(())
}

#[laravel::test]
async fn same_key_replays_and_different_content_conflicts(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let first = send(&app, &cashier, punch("k", "clock_in", "07:00:00")).await;
    first.assert_ok();
    let replay = send(&app, &cashier, punch("k", "clock_in", "07:00:00")).await;
    replay.assert_ok();
    assert_eq!(first.json()["id"], replay.json()["id"]);
    assert_eq!(first.json()["occurred_at"], replay.json()["occurred_at"]);
    app.assert_database_count("time_clock_events", 1).await;

    send(&app, &cashier, punch("k", "clock_in", "07:00:01"))
        .await
        .assert_status(409);
    send(&app, &cashier, punch("k", "break_start", "07:00:00"))
        .await
        .assert_status(409);
    let mut other_device = punch("k", "clock_in", "07:00:00");
    other_device["device_code"] = json!("POS-02");
    send(&app, &cashier, other_device).await.assert_status(409);
    app.assert_database_count("time_clock_events", 1).await;
    Ok(())
}

#[laravel::test]
async fn invalid_transitions_are_rejected_without_writing(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    for kind in ["break_start", "break_end", "clock_out"] {
        send(&app, &cashier, punch(kind, kind, "07:00:00"))
            .await
            .assert_status(409);
    }
    send(&app, &cashier, punch("in", "clock_in", "07:00:00"))
        .await
        .assert_ok();
    send(&app, &cashier, punch("in2", "clock_in", "07:01:00"))
        .await
        .assert_status(409);
    send(&app, &cashier, punch("be", "break_end", "07:02:00"))
        .await
        .assert_status(409);
    send(&app, &cashier, punch("bs", "break_start", "07:03:00"))
        .await
        .assert_ok();
    // 休息中不可直接下班，也不可重複開始休息。
    send(&app, &cashier, punch("out", "clock_out", "07:04:00"))
        .await
        .assert_status(409);
    send(&app, &cashier, punch("bs2", "break_start", "07:04:00"))
        .await
        .assert_status(409);
    app.assert_database_count("time_clock_events", 2).await;
    Ok(())
}

#[laravel::test]
async fn validation_failures_return_422(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    send(&app, &cashier, punch("in", "clock_in", "07:00:00"))
        .await
        .assert_ok();
    let mut unknown = punch("x", "lunch", "07:01:00");
    unknown["kind"] = json!("lunch");
    send(&app, &cashier, unknown).await.assert_status(422);
    send(&app, &cashier, punch("early", "break_start", "06:59:59"))
        .await
        .assert_status(422);
    let mut long_device = punch("device", "break_start", "07:05:00");
    long_device["device_code"] = json!("D".repeat(65));
    send(&app, &cashier, long_device).await.assert_status(422);
    let mut long_key = punch("k", "break_start", "07:05:00");
    long_key["request_key"] = json!("k".repeat(101));
    send(&app, &cashier, long_key).await.assert_status(422);
    let mut blank = punch("", "break_start", "07:05:00");
    blank["request_key"] = json!("");
    send(&app, &cashier, blank).await.assert_status(422);
    send(&app, &cashier, json!({})).await.assert_status(422);
    let bad_time = send(
        &app,
        &cashier,
        json!({"request_key":"t","kind":"break_start","device_code":"POS-01","occurred_at":"昨天"}),
    )
    .await;
    assert!(matches!(bad_time.status().as_u16(), 400 | 422), "{}", bad_time.status());
    send(
        &app,
        &cashier,
        json!({"request_key":"t","kind":"break_start","device_code":"POS-01"}),
    )
    .await
    .assert_status(422);
    app.assert_database_count("time_clock_events", 1).await;
    Ok(())
}

#[laravel::test]
async fn records_are_per_user_and_visibility_follows_role(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let other = user("other", "cashier").await?;
    let manager = user("manager", "manager").await?;
    // 兩人可使用相同 request_key，互不影響。
    send(&app, &cashier, punch("same", "clock_in", "07:00:00"))
        .await
        .assert_ok();
    send(&app, &other, punch("same", "clock_in", "08:00:00"))
        .await
        .assert_ok();
    send(&app, &manager, punch("same", "clock_in", "09:00:00"))
        .await
        .assert_ok();
    let mine = app.get("/pos-time-clock").acting_as(&cashier).await.json();
    assert_eq!(mine["events"].as_array().unwrap().len(), 1);
    assert_eq!(mine["user_id"], cashier.id);

    let own = app
        .get(format!("/pos-time-clock/users/{}", cashier.id))
        .acting_as(&cashier)
        .await;
    own.assert_ok();
    app.get(format!("/pos-time-clock/users/{}", other.id))
        .acting_as(&cashier)
        .await
        .assert_status(403);
    let seen = app
        .get(format!("/pos-time-clock/users/{}", other.id))
        .acting_as(&manager)
        .await;
    seen.assert_ok();
    assert_eq!(seen.json()["user_id"], other.id);
    app.get("/pos-time-clock/users/999999")
        .acting_as(&manager)
        .await
        .assert_status(404);
    Ok(())
}

#[laravel::test]
async fn unsupported_role_is_forbidden(app: Application) -> laravel::Result<()> {
    let visitor = user("visitor", "visitor").await?;
    send(&app, &visitor, punch("in", "clock_in", "07:00:00"))
        .await
        .assert_status(403);
    app.get("/pos-time-clock").acting_as(&visitor).await.assert_status(403);
    app.assert_database_count("time_clock_events", 0).await;
    Ok(())
}

#[laravel::test]
async fn guest_and_cross_site_writes_are_rejected(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    for path in ["/pos-time-clock", "/pos-time-clock/users/1"] {
        app.get(path)
            .header("Accept", "application/json")
            .await
            .assert_status(401);
    }
    let body = punch("guest", "clock_in", "07:00:00");
    app.post("/pos-time-clock").json(body.clone()).await.assert_status(401);
    app.post("/pos-time-clock")
        .acting_as(&cashier)
        .header("Sec-Fetch-Site", "cross-site")
        .json(body)
        .await
        .assert_status(419);
    app.assert_database_count("time_clock_events", 0).await;
    Ok(())
}

#[laravel::test]
async fn events_cannot_be_changed_through_the_api(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let created = send(&app, &cashier, punch("in", "clock_in", "07:00:00")).await;
    let id = created.json()["id"].as_i64().unwrap();
    for response in [
        app.put(format!("/pos-time-clock/{id}"))
            .acting_as(&cashier)
            .json(json!({}))
            .await,
        app.delete(format!("/pos-time-clock/{id}")).acting_as(&cashier).await,
    ] {
        assert!(matches!(response.status().as_u16(), 404 | 405));
    }
    app.assert_database_count("time_clock_events", 1).await;
    Ok(())
}
