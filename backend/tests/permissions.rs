use app::models::User;
use app::permissions::{Access, Permission, Role, access, authorize};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

const TEST_PASSWORD: &str = "test-password-only";

// 設計稿 POSRoles 的預設權限表：A 允許、R 需店長授權、X 不可；順序為收銀員、店長、老闆。
const DESIGN_MATRIX: [(&str, &str); 17] = [
    ("checkout", "AAA"),
    ("hold_orders", "AAA"),
    ("small_discount", "AAA"),
    ("large_discount", "RAA"),
    ("invoice_void_allowance", "RAA"),
    ("open_cash_drawer", "RAA"),
    ("close_own_shift", "AAA"),
    ("force_close_shift", "XAA"),
    ("approve_clock_correction", "XAA"),
    ("backoffice_login", "XAA"),
    ("view_store_revenue", "XAA"),
    ("cross_store_reports", "XXA"),
    ("edit_prices_and_listing", "XAA"),
    ("delete_products_and_categories", "XXA"),
    ("manage_invoice_tracks", "XAA"),
    ("manage_staff", "XAA"),
    ("adjust_permissions", "XXA"),
];

fn code(access: Access) -> char {
    match access {
        Access::Allowed => 'A',
        Access::ManagerApproval => 'R',
        Access::Denied => 'X',
    }
}

fn spec() -> Value {
    serde_json::from_str(include_str!("../../docs/api/openapi.json")).unwrap()
}

async fn user(role: &str) -> laravel::Result<User> {
    create!(User {
        name: role,
        email: format!("{role}-account"),
        role: role,
        password: TEST_PASSWORD
    })
    .await
}

#[test]
fn matrix_matches_design_defaults() {
    assert_eq!(Permission::ALL.len(), DESIGN_MATRIX.len());
    for (permission, (key, codes)) in Permission::ALL.into_iter().zip(DESIGN_MATRIX) {
        assert_eq!(permission.key(), key);
        let actual: String = Role::ALL
            .into_iter()
            .map(|role| code(access(role, permission)))
            .collect();
        assert_eq!(actual, codes, "{key} 的權限與設計稿不同");
    }
}

#[test]
fn only_exact_lowercase_roles_are_recognized() {
    assert_eq!(Role::parse("cashier"), Some(Role::Cashier));
    assert_eq!(Role::parse("manager"), Some(Role::Manager));
    assert_eq!(Role::parse("owner"), Some(Role::Owner));
    for value in ["", "OWNER", "Manager", " owner", "admin"] {
        assert_eq!(Role::parse(value), None, "{value:?} 不應視為有效角色");
    }
}

#[laravel::test]
async fn authorize_allows_only_direct_access(_app: Application) -> laravel::Result<()> {
    let cashier = user("cashier").await?;
    let manager = user("manager").await?;
    let owner = user("owner").await?;
    let unknown = user("admin").await?;

    assert_eq!(authorize(&cashier, Permission::Checkout)?, Role::Cashier);
    // 需店長授權的操作，收銀員本人呼叫時一律拒絕。
    assert!(authorize(&cashier, Permission::LargeDiscount).is_err());
    assert!(authorize(&cashier, Permission::BackofficeLogin).is_err());
    assert_eq!(authorize(&manager, Permission::ManageStaff)?, Role::Manager);
    assert!(authorize(&manager, Permission::DeleteProductsAndCategories).is_err());
    assert!(authorize(&manager, Permission::AdjustPermissions).is_err());
    for permission in Permission::ALL {
        assert_eq!(authorize(&owner, permission)?, Role::Owner);
        assert!(authorize(&unknown, permission).is_err());
    }
    Ok(())
}

#[laravel::test]
async fn each_role_reads_own_permissions(app: Application) -> laravel::Result<()> {
    for (role, label) in [("cashier", "收銀員"), ("manager", "店長"), ("owner", "老闆")] {
        let account = user(role).await?;
        let response = app.get("/pos-permissions").acting_as(&account).await;
        response.assert_ok();
        let body = response.json();
        assert_eq!(body["role"], role);
        assert_eq!(body["role_label"], label);
        let entries = body["permissions"].as_array().unwrap();
        assert_eq!(entries.len(), DESIGN_MATRIX.len());
        let column = ["cashier", "manager", "owner"]
            .iter()
            .position(|value| *value == role)
            .unwrap();
        for (entry, (key, codes)) in entries.iter().zip(DESIGN_MATRIX) {
            assert_eq!(entry["key"], key);
            let expected = match codes.as_bytes()[column] {
                b'A' => "allowed",
                b'R' => "manager_approval",
                _ => "denied",
            };
            assert_eq!(entry["access"], expected, "{role} 的 {key}");
            assert!(entry["group"].as_str().is_some_and(|group| !group.is_empty()));
            assert!(entry["label"].as_str().is_some_and(|label| !label.is_empty()));
        }
    }
    Ok(())
}

