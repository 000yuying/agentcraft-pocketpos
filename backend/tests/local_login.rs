use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn create_account(app: Application) -> laravel::Result<()> {
    app.command("users:create")
        .expects_question("帳號（email 或使用者名稱）", " Local-Manager ")
        .expects_question("角色（owner 老闆／manager 店長／cashier 收銀員）", "manager")
        .expects_password("密碼（至少 12 字元）", "test-password-only")
        .expects_password("再次輸入密碼", "test-password-only")
        .await
        .assert_successful();
    let user = User::query()
        .filter(User::email.eq("local-manager"))
        .first()
        .await?
        .unwrap();
    assert_eq!(user.role, "manager");
    let response = app
        .post("/pos-session")
        .json(json!({"email":"local-manager", "password":"test-password-only"}))
        .await;
    response.assert_ok().assert_authenticated_as(&user);
    assert!(!response.text().contains("test-password-only"));
    assert!(!response.text().contains("password"));
    Ok(())
}

#[laravel::test]
async fn short_password_rejected(app: Application) {
    app.command("users:create --account short --role cashier")
        .expects_password("密碼（至少 12 字元）", "short")
        .expects_password("再次輸入密碼", "short")
        .await
        .assert_failed()
        .assert_error_output_contains("至少 12 字元");
    app.assert_database_count("users", 0).await;
}

#[laravel::test]
async fn mismatched_confirmation_rejected(app: Application) {
    app.command("users:create --account mismatch --role cashier")
        .expects_password("密碼（至少 12 字元）", "test-password-only")
        .expects_password("再次輸入密碼", "another-test-password")
        .await
        .assert_failed()
        .assert_error_output_contains("兩次密碼不一致");
    app.assert_database_count("users", 0).await;
}

#[laravel::test]
async fn duplicate_account_rejected(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "duplicate",
        email: "duplicate",
        role: "cashier",
        password: "test-password-only"
    })
    .await?;
    app.command("users:create --account DUPLICATE --role manager")
        .expects_password("密碼（至少 12 字元）", "another-test-password")
        .expects_password("再次輸入密碼", "another-test-password")
        .await
        .assert_failed()
        .assert_error_output_contains("帳號已存在");
    app.assert_database_count("users", 1).await;
    Ok(())
}

#[laravel::test]
async fn wrong_and_unknown_credentials_share_error(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "cashier",
        email: "cashier",
        role: "cashier",
        password: "test-password-only"
    })
    .await?;
    let wrong = app
        .post("/pos-session")
        .json(json!({"email":"cashier", "password":"wrong-password"}))
        .await;
    let unknown = app
        .post("/pos-session")
        .json(json!({"email":"missing", "password":"wrong-password"}))
        .await;
    wrong.assert_status(422).assert_guest();
    unknown.assert_status(422).assert_guest();
    assert_eq!(wrong.json()["errors"], unknown.json()["errors"]);
    Ok(())
}

#[laravel::test]
async fn guest_blocked(app: Application) {
    app.get("/pos-protected").await.assert_redirect();
    app.get("/pos-manager")
        .header("Accept", "application/json")
        .await
        .assert_status(401);
}

#[laravel::test]
async fn cashier_denied_manager_allowed(app: Application) -> laravel::Result<()> {
    let cashier = create!(User {
        name: "cashier",
        email: "cashier",
        role: "cashier",
        password: "test-password-only"
    })
    .await?;
    let manager = create!(User {
        name: "manager",
        email: "manager",
        role: "manager",
        password: "test-password-only"
    })
    .await?;
    app.get("/pos-manager").acting_as(&cashier).await.assert_status(403);
    app.get("/pos-manager").acting_as(&manager).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn logout_revokes_old_session(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "manager",
        email: "manager",
        role: "manager",
        password: "test-password-only"
    })
    .await?;
    let login = app
        .post("/pos-session")
        .json(json!({"email":"manager", "password":"test-password-only"}))
        .await;
    login.assert_ok().assert_authenticated();
    app.get("/pos-manager").with_cookies_from(&login).await.assert_ok();
    app.delete("/pos-session")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_guest();
    app.get("/pos-manager")
        .header("Accept", "application/json")
        .with_cookies_from(&login)
        .await
        .assert_status(401);
    Ok(())
}

#[laravel::test]
async fn repeated_login_throttled(app: Application) {
    for _ in 0..5 {
        app.post("/pos-session")
            .json(json!({"email":"missing", "password":"wrong-password"}))
            .await
            .assert_status(422);
    }
    app.post("/pos-session")
        .json(json!({"email":"missing", "password":"wrong-password"}))
        .await
        .assert_status(429);
    app.travel(2.minutes());
    app.post("/pos-session")
        .json(json!({"email":"missing", "password":"wrong-password"}))
        .await
        .assert_status(422);
}

#[test]
fn invalid_role_and_bcrypt_limits_rejected() {
    use app::console::create_user::validate_account;
    for role in ["admin", "OWNER", ""] {
        assert!(validate_account("local", role, "test-password-only", "test-password-only").is_err());
    }
    assert!(validate_account("local", "owner", "test-password-only", "test-password-only").is_ok());
    assert!(validate_account("local", "cashier", &"x".repeat(73), &"x".repeat(73)).is_err());
}

#[test]
fn stdin_passwords_require_confirmation_and_preserve_spaces() {
    use app::console::create_user::{read_passwords, validate_account};
    let (password, confirmation) =
        read_passwords(std::io::Cursor::new(" test-password-only \r\n test-password-only \r\n")).unwrap();
    assert_eq!(password, " test-password-only ");
    assert!(validate_account("local", "cashier", &password, &confirmation).is_ok());
    let (password, confirmation) = read_passwords(std::io::Cursor::new("test-password-only\n")).unwrap();
    assert!(validate_account("local", "cashier", &password, &confirmation).is_err());
}

#[laravel::test]
async fn cross_site_login_without_csrf_rejected(app: Application) {
    app.post("/pos-session")
        .header("Sec-Fetch-Site", "cross-site")
        .json(json!({"email":"missing", "password":"test-password-only"}))
        .await
        .assert_status(419);
}
