use app::models::User;
use laravel::testing::prelude::*;

const PASSWORD: &str = "demo-test-password-012";

fn demo_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("POCKETPOS_DEMO_MODE", "true"),
            ("POCKETPOS_DEMO_PASSWORD", PASSWORD),
            ("POCKETPOS_DEMO_RESET_MINUTES", "60"),
        ])
        .create()
}

fn weak_password_app() -> Application {
    app::testing::configure()
        .with_envs([("POCKETPOS_DEMO_MODE", "true"), ("POCKETPOS_DEMO_PASSWORD", "short")])
        .create()
}

fn proxied_app() -> Application {
    app::testing::configure()
        .with_env("TRUSTED_PROXIES", "10.0.0.1")
        .create()
}

#[laravel::test]
async fn demo_info_hidden_when_demo_mode_off(app: Application) {
    app.get("/api/demo").await.assert_not_found();
}

#[laravel::test(app = weak_password_app)]
async fn weak_password_disables_demo(app: Application) {
    app.get("/api/demo").await.assert_not_found();
    app.command("demo:reset").await.assert_failed();
    app.assert_database_count("users", 0).await;
}

#[laravel::test(app = demo_app)]
async fn demo_info_lists_both_roles(app: Application) {
    let response = app.get("/api/demo").await;
    response.assert_ok().assert_header("cache-control", "no-store");
    let body: serde_json::Value = serde_json::from_str(&response.text()).unwrap();
    assert_eq!(body["reset_minutes"], 60);
    assert_eq!(body["password"], PASSWORD);
    let roles: Vec<_> = body["accounts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["role"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(roles, ["manager", "cashier"]);
}

#[laravel::test]
async fn reset_refused_when_demo_mode_off(app: Application) {
    app.command("demo:reset")
        .await
        .assert_failed()
        .assert_error_output_contains("拒絕重置");
}

#[laravel::test(app = demo_app)]
async fn reset_rebuilds_accounts_and_is_repeatable(app: Application) -> laravel::Result<()> {
    User::factory().count(3).create().await?;
    for _ in 0..2 {
        app.command("demo:reset").await.assert_successful();
        app.assert_database_count("users", 2).await;
    }
    let manager = User::query()
        .filter(User::email.eq("manager@test.com"))
        .first()
        .await?
        .unwrap();
    assert_eq!(manager.role, "manager");
    app.post("/pos-session")
        .json(json!({"email": "cashier@test.com", "password": PASSWORD}))
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test(app = demo_app)]
async fn reset_clears_demo_transactions_and_refunds(app: Application) -> laravel::Result<()> {
    app.command("demo:reset").await.assert_successful();
    let manager = User::query()
        .filter(User::email.eq("manager@test.com"))
        .first()
        .await?
        .unwrap();
    let sale = app
        .post("/pos-transactions")
        .acting_as(&manager)
        .json(json!({"receipt_id": "demo-1", "payment_method": "cash", "paid": 100,
            "lines": [{"id": "latte", "name": "拿鐵", "price": 75, "quantity": 1}]}))
        .await;
    sale.assert_ok();
    let id = sale.json()["id"].as_i64().unwrap();
    app.post(format!("/pos-transactions/{id}/refund"))
        .acting_as(&manager)
        .json(json!({"manager_account": "manager@test.com", "manager_password": PASSWORD}))
        .await
        .assert_ok();
    app.assert_database_count("pos_refunds", 1).await;

    app.command("demo:reset").await.assert_successful();
    app.assert_database_count("pos_refunds", 0).await;
    app.assert_database_count("pos_transactions", 0).await;
    app.assert_database_count("users", 2).await;
    Ok(())
}

async fn failed_login(app: &Application, visitor: &str) -> u16 {
    app.post("/pos-session")
        .with_ip([10, 0, 0, 1])
        .header("x-forwarded-for", visitor)
        .json(json!({"email": "nobody@test.com", "password": "wrong-password-123"}))
        .await
        .status()
        .as_u16()
}

#[laravel::test(app = proxied_app)]
async fn login_throttle_counts_real_visitor_behind_trusted_proxy(app: Application) {
    for _ in 0..5 {
        assert_ne!(failed_login(&app, "203.0.113.7").await, 429);
    }
    assert_eq!(failed_login(&app, "203.0.113.7").await, 429);
    assert_ne!(
        failed_login(&app, "198.51.100.9").await,
        429,
        "其他訪客不應被同一個代理位址連坐"
    );
}

#[laravel::test]
async fn forwarded_header_ignored_without_trusted_proxy(app: Application) {
    for _ in 0..5 {
        failed_login(&app, "203.0.113.7").await;
    }
    assert_eq!(
        failed_login(&app, "198.51.100.9").await,
        429,
        "未信任代理時不可採信 X-Forwarded-For"
    );
}
