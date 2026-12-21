use laravel::console::{Console, command};
use laravel::db;
use laravel::model::create;

use crate::config::demo::{ACCOUNTS, Demo};
use crate::models::User;

/// 重置公開示範站：清除所有帳號、登入 Session 與後台商品資料，重建店長與收銀員示範帳號。
/// 交易紀錄存在訪客自己的瀏覽器，伺服器端沒有交易資料可清。
#[command("demo:reset")]
pub async fn demo_reset(console: &mut Console) -> laravel::Result<u8> {
    let config = laravel::config();
    let demo = config.section::<Demo>();
    let Some(password) = demo.active_password() else {
        console.error("未開啟示範模式（POCKETPOS_DEMO_MODE=true）或示範密碼不合格（至少 12 字元），拒絕重置。");
        return Ok(1);
    };
    let password = password.to_owned();
    let started = std::time::Instant::now();
    db::transaction(async |tx| {
        db::query!(tx, "DELETE FROM sessions").delete().await?;
        // 依外鍵順序清除後台商品資料，之後才能刪除帳號。
        db::query!(tx, "DELETE FROM pos_product_prices").delete().await?;
        db::query!(tx, "DELETE FROM pos_products").delete().await?;
        db::query!(tx, "DELETE FROM pos_categories").delete().await?;
        db::query!(tx, "DELETE FROM users").delete().await?;
        for (email, role, _) in ACCOUNTS {
            create!(User {
                name: email,
                email: email,
                role: role,
                password: password.as_str()
            })
            .await?;
        }
        Ok(())
    })
    .await?;
    console.success(format!(
        "示範資料已重置：示範帳號 {} 個，既有登入已全部登出，耗時 {} ms。",
        ACCOUNTS.len(),
        started.elapsed().as_millis()
    ));
    Ok(0)
}
