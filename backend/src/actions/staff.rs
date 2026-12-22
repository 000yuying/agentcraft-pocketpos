//! 店長與老闆管理員工的 PIN 與在職狀態（POS-S036）。

use laravel::db;
use laravel::hash::{self, Password};
use laravel::prelude::*;

use crate::actions::pin_login;
use crate::models::{PinLoginAttempt, User};
use crate::permissions::{self, Permission, Role};

/// 重設後舊 PIN 與以舊 PIN 登入的工作階段立即失效，並解除鎖定。
pub async fn reset_pin(actor: &User, id: u64, pin: &Password) -> laravel::Result<serde_json::Value> {
    let staff = find_managed(actor, id, true).await?;
    if !staff.can_use_pin() {
        return Err(laravel::abort_with(409, "此帳號不可使用 PIN 登入。"));
    }
    let pin = hash::make(pin).await?;
    let now = laravel::now();
    db::transaction(async |tx| {
        db::query!(
            tx,
            "UPDATE users SET pin = {pin}, pin_version = pin_version + 1, updated_at = {now} WHERE id = {id}"
        )
        .update()
        .await?;
        pin_login::clear(&staff.email).await
    })
    .await?;
    state(id).await
}

pub async fn unlock_pin(actor: &User, id: u64) -> laravel::Result<serde_json::Value> {
    let staff = find_managed(actor, id, true).await?;
    pin_login::clear(&staff.email).await?;
    state(id).await
}

/// 停用後不能再登入；既有工作階段一併刪除，日後復職也不會恢復。
pub async fn deactivate(actor: &User, id: u64) -> laravel::Result<serde_json::Value> {
    find_managed(actor, id, false).await?;
    let now = laravel::now();
    db::transaction(async |tx| {
        db::query!(
            tx,
            "UPDATE users SET deactivated_at = {now}, pin_version = pin_version + 1, updated_at = {now}
            WHERE id = {id} AND deactivated_at IS NULL"
        )
        .update()
        .await?;
        db::query!(tx, "DELETE FROM sessions WHERE user_id = {id}")
            .delete()
            .await?;
        Ok(())
    })
    .await?;
    state(id).await
}

pub async fn reactivate(actor: &User, id: u64) -> laravel::Result<serde_json::Value> {
    find_managed(actor, id, false).await?;
    let now = laravel::now();
    db::query!(
        "UPDATE users SET deactivated_at = NULL, updated_at = {now} WHERE id = {id} AND deactivated_at IS NOT NULL"
    )
    .update()
    .await?;
    state(id).await
}

/// 只能管理職級低於自己的員工；`allow_self` 讓店長可設定自己的 PIN，但任何人都不能停用自己。
async fn find_managed(actor: &User, id: u64, allow_self: bool) -> laravel::Result<User> {
    let role = permissions::authorize(actor, Permission::ManageStaff)?;
    let staff = User::find(id).await?.or_abort(404)?;
    let allowed = match (role, Role::parse(&staff.role)) {
        _ if staff.id == actor.id => allow_self,
        (Role::Owner, Some(Role::Manager | Role::Cashier)) | (Role::Manager, Some(Role::Cashier)) => true,
        _ => false,
    };
    if !allowed {
        return Err(laravel::abort(403));
    }
    Ok(staff)
}

async fn state(id: u64) -> laravel::Result<serde_json::Value> {
    let staff = User::find(id).await?.or_abort(404)?;
    let account = staff.email.to_lowercase();
    let now = laravel::now().timestamp();
    let locked_until =
        db::query!("SELECT failed_count, locked_until FROM pin_login_attempts WHERE account = {account}")
            .select_one_as::<PinLoginAttempt>()
            .await?
            .and_then(|attempt| attempt.locked_until)
            .filter(|until| *until > now);
    Ok(serde_json::json!({
        "id": staff.id,
        "name": staff.name,
        "role": staff.role,
        "has_pin": staff.pin.is_some(),
        "pin_locked_until": locked_until,
        "deactivated_at": staff.deactivated_at,
    }))
}
