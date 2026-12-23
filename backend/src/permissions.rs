//! 收銀員、店長、老闆三種角色的權限表（POS-S026）。
//!
//! 預設值照設計稿「POSRoles」的權限矩陣，目前固定寫在程式中；
//! 老闆在後台調整權限、儲存與同步屬於後續工單，尚未實作。

use laravel::context;
use serde::Serialize;

use crate::models::User;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Cashier,
    Manager,
    Owner,
}

impl Role {
    pub const ALL: [Role; 3] = [Role::Cashier, Role::Manager, Role::Owner];

    /// 只接受資料庫中完全相符的小寫角色字串，其他值一律視為無角色。
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.as_str() == value)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Role::Cashier => "cashier",
            Role::Manager => "manager",
            Role::Owner => "owner",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Role::Cashier => "收銀員",
            Role::Manager => "店長",
            Role::Owner => "老闆",
        }
    }
}

/// 某角色對某項操作的權限。`ManagerApproval` 代表收銀員要店長當場授權才可執行。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Access {
    Allowed,
    ManagerApproval,
    Denied,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    Checkout,
    HoldOrders,
    SmallDiscount,
    LargeDiscount,
    InvoiceVoidAllowance,
    OpenCashDrawer,
    CloseOwnShift,
    ForceCloseShift,
    ApproveClockCorrection,
    BackofficeLogin,
    ViewStoreRevenue,
    CrossStoreReports,
    EditPricesAndListing,
    DeleteProductsAndCategories,
    ManageInvoiceTracks,
    ManageStaff,
    AdjustPermissions,
}

impl Permission {
    pub const ALL: [Permission; 17] = [
        Permission::Checkout,
        Permission::HoldOrders,
        Permission::SmallDiscount,
        Permission::LargeDiscount,
        Permission::InvoiceVoidAllowance,
        Permission::OpenCashDrawer,
        Permission::CloseOwnShift,
        Permission::ForceCloseShift,
        Permission::ApproveClockCorrection,
        Permission::BackofficeLogin,
        Permission::ViewStoreRevenue,
        Permission::CrossStoreReports,
        Permission::EditPricesAndListing,
        Permission::DeleteProductsAndCategories,
        Permission::ManageInvoiceTracks,
        Permission::ManageStaff,
        Permission::AdjustPermissions,
    ];

    /// 回傳（代碼、分組、名稱、收銀員／店長／老闆的權限）。
    fn spec(self) -> (&'static str, &'static str, &'static str, [Access; 3]) {
        use Access::{Allowed as A, Denied as X, ManagerApproval as R};
        match self {
            Permission::Checkout => ("checkout", "收銀", "結帳收款", [A, A, A]),
            Permission::HoldOrders => ("hold_orders", "收銀", "掛單、取消掛單", [A, A, A]),
            Permission::SmallDiscount => ("small_discount", "收銀", "小額折扣（門檻內）", [A, A, A]),
            Permission::LargeDiscount => ("large_discount", "收銀", "大額折扣（超過門檻）", [R, A, A]),
            Permission::InvoiceVoidAllowance => ("invoice_void_allowance", "收銀", "發票作廢與折讓", [R, A, A]),
            Permission::OpenCashDrawer => ("open_cash_drawer", "收銀", "開錢櫃（不交易）", [R, A, A]),
            Permission::CloseOwnShift => ("close_own_shift", "日結與打卡", "日結本班", [A, A, A]),
            Permission::ForceCloseShift => ("force_close_shift", "日結與打卡", "強制關班", [X, A, A]),
            Permission::ApproveClockCorrection => ("approve_clock_correction", "日結與打卡", "核准打卡更正", [X, A, A]),
            Permission::BackofficeLogin => ("backoffice_login", "後台", "登入後台（帳號密碼）", [X, A, A]),
            Permission::ViewStoreRevenue => ("view_store_revenue", "後台", "看本店今日營收", [X, A, A]),
            Permission::CrossStoreReports => ("cross_store_reports", "後台", "跨店報表與匯出", [X, X, A]),
            Permission::EditPricesAndListing => ("edit_prices_and_listing", "後台", "改價格、上下架", [X, A, A]),
            Permission::DeleteProductsAndCategories => {
                ("delete_products_and_categories", "後台", "刪除商品與分類", [X, X, A])
            }
            Permission::ManageInvoiceTracks => ("manage_invoice_tracks", "後台", "發票字軌管理", [X, A, A]),
            Permission::ManageStaff => ("manage_staff", "後台", "管理員工、重設 PIN", [X, A, A]),
            Permission::AdjustPermissions => ("adjust_permissions", "後台", "調整權限與折扣門檻", [X, X, A]),
        }
    }

    pub fn key(self) -> &'static str {
        self.spec().0
    }

    pub fn group(self) -> &'static str {
        self.spec().1
    }

    pub fn label(self) -> &'static str {
        self.spec().2
    }
}

const PIN_SESSION: &str = "pin_session";

/// 標記目前請求來自 PIN 登入的工作階段，由中介層在進入處理器前呼叫。
pub fn restrict_to_register() {
    context::add_hidden(PIN_SESSION, true);
}

/// 本次請求實際可用的權限：PIN 只能在收銀機使用，後台權限一律要改用帳號密碼登入。
fn effective_access(role: Role, permission: Permission) -> Access {
    let pin_session = context::get_hidden::<bool>(PIN_SESSION) == Some(true);
    if pin_session && permission.group() == "後台" {
        return Access::Denied;
    }
    access(role, permission)
}

pub fn access(role: Role, permission: Permission) -> Access {
    let index = match role {
        Role::Cashier => 0,
        Role::Manager => 1,
        Role::Owner => 2,
    };
    permission.spec().3[index]
}

/// 角色可直接執行時通過；需店長授權或不可執行時一律回 403。
/// 店長授權流程（例如輸入店長 PIN）由各功能另行處理，這裡不放行。
pub fn authorize(user: &User, permission: Permission) -> laravel::Result<Role> {
    let role = Role::parse(&user.role).ok_or_else(|| laravel::abort(403))?;
    if effective_access(role, permission) != Access::Allowed {
        return Err(laravel::abort(403));
    }
    Ok(role)
}

/// 目前使用者角色的完整權限清單，供前端決定顯示哪些操作；最終仍以各 API 檢查為準。
pub fn summary(role: Role) -> serde_json::Value {
    let permissions: Vec<_> = Permission::ALL
        .into_iter()
        .map(|permission| {
            serde_json::json!({
                "key": permission.key(),
                "group": permission.group(),
                "label": permission.label(),
                "access": effective_access(role, permission),
            })
        })
        .collect();
    serde_json::json!({
        "role": role,
        "role_label": role.label(),
        "permissions": permissions,
    })
}
