use crate::models::User;
use laravel::console::{Console, command};
use laravel::model::create;
use std::io::{self, BufRead};

pub fn validate_account(account: &str, role: &str, password: &str, confirmation: &str) -> Result<(), &'static str> {
    if account.is_empty() || account.len() > 255 || account.chars().any(char::is_control) {
        return Err("帳號需為 1～255 bytes 且不可包含控制字元。");
    }
    if !matches!(role, "owner" | "manager" | "cashier") {
        return Err("角色必須是 owner、manager 或 cashier。");
    }
    if password.chars().count() < 12 || password.len() > 72 {
        return Err("密碼至少 12 字元且最多 72 bytes。");
    }
    if password != confirmation {
        return Err("兩次密碼不一致。");
    }
    Ok(())
}

pub fn read_passwords(reader: impl BufRead) -> io::Result<(String, String)> {
    let mut lines = reader.lines();
    Ok((
        lines.next().transpose()?.unwrap_or_default(),
        lines.next().transpose()?.unwrap_or_default(),
    ))
}

/// 建立本機收銀帳號，不提供預設帳密。
#[command("users:create")]
pub async fn create_user(
    #[arg(long)] account: Option<String>,
    #[arg(long)] role: Option<String>,
    #[arg(long)] password_stdin: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    if password_stdin && (account.is_none() || role.is_none()) {
        console.error("--password-stdin 必須同時指定 --account 與 --role。");
        return Ok(1);
    }
    let account = match account {
        Some(value) => value,
        None => console.ask("帳號（email 或使用者名稱）").required(true).await?,
    };
    let account = account.trim().to_lowercase();
    let role = match role {
        Some(value) => value,
        None => {
            console
                .ask("角色（owner 老闆／manager 店長／cashier 收銀員）")
                .required(true)
                .await?
        }
    };
    let (password, confirmation) = if password_stdin {
        read_passwords(io::stdin().lock())?
    } else {
        (
            console.password("密碼（至少 12 字元）").required(true).await?,
            console.password("再次輸入密碼").required(true).await?,
        )
    };
    if let Err(message) = validate_account(&account, &role, &password, &confirmation) {
        console.error(message);
        return Ok(1);
    }
    if User::query().filter(User::email.eq(&account)).exists().await? {
        console.error("帳號已存在。");
        return Ok(1);
    }
    create!(User {
        name: &account,
        email: &account,
        role: &role,
        password: &password
    })
    .await?;
    console.success("帳號已建立。");
    Ok(0)
}
