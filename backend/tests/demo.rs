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
    leave_shift_data(&app).await?;

    for _ in 0..2 {
        app.command("demo:reset").await.assert_successful();
        for table in ["pos_refunds", "pos_transactions", "shifts"] {
            app.assert_database_count(table, 0).await;
        }
        app.assert_database_count("users", 2).await;
    }
    Ok(())
}

#[laravel::test(app = demo_app)]
async fn reset_clears_catalog_managed_by_demo_accounts(app: Application) -> laravel::Result<()> {
    app.command("demo:reset").await.assert_successful();
    let manager = User::query()
        .filter(User::email.eq("manager@test.com"))
        .first()
        .await?
        .unwrap();
    let category = app
        .post("/pos-categories")
        .acting_as(&manager)
        .json(json!({"name": "咖啡"}))
        .await;
    category.assert_ok();
    let id = category.json()["id"].as_i64().unwrap();
    app.post("/pos-products")
        .acting_as(&manager)
        .json(json!({"request_key": "latte", "category_id": id, "name": "拿鐵", "price": 75}))
        .await
        .assert_ok();
    app.assert_database_count("pos_product_prices", 1).await;
    leave_shift_data(&app).await?;
    for _ in 0..2 {
        app.command("demo:reset").await.assert_successful();
        for table in ["pos_categories", "pos_products", "pos_product_prices", "shifts"] {
            app.assert_database_count(table, 0).await;
        }
        app.assert_database_count("users", 2).await;
    }
    Ok(())
}

async fn login(app: &Application, email: &str) -> laravel::testing::TestResponse {
    app.post("/pos-session")
        .json(json!({"email": email, "password": PASSWORD}))
        .await
}

/// 建立一個已日結並關班（含鎖定交易）與一個未日結的班次，模擬示範站訪客留下的後端資料。
async fn leave_shift_data(app: &Application) -> laravel::Result<()> {
    let cashier = User::query()
        .filter(User::email.eq("cashier@test.com"))
        .first()
        .await?
        .unwrap();
    for (key, close) in [("closed-shift", true), ("open-shift", false)] {
        let shift = app
            .post("/pos-shifts")
            .acting_as(&cashier)
            .json(json!({"request_key": key, "opening_cash": 1_000}))
            .await;
        shift.assert_ok();
        let shift = shift.json()["id"].as_i64().unwrap();
        app.post(format!("/pos-shifts/{shift}/transactions"))
            .acting_as(&cashier)
            .json(json!({"request_key": "sale", "cash_amount": 300}))
            .await
            .assert_ok();
        if close {
            app.post(format!("/pos-shifts/{shift}/close"))
                .acting_as(&cashier)
                .json(json!({"counts": [{"denomination": 100, "quantity": 13}]}))
                .await
                .assert_ok();
            app.post(format!("/pos-shifts/{shift}/end"))
                .acting_as(&cashier)
                .await
                .assert_ok();
        }
    }
    app.assert_database_count("shifts", 2).await;
    app.assert_database_count("shift_transactions", 2).await;
    app.assert_database_count("shift_closes", 1).await;
    app.assert_database_count("shift_ends", 1).await;
    Ok(())
}

