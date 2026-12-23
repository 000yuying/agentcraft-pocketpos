use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

use crate::models::User;
use crate::models::invoice_track::{InvoiceNumber, InvoiceTrack};

pub struct NewTrack<'a> {
    pub request_key: &'a str,
    pub track: &'a str,
    pub period: Option<&'a str>,
    pub start_number: i64,
    pub end_number: i64,
}

pub async fn index(user: &User, low_threshold: Option<i64>) -> laravel::Result<Value> {
    authorize_manager(user)?;
    let tracks = db::query!("SELECT * FROM invoice_tracks ORDER BY id")
        .select_as::<InvoiceTrack>()
        .await?;
    let tracks: Vec<Value> = tracks.iter().map(|track| view(track, low_threshold)).collect();
    Ok(json!({ "tracks": tracks }))
}

pub async fn store(user: &User, new: NewTrack<'_>) -> laravel::Result<Value> {
    authorize_manager(user)?;
    if new.end_number < new.start_number {
        return Err(invalid("end_number", "結束號碼不可小於起始號碼。"));
    }
    let created_by = user.id;
    let NewTrack {
        request_key,
        track,
        period,
        start_number,
        end_number,
    } = new;
    let now = laravel::now();
    db::transaction(async |tx| {
        // 先取得 SQLite 寫入鎖，重疊檢查與寫入才不會被同時匯入的另一筆穿插。
        db::query!(tx, "UPDATE invoice_tracks SET id = id WHERE id = -1")
            .update()
            .await?;
        if let Some(existing) = db::query!(tx, "SELECT * FROM invoice_tracks WHERE request_key = {request_key}")
            .select_one_as::<InvoiceTrack>()
            .await?
        {
            let same = existing.track == track
                && existing.period.as_deref() == period
                && existing.start_number == start_number
                && existing.end_number == end_number;
            if !same {
                return Err(laravel::abort(409));
            }
            return Ok(view(&existing, None));
        }
        let overlaps = db::query!(
            tx,
            "SELECT COUNT(*) FROM invoice_tracks
            WHERE track = {track} AND start_number <= {end_number} AND end_number >= {start_number}"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
        if overlaps > 0 {
            return Err(laravel::abort(409));
        }
        db::query!(
            tx,
            "INSERT INTO invoice_tracks
            (created_by, request_key, track, period, start_number, end_number, next_number, created_at, updated_at)
            VALUES ({created_by}, {request_key}, {track}, {period}, {start_number}, {end_number}, {start_number}, {now}, {now})"
        )
        .insert()
        .await?;
        let saved = db::query!(tx, "SELECT * FROM invoice_tracks WHERE request_key = {request_key}")
            .select_one_as::<InvoiceTrack>()
            .await?
            .or_abort(404)?;
        Ok(view(&saved, None))
    })
    .await
}

/// 從指定字軌取下一個號碼。同一個 request_key 重送回同一個號碼；號碼用完回 409。
pub async fn assign_number(user: &User, track_id: i64, request_key: &str) -> laravel::Result<Value> {
    if user.role != "cashier" && user.role != "manager" {
        return Err(laravel::abort(403));
    }
    let user_id = user.id;
    let now = laravel::now();
    db::transaction(async |tx| {
        db::query!(tx, "UPDATE invoice_tracks SET id = id WHERE id = {track_id}")
            .update()
            .await?;
        let track = db::query!(tx, "SELECT * FROM invoice_tracks WHERE id = {track_id}")
            .select_one_as::<InvoiceTrack>()
            .await?
            .or_abort(404)?;
        let existing = db::query!(
            tx,
            "SELECT * FROM invoice_numbers WHERE track_id = {track_id} AND request_key = {request_key}"
        )
        .select_one_as::<InvoiceNumber>()
        .await?;
        if let Some(number) = existing {
            return Ok(number_view(&number, &track));
        }
        if track.next_number > track.end_number {
            return Err(laravel::abort(409));
        }
        let number = track.next_number;
        db::query!(
            tx,
            "INSERT INTO invoice_numbers (track_id, user_id, request_key, number, created_at, updated_at)
            VALUES ({track_id}, {user_id}, {request_key}, {number}, {now}, {now})"
        )
        .insert()
        .await?;
        db::query!(
            tx,
            "UPDATE invoice_tracks SET next_number = next_number + 1, updated_at = {now} WHERE id = {track_id}"
        )
        .update()
        .await?;
        let saved = db::query!(
            tx,
            "SELECT * FROM invoice_numbers WHERE track_id = {track_id} AND request_key = {request_key}"
        )
        .select_one_as::<InvoiceNumber>()
        .await?
        .or_abort(404)?;
        let track = db::query!(tx, "SELECT * FROM invoice_tracks WHERE id = {track_id}")
            .select_one_as::<InvoiceTrack>()
            .await?
            .or_abort(404)?;
        Ok(number_view(&saved, &track))
    })
    .await
}

fn authorize_manager(user: &User) -> laravel::Result<()> {
    if user.role != "manager" {
        return Err(laravel::abort(403));
    }
    Ok(())
}

fn invalid(field: &str, message: &str) -> laravel::Error {
    let mut errors = InvalidInput::new();
    errors.add(field, message);
    errors.into()
}

fn remaining(track: &InvoiceTrack) -> i64 {
    track.end_number - track.next_number + 1
}

/// low 只在呼叫端提供門檻時計算；剩餘張數嚴格小於門檻才為 true。
fn view(track: &InvoiceTrack, low_threshold: Option<i64>) -> Value {
    json!({
        "id": track.id,
        "track": track.track,
        "period": track.period,
        "start_number": track.start_number,
        "end_number": track.end_number,
        "next_number": track.next_number,
        "total": track.end_number - track.start_number + 1,
        "used": track.next_number - track.start_number,
        "remaining": remaining(track),
        "low": low_threshold.map(|threshold| remaining(track) < threshold),
        "created_at": track.created_at,
    })
}

fn number_view(number: &InvoiceNumber, track: &InvoiceTrack) -> Value {
    json!({
        "id": number.id,
        "track_id": number.track_id,
        "track": track.track,
        "number": number.number,
        "request_key": number.request_key,
        "remaining": remaining(track),
        "created_at": number.created_at,
    })
}