#[laravel::test]
async fn permissions_require_login(app: Application) {
    app.get("/pos-permissions")
        .header("Accept", "application/json")
        .await
        .assert_status(401);
}

#[laravel::test]
async fn unknown_role_gets_403_on_permissions(app: Application) -> laravel::Result<()> {
    for role in ["", "admin", "OWNER"] {
        let account = create!(User {
            name: "unknown",
            email: format!("unknown-{role}-account"),
            role: role,
            password: TEST_PASSWORD
        })
        .await?;
        app.get("/pos-permissions")
            .header("Accept", "application/json")
            .acting_as(&account)
            .await
            .assert_status(403);
    }
    Ok(())
}

#[laravel::test]
async fn permissions_response_matches_contract(app: Application) -> laravel::Result<()> {
    let spec = spec();
    let schemas = &spec["components"]["schemas"];
    let enum_of = |value: &Value| -> Vec<String> {
        value["enum"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item.as_str().unwrap().to_string())
            .collect()
    };
    let roles = enum_of(&schemas["Role"]);
    let keys = enum_of(&schemas["PermissionEntry"]["properties"]["key"]);
    let accesses = enum_of(&schemas["PermissionEntry"]["properties"]["access"]);
    assert_eq!(roles, ["cashier", "manager", "owner"]);
    assert_eq!(keys, DESIGN_MATRIX.map(|(key, _)| key));

    let operation = &spec["paths"]["/pos-permissions"]["get"]["responses"];
    for status in ["200", "401", "403"] {
        assert!(operation[status].is_object(), "契約缺少 {status} 回應");
    }

    let owner = user("owner").await?;
    let body = app.get("/pos-permissions").acting_as(&owner).await.json();
    for field in schemas["RolePermissions"]["required"].as_array().unwrap() {
        assert!(body.get(field.as_str().unwrap()).is_some(), "缺少欄位 {field}");
    }
    assert!(roles.contains(&body["role"].as_str().unwrap().to_string()));
    for entry in body["permissions"].as_array().unwrap() {
        for field in schemas["PermissionEntry"]["required"].as_array().unwrap() {
            assert!(entry.get(field.as_str().unwrap()).is_some(), "缺少欄位 {field}");
        }
        assert!(keys.contains(&entry["key"].as_str().unwrap().to_string()));
        assert!(accesses.contains(&entry["access"].as_str().unwrap().to_string()));
    }
    Ok(())
}

#[laravel::test]
async fn owner_account_can_be_created_and_log_in(app: Application) -> laravel::Result<()> {
    app.command("users:create --account local-owner --role owner")
        .expects_password("密碼（至少 12 字元）", TEST_PASSWORD)
        .expects_password("再次輸入密碼", TEST_PASSWORD)
        .await
        .assert_successful();
    let owner = User::query()
        .filter(User::email.eq("local-owner"))
        .first()
        .await?
        .unwrap();
    assert_eq!(owner.role, "owner");
    app.post("/pos-session")
        .json(json!({"email":"local-owner", "password": TEST_PASSWORD}))
        .await
        .assert_ok()
        .assert_authenticated_as(&owner);
    app.command("users:create --account local-admin --role admin")
        .expects_password("密碼（至少 12 字元）", TEST_PASSWORD)
        .expects_password("再次輸入密碼", TEST_PASSWORD)
        .await
        .assert_failed()
        .assert_error_output_contains("角色必須是 owner、manager 或 cashier");
    Ok(())
}

// 本工單不改既有端點：老闆目前仍無法使用店長授權與班次 API，是否開放待本人決定。
#[laravel::test]
async fn existing_endpoints_keep_rejecting_owner(app: Application) -> laravel::Result<()> {
    let owner = user("owner").await?;
    app.get("/pos-manager").acting_as(&owner).await.assert_status(403);
    app.post("/pos-shifts")
        .acting_as(&owner)
        .json(json!({"request_key": "o".repeat(12), "opening_cash": 0}))
        .await
        .assert_status(403);
    Ok(())
}
