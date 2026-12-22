use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};

use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::task;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

const PASSWORD: &str = "test-password-only";
const PIN: &str = "2580";
const WRONG_PIN: &str = "8642";
const ACCOUNT: &str = "cashier-account";

async fn staff(role: &str, account: &str) -> laravel::Result<User> {
    create!(User {
        name: account,
        email: account,
        role: role,
        password: PASSWORD
    })
    .await
}

async fn staff_with_pin(role: &str, account: &str, pin: &str) -> laravel::Result<User> {
    create!(User {
        name: account,
        email: account,
        role: role,
        password: PASSWORD,
        pin: laravel::hash::make(pin).await?
    })
    .await
}

/// 每次換一個來源位址，避開每分鐘 5 次的來源限制，單獨驗證帳號鎖定。
async fn pin_login(app: &Application, account: &str, pin: &str) -> TestResponse {
    static VISITOR: AtomicU8 = AtomicU8::new(1);
    app.post("/pos-pin-session")
        .with_ip([203, 0, 113, VISITOR.fetch_add(1, Ordering::Relaxed)])
        .json(json!({"email": account, "pin": pin}))
        .await
}

async fn password_login(app: &Application, account: &str) -> TestResponse {
    app.post("/pos-session")
        .json(json!({"email": account, "password": PASSWORD}))
        .await
}

async fn fail_until_locked(app: &Application, account: &str) {
    for remaining in (1..5).rev() {
        let response = pin_login(app, account, WRONG_PIN).await;
        response.assert_status(422).assert_guest();
        assert_eq!(response.json()["remaining_attempts"], remaining);
    }
    pin_login(app, account, WRONG_PIN)
        .await
        .assert_status(423)
        .assert_guest();
}

fn named_session_app() -> Application {
    app::testing::configure()
        .with_env("SESSION_COOKIE", "pocketpos_session")
        .create()
}

#[laravel::test(app = named_session_app)]
async fn pin_logs_in_with_a_new_session_and_original_role(app: Application) -> laravel::Result<()> {
    let cashier = staff_with_pin("cashier", ACCOUNT, PIN).await?;
    let before = app.get("/pos-session").await;
    let response = app
        .post("/pos-pin-session")
        .with_cookies_from(&before)
        .json(json!({"email": " Cashier-Account ", "pin": PIN}))
        .await;
    response.assert_ok().assert_authenticated_as(&cashier);
    assert_eq!(response.json()["user"]["role"], "cashier");
    for secret in [PIN, "pin", "password", "$2y$"] {
        assert!(!response.text().contains(secret), "回應不可包含 {secret}");
    }
    let session_cookie = |response: &TestResponse| response.cookie("pocketpos_session");
    assert!(session_cookie(&before).is_some());
    assert_ne!(
        session_cookie(&before),
        session_cookie(&response),
        "登入後必須更換工作階段識別碼"
    );
    // 登入前的識別碼不可沿用成已登入狀態。
    app.get("/pos-permissions")
        .header("Accept", "application/json")
        .with_cookies_from(&before)
        .await
        .assert_status(401);
    app.get("/pos-permissions")
        .with_cookies_from(&response)
        .await
        .assert_ok();
    app.assert_database_count("pin_login_attempts", 0).await;
    Ok(())
}

#[laravel::test]
async fn fifth_failure_locks_and_correct_pin_is_refused_until_expiry(app: Application) -> laravel::Result<()> {
    staff_with_pin("cashier", ACCOUNT, PIN).await?;
    app.freeze_time();
    fail_until_locked(&app, ACCOUNT).await;
    let locked = pin_login(&app, ACCOUNT, PIN).await;
    locked
        .assert_status(423)
        .assert_header_present("retry-after")
        .assert_guest();
    let until = locked.json()["locked_until"].clone();
    assert!(!locked.text().contains(PIN));

    app.travel(4.minutes());
    let locked = pin_login(&app, ACCOUNT, PIN).await;
    locked.assert_status(423);
    assert_eq!(locked.json()["locked_until"], until, "鎖定期間再試不可延長鎖定");

    app.travel(2.minutes());
    // 鎖定到期後重新計算五次，不會一錯就再鎖。
    let response = pin_login(&app, ACCOUNT, WRONG_PIN).await;
    response.assert_status(422);
    assert_eq!(response.json()["remaining_attempts"], 4);
    pin_login(&app, ACCOUNT, PIN).await.assert_ok();
    let response = pin_login(&app, ACCOUNT, WRONG_PIN).await;
    assert_eq!(response.json()["remaining_attempts"], 4, "登入成功後應重新計次");
    Ok(())
}

