use laravel::console::{Console, command};
use laravel::db;
use laravel::model::create;

use crate::config::demo::{ACCOUNTS, Demo};
use crate::models::User;

/// 重置公開示範站：清除 PIN 嘗試紀錄、發票字軌與領號、交易與退款、後台商品資料、打卡紀錄、班次、班次現金交易、日結、關班、所有帳號與登入 Session，重建店長與收銀員示範帳號（不設定 PIN）。
/// 收銀台畫面的交易紀錄仍存在訪客自己的瀏覽器，不受此指令影響。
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
        db::query!(tx, "DELETE FROM invoice_numbers").delete().await?;
        db::query!(tx, "DELETE FROM invoice_tracks").delete().await?;
        db::query!(tx, "DELETE FROM sessions").delete().await?;
        db::query!(tx, "DELETE FROM pin_login_attempts").delete().await?;
        // 依外鍵順序：退款參照交易與帳號，交易參照帳號。
        db::query!(tx, "DELETE FROM pos_refunds").delete().await?;
        db::query!(tx, "DELETE FROM pos_transactions").delete().await?;
        // 依外鍵順序清除後台商品資料，之後才能刪除帳號。
        db::query!(tx, "DELETE FROM pos_product_prices").delete().await?;
        db::query!(tx, "DELETE FROM pos_products").delete().await?;
        db::query!(tx, "DELETE FROM pos_categories").delete().await?;
        // 打卡紀錄以外鍵指向帳號，須先於帳號清除，否則重置會失敗。
        db::query!(tx, "DELETE FROM time_clock_events").delete().await?;
        // 依外鍵順序：關班與日結參照班次與帳號，班次交易參照班次，班次參照帳號。
        db::query!(tx, "DELETE FROM shift_ends").delete().await?;
        db::query!(tx, "DELETE FROM shift_closes").delete().await?;
        // 關班後的鎖定觸發器會擋下刪除該班交易；同一個資料庫交易內先清空關班時間解除鎖定，
        // 不刪改觸發器本身。整段失敗會一併還原，其他連線看不到中間狀態。
        db::query!(tx, "UPDATE shifts SET closed_at = NULL WHERE closed_at IS NOT NULL")
            .update()
            .await?;
        db::query!(tx, "DELETE FROM shift_transactions").delete().await?;
        db::query!(tx, "DELETE FROM shifts").delete().await?;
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
