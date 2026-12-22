use laravel::db;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::actions::shifts;
use crate::models::User;

#[derive(db::FromRow)]
struct ShiftEnd {
    shift_id: i64,
    ended_by: u64,
    ended_at: Timestamp,
}

/// 關班：只有已日結的班次才能關班；重送回原紀錄。
pub async fn store(user: &User, id: i64) -> laravel::Result<serde_json::Value> {
    db::transaction(async |tx| {
        // 與日結共用班次寫入鎖，避免檢查日結與寫入關班之間被其他請求改變。
        db::query!("UPDATE shifts SET id = id WHERE id = {id}").update().await?;
        shifts::show(user, id).await?;
        if let Some(existing) = find(id).await? {
            return Ok(ended(existing));
        }
        if !is_closed(id).await? {
            return Err(laravel::abort(409));
        }
        let now = laravel::now();
        let ended_by = user.id;
        db::query!(
            tx,
            "INSERT INTO shift_ends (shift_id, ended_by, ended_at) VALUES ({id}, {ended_by}, {now})"
        )
        .insert()
        .await?;
        // 回傳資料庫實際存下的紀錄，避免時間精度與重送、查詢不一致。
        Ok(ended(find(id).await?.or_abort(404)?))
    })
    .await
}

/// 關班前檢查與目前狀態。
pub async fn show(user: &User, id: i64) -> laravel::Result<serde_json::Value> {
    shifts::show(user, id).await?;
    let end = find(id).await?;
    let missing: Vec<&str> = if is_closed(id).await? {
        vec![]
    } else {
        vec!["shift_close"]
    };
    Ok(serde_json::json!({
        "shift_id": id,
        "can_end": end.is_none() && missing.is_empty(),
        "missing": missing,
        "ended_by": end.as_ref().map(|end| end.ended_by),
        "ended_at": end.as_ref().map(|end| end.ended_at),
    }))
}

async fn find(id: i64) -> laravel::Result<Option<ShiftEnd>> {
    db::query!("SELECT * FROM shift_ends WHERE shift_id = {id}")
        .select_one_as::<ShiftEnd>()
        .await
}

async fn is_closed(id: i64) -> laravel::Result<bool> {
    let rows = db::query!("SELECT shift_id FROM shift_closes WHERE shift_id = {id}")
        .select_as::<i64>()
        .await?;
    Ok(!rows.is_empty())
}

fn ended(end: ShiftEnd) -> serde_json::Value {
    serde_json::json!({"shift_id": end.shift_id, "ended_by": end.ended_by, "ended_at": end.ended_at})
}
