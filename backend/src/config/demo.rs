use laravel::config::Section;

/// 公開示範站設定。示範模式預設關閉；開啟時必須提供合格的共用密碼。
#[derive(Debug, Clone, Section)]
pub struct Demo {
    #[env("POCKETPOS_DEMO_MODE")]
    pub mode: Option<bool>,
    #[env("POCKETPOS_DEMO_PASSWORD")]
    pub password: Option<String>,
    /// 只用於畫面顯示；實際重置由主機排程執行 `demo:reset`。
    #[env("POCKETPOS_DEMO_RESET_MINUTES")]
    pub reset_minutes: Option<u32>,
    /// 可信任的代理位址或網段，以逗號分隔；未設定時不信任任何代理。
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted_proxies: Vec<String>,
}

pub const ACCOUNTS: [(&str, &str, &str); 2] = [
    ("manager@test.com", "manager", "店長"),
    ("cashier@test.com", "cashier", "收銀員"),
];

impl Demo {
    /// 示範模式開啟且密碼合格時，回傳共用密碼。
    pub fn active_password(&self) -> Option<&str> {
        if self.mode != Some(true) {
            return None;
        }
        self.password.as_deref().filter(|p| valid_password(p))
    }

    pub fn minutes(&self) -> u32 {
        self.reset_minutes.filter(|m| *m > 0).unwrap_or(60)
    }

    pub fn proxies(&self) -> Vec<String> {
        self.trusted_proxies
            .iter()
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect()
    }
}

/// 與 `users:create` 相同的密碼規則：至少 12 字元、最多 72 bytes。
pub fn valid_password(password: &str) -> bool {
    password.chars().count() >= 12 && password.len() <= 72
}