#[laravel::test]
async fn unusable_accounts_are_indistinguishable_from_a_wrong_pin(app: Application) -> laravel::Result<()> {
    staff_with_pin("cashier", "wrong-pin", WRONG_PIN).await?;
    staff("cashier", "without-pin").await?;
    staff_with_pin("owner", "owner", PIN).await?;
    staff_with_pin("admin", "unknown-role", PIN).await?;
    let gone = staff_with_pin("cashier", "deactivated", PIN).await?;
    let (id, now) = (gone.id, laravel::now());
    db::query!("UPDATE users SET deactivated_at = {now} WHERE id = {id}")
        .update()
        .await?;
    app.freeze_time();

    let mut expected = Vec::new();
    for _ in 0..6 {
        let response = pin_login(&app, "wrong-pin", PIN).await;
        expected.push((response.status(), response.text()));
    }
    assert_eq!(expected[5].0, 423);
    for account in ["missing", "without-pin", "owner", "unknown-role", "deactivated"] {
        for expected in &expected {
            let response = pin_login(&app, account, PIN).await;
            response.assert_guest();
            assert_eq!(&(response.status(), response.text()), expected, "{account} 可被分辨");
        }
    }
    Ok(())
}

#[laravel::test]
async fn malformed_pins_are_rejected_without_counting_or_echo(app: Application) {
    for pin in [
        json!("987"),
        json!("98765"),
        json!("98a6"),
        json!("９８７６"),
        json!(9876),
        json!([9876]),
        json!(""),
        json!(null),
    ] {
        let response = app
            .post("/pos-pin-session")
            .with_ip([198, 51, 100, pin.to_string().len() as u8])
            .json(json!({"email": ACCOUNT, "pin": pin}))
            .await;
        response.assert_status(422).assert_invalid(&["pin"]);
        assert!(!response.text().contains("987"), "錯誤訊息不可回顯 PIN");
    }
    app.post("/pos-pin-session")
        .form([("email", ACCOUNT), ("pin", "98765")])
        .await
        .assert_session_has_input("email", ACCOUNT)
        .assert_session_missing_input("pin");
    app.assert_database_count("pin_login_attempts", 0).await;
}

#[laravel::test]
async fn pin_login_is_throttled_per_source_and_requires_csrf(app: Application) {
    for account in ["a", "b", "c", "d", "e"] {
        app.post("/pos-pin-session")
            .json(json!({"email": account, "pin": PIN}))
            .await
            .assert_status(422);
    }
    app.post("/pos-pin-session")
        .json(json!({"email": "f", "pin": PIN}))
        .await
        .assert_status(429);
    app.post("/pos-pin-session")
        .header("Sec-Fetch-Site", "cross-site")
        .with_ip([198, 51, 100, 1])
        .json(json!({"email": "f", "pin": PIN}))
        .await
        .assert_status(419);
}

#[laravel::test]
async fn stale_attempts_are_forgotten_after_a_day(app: Application) {
    pin_login(&app, "typo-account", PIN).await.assert_status(422);
    app.travel(25.hours());
    pin_login(&app, "another-account", PIN).await.assert_status(422);
    app.assert_database_missing("pin_login_attempts", json!({"account": "typo-account"}))
        .await;
}

