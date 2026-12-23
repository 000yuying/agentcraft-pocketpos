use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn user(account: &str, role: &str) -> laravel::Result<User> {
    create!(User {
        name: account,
        email: account,
        role: role,
        password: "test-password-only"
    })
    .await
}

async fn import(
    app: &Application,
    user: &User,
    key: &str,
    track: &str,
    start: i64,
    end: i64,
) -> laravel::testing::TestResponse {
    app.post("/pos-invoice-tracks")
        .acting_as(user)
        .json(json!({"request_key": key, "track": track, "period": "測試期別",
            "start_number": start, "end_number": end}))
        .await
}

async fn take(app: &Application, user: &User, track: i64, key: &str) -> laravel::testing::TestResponse {
    app.post(format!("/pos-invoice-tracks/{track}/numbers"))
        .acting_as(user)
        .json(json!({"request_key": key}))
        .await
}

#[laravel::test]
async fn manager_imports_range_and_remaining_follows_assigned_numbers(app: Application) -> laravel::Result<()> {
    let manager = user("manager", "manager").await?;
    let cashier = user("cashier", "cashier").await?;
    let imported = import(&app, &manager, "import-1", "ZZ", 100, 104).await;
    imported.assert_ok();
    let track = imported.json();
    assert_eq!(track["total"], 5);
    assert_eq!(track["used"], 0);
    assert_eq!(track["remaining"], 5);
    assert!(track["low"].is_null());
    let id = track["id"].as_i64().unwrap();

    let first = take(&app, &cashier, id, "sale-1").await;
    first.assert_ok();
    assert_eq!(first.json()["number"], 100);
    assert_eq!(first.json()["remaining"], 4);
    assert_eq!(take(&app, &manager, id, "sale-2").await.json()["number"], 101);
    // 重送同一識別字串回同一個號碼，不多耗號。
    let again = take(&app, &cashier, id, "sale-1").await;
    again.assert_ok();
    assert_eq!(again.json()["number"], 100);
    assert_eq!(again.json()["remaining"], 3);
    app.assert_database_count("invoice_numbers", 2).await;

    let listed = app.get("/pos-invoice-tracks").acting_as(&manager).await;
    listed.assert_ok();
    let item = &listed.json()["tracks"][0];
    assert_eq!(item["used"], 2);
    assert_eq!(item["remaining"], 3);
    assert_eq!(item["next_number"], 102);
    assert!(item["low"].is_null());
    Ok(())
}

#[laravel::test]
async fn low_threshold_is_strictly_less_than_remaining(app: Application) -> laravel::Result<()> {
    let manager = user("manager", "manager").await?;
    let id = import(&app, &manager, "import-1", "ZZ", 1, 10).await.json()["id"]
        .as_i64()
        .unwrap();
    for key in ["a", "b", "c", "d", "e"] {
        take(&app, &manager, id, key).await.assert_ok();
    }
    let low = |threshold: &str| {
        let path = format!("/pos-invoice-tracks?low_threshold={threshold}");
        let app = &app;
        let manager = &manager;
        async move { app.get(path).acting_as(manager).await.json()["tracks"][0]["low"].clone() }
    };
    assert_eq!(low("5").await, json!(false), "剩 5 張、門檻 5：不是少於");
    assert_eq!(low("6").await, json!(true));
    assert_eq!(low("0").await, json!(false));
    assert!(low("abc").await.is_null(), "非數字視為未提供");
    Ok(())
}

#[laravel::test]
async fn exhausted_track_refuses_numbers_without_skipping(app: Application) -> laravel::Result<()> {
    let manager = user("manager", "manager").await?;
    let id = import(&app, &manager, "import-1", "ZZ", 7, 8).await.json()["id"]
        .as_i64()
        .unwrap();
    take(&app, &manager, id, "a").await.assert_ok();
    let last = take(&app, &manager, id, "b").await;
    assert_eq!(last.json()["remaining"], 0);
    take(&app, &manager, id, "c").await.assert_status(409);
    // 用完後重送已領過的識別字串仍回原號碼。
    assert_eq!(take(&app, &manager, id, "b").await.json()["number"], 8);
    app.assert_database_count("invoice_numbers", 2).await;
    take(&app, &manager, 9999, "x").await.assert_status(404);
    Ok(())
}

