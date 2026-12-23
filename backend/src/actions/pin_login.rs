//! 4 位數 PIN 登入與錯誤次數鎖定（POS-S036）。次數與時間依設計稿「POSPinLogin」：連續錯 5 次暫停 5 分鐘。
//!
//! 每次嘗試都先在資料庫扣掉一次機會，才開始比對 PIN；同時送出再多請求，鎖定前也只比對得到 5 次。
//! 不存在、未設定 PIN、已停用的帳號走完全相同的流程，不能由回應、次數或時間分辨。

use laravel::db;
use laravel::hash::{self, Password, PasswordHash};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{PinLoginAttempt, User};

/// 工作階段中記錄登入當下的 PIN 版本；有這個鍵就代表以 PIN 登入。
pub const SESSION_KEY: &str = "pin_login_version";

pub const MAX_ATTEMPTS: i64 = 5;
pub const LOCK_MINUTES: i64 = 5;
/// 超過這段時間沒有再嘗試的紀錄就清除，避免亂填的帳號讓資料表無限長大。
const FORGET_HOURS: i64 = 24;

pub enum Outcome {
    LoggedIn(Box<User>),
    Rejected { remaining: i64 },
    Locked { until: Timestamp },
}

pub async fn attempt(account: &str, pin: &Password) -> laravel::Result<Outcome> {
    let reserved = reserve(account).await?;
    if reserved.failed_count > MAX_ATTEMPTS {
        return Ok(rejection(&reserved));
    }

    let user = User::query()
        .filter(User::email.eq(account))
        .first()
        .await?
        .filter(User::can_use_pin);
    let matches = check(pin, user.as_ref().and_then(|user| user.pin.as_ref())).await?;
    match user.filter(|_| matches) {
        Some(user) => confirm(account, &user, &reserved).await,
        None => Ok(rejection(&reserved)),
    }
}

pub async fn clear(account: &str) -> laravel::Result<()> {
    let account = account.to_lowercase();
    db::query!("DELETE FROM pin_login_attempts WHERE account = {account}")
        .delete()
        .await?;
    Ok(())
}

/// 比對前先記下這次嘗試。鎖定中回傳的次數會大於上限，且不延長鎖定時間。
async fn reserve(account: &str) -> laravel::Result<PinLoginAttempt> {
    let now = laravel::now();
    let forget_before = now.minus(FORGET_HOURS.hours()).timestamp();
    let lock_until = now.plus(LOCK_MINUTES.minutes()).timestamp();
    let now = now.timestamp();
    db::transaction(async |tx| {
        // 交易的第一個動作必須是寫入，先取得 SQLite 寫入鎖，後面的讀取與更新才不會被其他嘗試插隊。
        db::query!(tx, "DELETE FROM pin_login_attempts WHERE updated_at < {forget_before}")
            .delete()
            .await?;
        let previous = db::query!(
            tx,
            "SELECT failed_count, locked_until FROM pin_login_attempts WHERE account = {account}"
        )
        .select_one_as::<PinLoginAttempt>()
        .await?
        .filter(|attempt| attempt.locked_until.is_none_or(|until| until > now));
        if let Some(locked) = previous.as_ref().filter(|attempt| attempt.locked_until.is_some()) {
            return Ok(PinLoginAttempt {
                failed_count: MAX_ATTEMPTS + 1,
                locked_until: locked.locked_until,
            });
        }

        let failed_count = previous.map_or(0, |attempt| attempt.failed_count) + 1;
        let locked_until = (failed_count >= MAX_ATTEMPTS).then_some(lock_until);
        db::query!(
            tx,
            "INSERT INTO pin_login_attempts (account, failed_count, locked_until, updated_at)
            VALUES ({account}, {failed_count}, {locked_until}, {now})
            ON CONFLICT (account) DO UPDATE SET failed_count = excluded.failed_count,
                locked_until = excluded.locked_until, updated_at = excluded.updated_at"
        )
        .insert()
        .await?;
        Ok(PinLoginAttempt {
            failed_count,
            locked_until,
        })
    })
    .await
}

/// PIN 正確後再確認一次：比對期間若已停用、重設 PIN 或被其他嘗試鎖定，就不放行。
async fn confirm(account: &str, user: &User, reserved: &PinLoginAttempt) -> laravel::Result<Outcome> {
    let id = user.id;
    db::transaction(async |tx| {
        db::query!(tx, "UPDATE users SET id = id WHERE id = {id}")
            .update()
            .await?;
        let current = User::find(id)
            .await?
            .filter(|current| current.can_use_pin() && current.pin_version == user.pin_version);
        let Some(current) = current else {
            return Ok(rejection(reserved));
        };
        let attempt = db::query!(
            tx,
            "SELECT failed_count, locked_until FROM pin_login_attempts WHERE account = {account}"
        )
        .select_one_as::<PinLoginAttempt>()
        .await?;
        if let Some(until) = attempt.and_then(|attempt| attempt.locked_until)
            && reserved.failed_count < MAX_ATTEMPTS
        {
            return Ok(Outcome::Locked { until });
        }
        clear(account).await?;
        Ok(Outcome::LoggedIn(Box::new(current)))
    })
    .await
}

fn rejection(attempt: &PinLoginAttempt) -> Outcome {
    match attempt.locked_until {
        Some(until) => Outcome::Locked { until },
        None => Outcome::Rejected {
            remaining: MAX_ATTEMPTS - attempt.failed_count,
        },
    }
}

/// 沒有可用雜湊時也花一次相同成本的雜湊時間；雜湊成本與目前設定不同時同理，做法同框架的密碼登入。
async fn check(pin: &Password, hash: Option<&PasswordHash>) -> laravel::Result<bool> {
    match hash {
        Some(hash) if !hash::needs_rehash(hash) => Ok(hash::check(pin, hash).await),
        Some(hash) => {
            let (matches, spent) = tokio::join!(hash::check(pin, hash), hash::make(pin));
            spent?;
            Ok(matches)
        }
        None => {
            hash::make(pin).await?;
            Ok(false)
        }
    }
}