#[laravel::test]
async fn pin_session_never_gets_backoffice_permissions(app: Application) -> laravel::Result<()> {
    let manager = staff_with_pin("manager", "manager", PIN).await?;
    let cashier = staff_with_pin("cashier", ACCOUNT, PIN).await?;
    let pin = pin_login(&app, "manager", PIN).await;
    pin.assert_ok().assert_authenticated_as(&manager);
    let by_password = app.get("/pos-permissions").acting_as(&manager).await.json();
    let by_pin = app.get("/pos-permissions").with_cookies_from(&pin).await.json();
    assert_eq!(by_pin["role"], "manager");
    for (pin, password) in by_pin["permissions"]
        .as_array()
        .unwrap()
        .iter()
        .zip(by_password["permissions"].as_array().unwrap())
    {
        if pin["group"] == "後台" {
            assert_eq!(pin["access"], "denied", "{}", pin["key"]);
        } else {
            assert_eq!(pin["access"], password["access"], "{}", pin["key"]);
        }
    }
    app.put(format!("/pos-staff/{}/pin", cashier.id))
        .with_cookies_from(&pin)
        .json(json!({"pin": "7391"}))
        .await
        .assert_status(403);

    // 同一個瀏覽器改用帳號密碼登入後，恢復原角色的後台權限。
    let password = app
        .post("/pos-session")
        .with_cookies_from(&pin)
        .json(json!({"email": "manager", "password": PASSWORD}))
        .await;
    password.assert_ok();
    app.put(format!("/pos-staff/{}/pin", cashier.id))
        .with_cookies_from(&password)
        .json(json!({"pin": "7391"}))
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn resetting_pin_ends_pin_sessions_and_unlocks(app: Application) -> laravel::Result<()> {
    let manager = staff("manager", "manager").await?;
    let cashier = staff_with_pin("cashier", ACCOUNT, PIN).await?;
    let pin_session = pin_login(&app, ACCOUNT, PIN).await;
    let password_session = password_login(&app, ACCOUNT).await;
    fail_until_locked(&app, ACCOUNT).await;

    let response = app
        .put(format!("/pos-staff/{}/pin", cashier.id))
        .acting_as(&manager)
        .json(json!({"pin": "7391"}))
        .await;
    response.assert_ok();
    assert_eq!(response.json()["has_pin"], true);
    assert_eq!(response.json()["pin_locked_until"], Value::Null);
    assert!(!response.text().contains("7391"));
    assert!(!response.text().contains("$2y$"));
    let stored = User::find_or_fail(cashier.id).await?.pin.unwrap();
    assert!(stored.as_str().starts_with("$2y$"), "資料庫只可存雜湊");

    app.get("/pos-permissions")
        .header("Accept", "application/json")
        .with_cookies_from(&pin_session)
        .await
        .assert_status(401);
    app.get("/pos-permissions")
        .with_cookies_from(&password_session)
        .await
        .assert_ok();
    pin_login(&app, ACCOUNT, PIN).await.assert_status(422);
    pin_login(&app, ACCOUNT, "7391").await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn role_change_ends_ineligible_pin_session(app: Application) -> laravel::Result<()> {
    let manager = staff_with_pin("manager", "manager", PIN).await?;
    let session = pin_login(&app, "manager", PIN).await;
    let id = manager.id;
    db::query!("UPDATE users SET role = 'owner' WHERE id = {id}")
        .update()
        .await?;
    app.get("/pos-permissions")
        .header("Accept", "application/json")
        .with_cookies_from(&session)
        .await
        .assert_status(401);
    Ok(())
}

#[laravel::test]
async fn unlock_restores_attempts_without_changing_pin(app: Application) -> laravel::Result<()> {
    let manager = staff("manager", "manager").await?;
    let cashier = staff_with_pin("cashier", ACCOUNT, PIN).await?;
    fail_until_locked(&app, ACCOUNT).await;
    // PIN 鎖定只擋 PIN；本人仍可用帳號密碼登入，不會被別人鎖死。
    password_login(&app, ACCOUNT).await.assert_ok();
    let response = app
        .delete(format!("/pos-staff/{}/pin-lock", cashier.id))
        .acting_as(&manager)
        .await;
    response.assert_ok();
    assert_eq!(response.json()["pin_locked_until"], Value::Null);
    pin_login(&app, ACCOUNT, PIN).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn staff_management_follows_role_rules(app: Application) -> laravel::Result<()> {
    let owner = staff("owner", "owner").await?;
    let other_owner = staff("owner", "other-owner").await?;
    let manager = staff("manager", "manager").await?;
    let other_manager = staff("manager", "other-manager").await?;
    let cashier = staff("cashier", ACCOUNT).await?;
    let other_cashier = staff("cashier", "other-cashier").await?;
    let unknown = staff("admin", "unknown-role").await?;

    // 欄位：操作者、對象、重設 PIN、解鎖、停用與復職。
    let cases = [
        (&owner, &cashier, 200, 200, 200),
        (&owner, &manager, 200, 200, 200),
        (&owner, &other_owner, 403, 403, 403),
        (&owner, &owner, 409, 200, 403),
        (&manager, &cashier, 200, 200, 200),
        (&manager, &manager, 200, 200, 403),
        (&manager, &other_manager, 403, 403, 403),
        (&manager, &owner, 403, 403, 403),
        (&manager, &unknown, 403, 403, 403),
        (&cashier, &cashier, 403, 403, 403),
        (&cashier, &other_cashier, 403, 403, 403),
        (&unknown, &cashier, 403, 403, 403),
    ];
    for (actor, target, reset, unlock, deactivate) in cases {
        let label = format!("{} → {}", actor.email, target.email);
        let base = format!("/pos-staff/{}", target.id);
        let status = app
            .put(format!("{base}/pin"))
            .acting_as(actor)
            .json(json!({"pin": "7391"}))
            .await
            .status();
        assert_eq!(status, reset, "{label} 重設 PIN");
        let status = app
            .delete(format!("{base}/pin-lock"))
            .acting_as(actor)
            .header("Accept", "application/json")
            .await
            .status();
        assert_eq!(status, unlock, "{label} 解鎖");
        for status in [
            app.post(format!("{base}/deactivation"))
                .acting_as(actor)
                .json(json!({}))
                .await
                .status(),
            app.delete(format!("{base}/deactivation"))
                .acting_as(actor)
                .header("Accept", "application/json")
                .await
                .status(),
        ] {
            assert_eq!(status, deactivate, "{label} 停用／復職");
        }
    }
    app.put("/pos-staff/999999/pin")
        .acting_as(&manager)
        .json(json!({"pin": "7391"}))
        .await
        .assert_status(404);
    app.put(format!("/pos-staff/{}/pin", cashier.id))
        .json(json!({"pin": "7391"}))
        .await
        .assert_status(401);
    for path in ["pin-lock", "deactivation"] {
        app.delete(format!("/pos-staff/{}/{path}", cashier.id))
            .header("Accept", "application/json")
            .await
            .assert_status(401);
    }
    for pin in ["0000", "1234", "9876", "12a4", "12345"] {
        let response = app
            .put(format!("/pos-staff/{}/pin", cashier.id))
            .acting_as(&manager)
            .json(json!({"pin": pin}))
            .await;
        response.assert_status(422).assert_invalid(&["pin"]);
        assert!(!response.text().contains(pin));
    }
    Ok(())
}

fn database_session_app() -> Application {
    app::testing::configure()
        .with_env("SESSION_DRIVER", "database")
        .create()
}

#[laravel::test(app = database_session_app)]
async fn deactivation_ends_sessions_permanently(app: Application) -> laravel::Result<()> {
    let manager = staff("manager", "manager").await?;
    let cashier = staff_with_pin("cashier", ACCOUNT, PIN).await?;
    let sessions = [pin_login(&app, ACCOUNT, PIN).await, password_login(&app, ACCOUNT).await];
    let guest_everywhere = async || {
        for session in &sessions {
            app.get("/pos-permissions")
                .header("Accept", "application/json")
                .with_cookies_from(session)
                .await
                .assert_status(401);
        }
    };
    let path = format!("/pos-staff/{}/deactivation", cashier.id);
    let first = app.post(&path).acting_as(&manager).json(json!({})).await;
    first.assert_ok();
    assert!(first.json()["deactivated_at"].is_string());
    let again = app.post(&path).acting_as(&manager).json(json!({})).await;
    assert_eq!(first.json(), again.json(), "重複停用不可改變停用時間");

    app.delete(&path).acting_as(&manager).await.assert_ok();
    // 停用期間沒有使用過的工作階段，復職後也不可恢復。
    guest_everywhere().await;
    pin_login(&app, ACCOUNT, PIN).await.assert_ok();

    app.post(&path).acting_as(&manager).json(json!({})).await.assert_ok();
    guest_everywhere().await;
    pin_login(&app, ACCOUNT, PIN).await.assert_status(422);
    let deactivated = password_login(&app, ACCOUNT).await;
    let missing = password_login(&app, "missing").await;
    deactivated.assert_status(422).assert_guest();
    assert_eq!(deactivated.text(), missing.text());
    app.put(format!("/pos-staff/{}/pin", cashier.id))
        .acting_as(&manager)
        .json(json!({"pin": "7391"}))
        .await
        .assert_status(409);
    Ok(())
}

/// 使用真正的資料庫檔案與多條連線；共用測試設定把整個測試包在單一交易內，驗證不到併發與重啟。
struct DatabaseFile(PathBuf);

impl DatabaseFile {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("pocketpos-s036-{name}-{}.sqlite", std::process::id()));
        let file = Self(path);
        file.remove();
        file
    }

    fn app(&self) -> Application {
        app::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_envs([
                ("APP_ENV", "testing".to_owned()),
                ("BCRYPT_ROUNDS", "8".to_owned()),
                ("CACHE_STORE", "memory".to_owned()),
                ("DB_CONNECTION", "sqlite".to_owned()),
                ("DATABASE_URL", format!("sqlite://{}?mode=rwc", self.0.display())),
                ("SESSION_DRIVER", "memory".to_owned()),
            ])
            .create()
    }

    fn remove(&self) {
        for suffix in ["", "-journal", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", self.0.display()));
        }
    }
}

impl Drop for DatabaseFile {
    fn drop(&mut self) {
        self.remove();
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_guesses_cannot_exceed_the_limit() -> laravel::Result<()> {
    let file = DatabaseFile::new("concurrent");
    let app = file.app();
    app.command("migrate --force").await.assert_successful();
    app.scope(async || staff_with_pin("cashier", ACCOUNT, PIN).await)
        .await?;

    let statuses = task::map(0..24, 24, async |_| {
        Ok::<_, laravel::Error>(pin_login(&app, ACCOUNT, WRONG_PIN).await.status().as_u16())
    })
    .await?;
    let compared = statuses.iter().filter(|status| **status == 422).count();
    let locked = statuses.iter().filter(|status| **status == 423).count();
    assert_eq!((compared, locked), (4, 20), "前 4 次回報剩餘次數，第 5 次起一律鎖定");
    let attempts = app
        .scope(async || {
            db::query!("SELECT failed_count FROM pin_login_attempts WHERE account = {ACCOUNT}")
                .scalar::<i64>()
                .await
        })
        .await?;
    assert_eq!(attempts, Some(5), "並行請求最多只能比對 5 次");

    // 正確 PIN 混在大量並行請求中，鎖定後送到的一律不放行。
    let statuses = task::map(0..8, 8, async |_| {
        Ok::<_, laravel::Error>(pin_login(&app, ACCOUNT, PIN).await.status().as_u16())
    })
    .await?;
    assert_eq!(statuses, [423; 8]);

    // 程式重新啟動（新的應用程式、空的快取）後，鎖定仍然有效。
    drop(app);
    let restarted = file.app();
    pin_login(&restarted, ACCOUNT, PIN).await.assert_status(423);
    Ok(())
}

#[test]
fn contract_documents_every_response() {
    let spec: Value = serde_json::from_str(include_str!("../../docs/api/openapi.json")).unwrap();
    for (path, method, statuses) in [
        ("/pos-pin-session", "post", vec!["200", "419", "422", "423", "429"]),
        (
            "/pos-staff/{user}/pin",
            "put",
            vec!["200", "401", "403", "404", "409", "419", "422"],
        ),
        (
            "/pos-staff/{user}/pin-lock",
            "delete",
            vec!["200", "401", "403", "404", "419"],
        ),
        (
            "/pos-staff/{user}/deactivation",
            "post",
            vec!["200", "401", "403", "404", "419"],
        ),
        (
            "/pos-staff/{user}/deactivation",
            "delete",
            vec!["200", "401", "403", "404", "419"],
        ),
    ] {
        let documented: Vec<_> = spec["paths"][path][method]["responses"]
            .as_object()
            .unwrap_or_else(|| panic!("契約缺少 {method} {path}"))
            .keys()
            .cloned()
            .collect();
        assert_eq!(documented, statuses, "{method} {path}");
    }
}

fn assert_matches_schema(body: &Value, schema: &str) {
    let spec: Value = serde_json::from_str(include_str!("../../docs/api/openapi.json")).unwrap();
    let schema = &spec["components"]["schemas"][schema];
    let mut documented: Vec<_> = schema["properties"].as_object().unwrap().keys().collect();
    let mut required: Vec<_> = schema["required"]
        .as_array()
        .unwrap()
        .iter()
        .map(|key| key.as_str().unwrap())
        .collect();
    let mut actual: Vec<_> = body.as_object().unwrap().keys().collect();
    documented.sort();
    required.sort();
    actual.sort();
    assert_eq!(actual, documented);
    assert_eq!(actual, required);
}

#[laravel::test]
async fn responses_match_contract(app: Application) -> laravel::Result<()> {
    let manager = staff("manager", "manager").await?;
    let cashier = staff_with_pin("cashier", ACCOUNT, PIN).await?;
    assert_matches_schema(&pin_login(&app, ACCOUNT, PIN).await.json()["user"], "User");
    assert_matches_schema(&pin_login(&app, ACCOUNT, WRONG_PIN).await.json(), "PinRejected");
    for _ in 0..4 {
        pin_login(&app, ACCOUNT, WRONG_PIN).await;
    }
    assert_matches_schema(&pin_login(&app, ACCOUNT, PIN).await.json(), "PinLocked");
    let state = app
        .post(format!("/pos-staff/{}/deactivation", cashier.id))
        .acting_as(&manager)
        .json(json!({}))
        .await
        .json();
    assert_matches_schema(&state, "StaffPinState");
    assert!(state["pin_locked_until"].is_string());
    Ok(())
}