#[laravel::test]
async fn import_is_idempotent_and_rejects_conflicts(app: Application) -> laravel::Result<()> {
    let manager = user("manager", "manager").await?;
    let first = import(&app, &manager, "import-1", "ZZ", 100, 199).await;
    first.assert_ok();
    let replay = import(&app, &manager, "import-1", "ZZ", 100, 199).await;
    replay.assert_ok();
    assert_eq!(replay.json()["id"], first.json()["id"]);
    import(&app, &manager, "import-1", "ZZ", 100, 200)
        .await
        .assert_status(409);
    import(&app, &manager, "import-2", "ZZ", 150, 250)
        .await
        .assert_status(409);
    import(&app, &manager, "import-3", "YY", 150, 250).await.assert_ok();
    import(&app, &manager, "import-4", "ZZ", 200, 299).await.assert_ok();
    app.assert_database_count("invoice_tracks", 3).await;
    Ok(())
}

#[laravel::test]
async fn import_validates_range(app: Application) -> laravel::Result<()> {
    let manager = user("manager", "manager").await?;
    import(&app, &manager, "k", "ZZ", 10, 9).await.assert_status(422);
    import(&app, &manager, "k", "ZZ", -1, 9).await.assert_status(422);
    import(&app, &manager, "k", "ZZ", 0, 100_000_000)
        .await
        .assert_status(422);
    import(&app, &manager, "k", "  ", 0, 9).await.assert_status(422);
    app.post("/pos-invoice-tracks")
        .acting_as(&manager)
        .json(json!({}))
        .await
        .assert_status(422);
    app.assert_database_count("invoice_tracks", 0).await;
    Ok(())
}

#[laravel::test]
async fn roles_and_login_are_enforced(app: Application) -> laravel::Result<()> {
    let manager = user("manager", "manager").await?;
    let cashier = user("cashier", "cashier").await?;
    let other = user("other", "auditor").await?;
    let id = import(&app, &manager, "import-1", "ZZ", 1, 5).await.json()["id"]
        .as_i64()
        .unwrap();
    import(&app, &cashier, "import-2", "YY", 1, 5).await.assert_status(403);
    app.get("/pos-invoice-tracks")
        .acting_as(&cashier)
        .await
        .assert_status(403);
    take(&app, &other, id, "x").await.assert_status(403);
    app.get("/pos-invoice-tracks")
        .header("accept", "application/json")
        .await
        .assert_status(401);
    app.post(format!("/pos-invoice-tracks/{id}/numbers"))
        .header("accept", "application/json")
        .json(json!({"request_key": "x"}))
        .await
        .assert_status(401);
    app.assert_database_count("invoice_tracks", 1).await;
    app.assert_database_count("invoice_numbers", 0).await;
    Ok(())
}

// 字軌管理依 POS-S026 權限表；/pos-permissions 顯示可用的操作，API 就必須放行。
#[laravel::test]
async fn track_management_follows_permission_table(app: Application) -> laravel::Result<()> {
    for (role, status) in [("cashier", 403), ("manager", 200), ("owner", 200), ("auditor", 403)] {
        let account = user(role, role).await?;
        import(&app, &account, role, role, 1, 5).await.assert_status(status);
        app.get("/pos-invoice-tracks")
            .acting_as(&account)
            .await
            .assert_status(status);
    }
    app.assert_database_count("invoice_tracks", 2).await;
    Ok(())
}

fn demo_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("POCKETPOS_DEMO_MODE", "true"),
            ("POCKETPOS_DEMO_PASSWORD", "demo-test-password-012"),
        ])
        .create()
}

#[laravel::test(app = demo_app)]
async fn demo_reset_clears_invoice_tables(app: Application) -> laravel::Result<()> {
    let manager = user("manager", "manager").await?;
    let id = import(&app, &manager, "import-1", "ZZ", 1, 5).await.json()["id"]
        .as_i64()
        .unwrap();
    take(&app, &manager, id, "a").await.assert_ok();
    app.assert_database_count("invoice_numbers", 1).await;
    app.command("demo:reset").await.assert_successful();
    app.assert_database_count("invoice_numbers", 0).await;
    app.assert_database_count("invoice_tracks", 0).await;
    app.assert_database_count("users", 2).await;
    Ok(())
}
