use laravel::db;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

use crate::models::{TimeClockEvent, User};
use crate::time_clock::{ClockError, ClockKind, Event, summarize};

fn authorize_role(user: &User) -> laravel::Result<()> {
    if user.role != "cashier" && user.role != "manager" {
        return Err(laravel::abort(403));
    }
    Ok(())
}

fn invalid(field: &str, message: impl ToString) -> laravel::Error {
    let mut errors = InvalidInput::new();
    errors.add(field, message.to_string());
    errors.into()
}

async fn events_of(user_id: u64) -> laravel::Result<Vec<TimeClockEvent>> {
    db::query!("SELECT * FROM time_clock_events WHERE user_id = {user_id} ORDER BY occurred_at, id")
        .select_as::<TimeClockEvent>()
        .await
}

fn replay(events: &[TimeClockEvent]) -> laravel::Result<crate::time_clock::Summary> {
    let parsed = events
        .iter()
        .map(|event| {
            Ok(Event {
                kind: ClockKind::parse(&event.kind).ok_or(ClockError::UnknownKind)?,
                occurred_at: event.occurred_at,
            })
        })
        .collect::<Result<Vec<_>, ClockError>>()
        .map_err(|error| invalid("kind", error))?;
    summarize(&parsed).map_err(|error| invalid("kind", error))
}

/// 打卡是只新增、不修改的紀錄；相同 request_key 與內容重送回原紀錄，內容不同回 409。
pub async fn store(
    user: &User,
    request_key: &str,
    kind: &str,
    device_code: &str,
    occurred_at: Timestamp,
) -> laravel::Result<TimeClockEvent> {
    authorize_role(user)?;
    let kind = ClockKind::parse(kind).ok_or_else(|| invalid("kind", "打卡種類不正確。"))?;
    let kind_text = kind.as_str();
    // 資料庫只保存到微秒，先截斷才能和重送、查詢的結果一致。
    let occurred_at = Timestamp::from_microsecond(occurred_at.as_microsecond())
        .map_err(|_| invalid("occurred_at", "打卡時間超出範圍。"))?;
    let user_id = user.id;
    db::transaction(async |tx| {
        // SQLite 沒有 SELECT FOR UPDATE；先取得寫入鎖，避免兩台機器同時打卡造成狀態競態。
        db::query!(tx, "UPDATE users SET id = id WHERE id = {user_id}")
            .update()
            .await?;
        let existing = db::query!(
            tx,
            "SELECT * FROM time_clock_events WHERE user_id = {user_id} AND request_key = {request_key}"
        )
        .select_one_as::<TimeClockEvent>()
        .await?;
        if let Some(existing) = existing {
            if existing.kind != kind_text
                || existing.device_code != device_code
                || existing.occurred_at.as_microsecond() != occurred_at.as_microsecond()
            {
                return Err(laravel::abort(409));
            }
            return Ok(existing);
        }
        let events = events_of(user_id).await?;
        let summary = replay(&events)?;
        if summary.state.next(kind).is_none() {
            return Err(laravel::abort(409));
        }
        if events.last().is_some_and(|last| occurred_at < last.occurred_at) {
            return Err(invalid("occurred_at", ClockError::BeforeLastEvent));
        }
        let now = laravel::now();
        db::query!(
            tx,
            "INSERT INTO time_clock_events (user_id, request_key, kind, device_code, occurred_at, created_at, updated_at)
            VALUES ({user_id}, {request_key}, {kind_text}, {device_code}, {occurred_at}, {now}, {now})"
        )
        .insert()
        .await?;
        db::query!(
            tx,
            "SELECT * FROM time_clock_events WHERE user_id = {user_id} AND request_key = {request_key}"
        )
        .select_one_as::<TimeClockEvent>()
        .await?
        .or_abort(404)
    })
    .await
}

/// 本人看自己的紀錄；店長可看任何帳號。
pub async fn show(user: &User, target: u64) -> laravel::Result<Value> {
    authorize_role(user)?;
    if target != user.id {
        if user.role != "manager" {
            return Err(laravel::abort(403));
        }
        db::query!("SELECT id FROM users WHERE id = {target}")
            .select_one_as::<i64>()
            .await?
            .or_abort(404)?;
    }
    let events = events_of(target).await?;
    let summary = replay(&events)?;
    Ok(json!({
        "user_id": target,
        "state": summary.state,
        "allowed_actions": summary.state.allowed(),
        "completed_work_seconds": summary.completed_work_seconds,
        "events": events,
    }))
}