#[laravel::test(app = demo_app)]
async fn reset_clears_shifts_closes_and_locked_transactions(app: Application) -> laravel::Result<()> {
    app.command("demo:reset").await.assert_successful();
    leave_shift_data(&app).await?;
    login(&app, "cashier@test.com").await.assert_ok();
    for _ in 0..2 {
        app.command("demo:reset").await.assert_successful();
        app.assert_database_count("shift_ends", 0).await;
        app.assert_database_count("shift_closes", 0).await;
        app.assert_database_count("shift_transactions", 0).await;
        app.assert_database_count("shifts", 0).await;
        app.assert_database_count("sessions", 0).await;
        app.assert_database_count("users", 2).await;
    }
    for email in ["manager@test.com", "cashier@test.com"] {
        login(&app, email).await.assert_ok();
    }
    // 重置後示範帳號可重新開班，舊的 request_key 不會被誤判為重送。
    leave_shift_data(&app).await?;
    let body: serde_json::Value = serde_json::from_str(&app.get("/api/demo").await.text()).unwrap();
    assert_eq!(body["reset_minutes"], 60);
    assert_eq!(body["password"], PASSWORD);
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

#[laravel::test(app = demo_app)]
async fn reset_clears_time_clock_events_before_users(app: Application) -> laravel::Result<()> {
    app.command("demo:reset").await.assert_successful();
    let cashier = User::factory().create().await?;
    app.post("/pos-time-clock")
        .acting_as(&cashier)
        .json(
            json!({"request_key": "demo", "kind": "clock_in", "device_code": "POS-01",
            "occurred_at": "2026-12-22T07:00:00Z"}),
        )
        .await
        .assert_ok();
    app.assert_database_count("time_clock_events", 1).await;
    leave_shift_data(&app).await?;
    // 外鍵指向帳號：若沒先清打卡紀錄，刪帳號會使重置失敗。
    app.command("demo:reset").await.assert_successful();
    app.assert_database_count("time_clock_events", 0).await;
    app.assert_database_count("shifts", 0).await;
    app.assert_database_count("users", 2).await;
    app.command("demo:reset").await.assert_successful();
    Ok(())
}

/// 訪客操作會留下資料的所有資料表，與 `leave_all_data` 建立的筆數。
/// 新增資料表時這裡會先失敗，提醒一併納入示範重置。
const RESET_TABLES: [(&str, u64); 13] = [
    ("invoice_numbers", 1),
    ("invoice_tracks", 1),
    ("pin_login_attempts", 1),
    ("pos_categories", 1),
    ("pos_product_prices", 1),
    ("pos_products", 1),
    ("pos_refunds", 1),
    ("pos_transactions", 1),
    ("shift_closes", 1),
    ("shift_ends", 1),
    ("shift_transactions", 2),
    ("shifts", 2),
    ("time_clock_events", 1),
];

async fn leave_all_data(app: &Application) -> laravel::Result<()> {
    let manager = User::query()
        .filter(User::email.eq("manager@test.com"))
        .first()
        .await?
        .unwrap();
    let post = async |path: String, body: serde_json::Value| {
        let response = app.post(path).acting_as(&manager).json(body).await;
        response.assert_ok();
        response.json()["id"].as_i64().unwrap_or_default()
    };
    app.post("/pos-pin-session")
        .json(json!({"email": "cashier@test.com", "pin": "0000"}))
        .await
        .assert_status(422);
    let track = post(
        "/pos-invoice-tracks".into(),
        json!({"request_key": "track", "track": "ZZ", "start_number": 1, "end_number": 5}),
    )
    .await;
    post(
        format!("/pos-invoice-tracks/{track}/numbers"),
        json!({"request_key": "number"}),
    )
    .await;
    let category = post("/pos-categories".into(), json!({"name": "咖啡"})).await;
    post(
        "/pos-products".into(),
        json!({"request_key": "latte", "category_id": category, "name": "拿鐵", "price": 75}),
    )
    .await;
    let sale = post(
        "/pos-transactions".into(),
        json!({"receipt_id": "sale", "payment_method": "cash", "paid": 100,
            "lines": [{"id": "latte", "name": "拿鐵", "price": 75, "quantity": 1}]}),
    )
    .await;
    post(
        format!("/pos-transactions/{sale}/refund"),
        json!({"manager_account": "manager@test.com", "manager_password": PASSWORD}),
    )
    .await;
    post(
        "/pos-time-clock".into(),
        json!({"request_key": "clock", "kind": "clock_in", "device_code": "POS-01",
            "occurred_at": "2026-12-22T07:00:00Z"}),
    )
    .await;
    leave_shift_data(app).await
}

#[laravel::test(app = demo_app)]
async fn reset_covers_every_business_table_with_foreign_keys_on(app: Application) -> laravel::Result<()> {
    let foreign_keys = laravel::db::query!("PRAGMA foreign_keys").scalar::<i64>().await?;
    assert_eq!(foreign_keys, Some(1), "外鍵必須開啟，否則測不出刪除順序錯誤");
    let tables = laravel::db::query!(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'
            AND name NOT IN ('migrations', 'users', 'sessions', 'cache', 'cache_locks', 'jobs', 'failed_jobs',
                'job_batches', 'job_batch_jobs')
        ORDER BY name"
    )
    .select_as::<String>()
    .await?;
    assert_eq!(tables, RESET_TABLES.map(|(table, _)| table), "有資料表未納入示範重置");

    app.command("demo:reset").await.assert_successful();
    // 重置後可以再產生一輪相同資料，再重置一次仍要成功。
    for _ in 0..2 {
        leave_all_data(&app).await?;
        for (table, count) in RESET_TABLES {
            app.assert_database_count(table, count).await;
        }
        for _ in 0..2 {
            app.command("demo:reset").await.assert_successful();
            for (table, _) in RESET_TABLES {
                app.assert_database_count(table, 0).await;
            }
            app.assert_database_count("users", 2).await;
        }
    }
    Ok(())
}

#[laravel::test(app = demo_app)]
async fn reset_clears_pins_lockouts_and_deactivation(app: Application) -> laravel::Result<()> {
    app.command("demo:reset").await.assert_successful();
    let cashier = User::first_where(User::email.eq("cashier@test.com")).await?.unwrap();
    let (id, now) = (cashier.id, laravel::now());
    let pin = laravel::hash::make("2580").await?;
    laravel::db::query!("UPDATE users SET pin = {pin}, deactivated_at = {now} WHERE id = {id}")
        .update()
        .await?;
    app.post("/pos-pin-session")
        .json(json!({"email": "cashier@test.com", "pin": "2580"}))
        .await
        .assert_status(422);
    app.assert_database_count("pin_login_attempts", 1).await;

    app.command("demo:reset").await.assert_successful();
    app.assert_database_count("pin_login_attempts", 0).await;
    login(&app, "cashier@test.com").await.assert_ok();
    // 示範帳號不預設 PIN，設計稿上的示範 PIN 不可直接登入。
    app.assert_database_count("users", 2).await;
    for user in User::query().get().await? {
        assert!(user.pin.is_none(), "{} 不應預設 PIN", user.email);
    }
    Ok(())
}
