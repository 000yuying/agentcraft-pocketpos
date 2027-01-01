use laravel::db;
use laravel::hash::{self, Password};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;

use crate::actions::shifts;
use crate::models::{PosTransactionRow, User};
use crate::permissions::{Permission, Role, authorize};
use crate::pos_sale::{self, SaleError, SaleLine};

pub const PER_PAGE: i64 = 50;

pub async fn store(
    user: &User,
    receipt_id: &str,
    payment_method: &str,
    paid: i64,
    lines: Vec<SaleLine>,
    sold_at: Option<Timestamp>,
    shift_id: Option<i64>,
) -> laravel::Result<serde_json::Value> {
    authorize(user, Permission::Checkout)?;
    let totals = pos_sale::calculate(payment_method, paid, &lines).map_err(validation_error)?;
    let (total, change) = (totals.total, totals.change);
    let lines = serde_json::to_string(&lines)?;
    let user_id = user.id;
    db::transaction(async |tx| {
        let now = laravel::now();
        // 裝置時鐘可能超前；結帳時間不會晚於收件時間。
        let sold_at = sold_at.map_or(now.timestamp(), |time| time.min(now.timestamp()));
        // 第一個敘述即寫入以取得 SQLite 寫入鎖，避免兩個相同請求都判斷為第一次。
        db::query!(tx, "UPDATE pos_transactions SET id = id WHERE receipt_id = {receipt_id}")
            .update()
            .await?;
        let existing = db::query!(tx, "SELECT id FROM pos_transactions WHERE receipt_id = {receipt_id}")
            .scalar::<i64>()
            .await?;
        // 重送時班次可能已日結，只在第一次寫入時檢查並入帳。
        if let (None, Some(shift_id)) = (existing, shift_id) {
            let cash = if payment_method == "cash" { total } else { 0 };
            shifts::record_cash(user, shift_id, &format!("sale:{receipt_id}"), cash).await?;
        }
        db::query!(
            tx,
            "INSERT INTO pos_transactions
            (user_id, shift_id, receipt_id, payment_method, total, paid, change_amount, lines, sold_at, created_at, updated_at)
            VALUES ({user_id}, {shift_id}, {receipt_id}, {payment_method}, {total}, {paid}, {change}, {lines}, {sold_at}, {now}, {now})
            ON CONFLICT (receipt_id) DO NOTHING"
        )
        .insert()
        .await?;
        let id = db::query!(tx, "SELECT id FROM pos_transactions WHERE receipt_id = {receipt_id}")
            .scalar::<i64>()
            .await?
            .or_abort(404)?;
        let saved = find(id).await?;
        // 相同內容視為重送；同一交易編號但內容或收銀員不同則拒絕，不覆寫原紀錄。
        if saved.user_id != user_id
            || saved.shift_id != shift_id
            || saved.payment_method != payment_method
            || saved.paid != paid
            || saved.lines != lines
        {
            return Err(laravel::abort(409));
        }
        response(saved)
    })
    .await
}

pub async fn index(user: &User, filter: &str, search: &str, page: i64) -> laravel::Result<serde_json::Value> {
    let user_id = user.id;
    let sees_all = i64::from(sees_all(user)?);
    let amount = search.parse::<i64>().ok();
    let offset = (page - 1).saturating_mul(PER_PAGE);
    let limit = PER_PAGE;

    let count = db::query!(
        "SELECT COUNT(*) FROM pos_transactions t
        LEFT JOIN pos_refunds r ON r.transaction_id = t.id
        WHERE ({sees_all} = 1 OR t.user_id = {user_id})
          AND ({filter} = 'all'
            OR ({filter} = 'cash' AND t.payment_method = 'cash')
            OR ({filter} = 'card_or_mobile' AND t.payment_method IN ('card', 'mobile'))
            OR ({filter} = 'refunded' AND r.transaction_id IS NOT NULL))
          AND ({search} = '' OR instr(t.receipt_id, {search}) = 1 OR t.total = {amount})"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    let rows = db::query!(
        "SELECT t.id, t.user_id, t.shift_id, u.name AS cashier_name, t.receipt_id, t.payment_method, t.total, t.paid,
            t.change_amount, t.lines, COALESCE(t.sold_at, t.created_at) AS sold_at, t.created_at, r.amount AS refund_amount, r.shift_id AS refund_shift_id, r.request_key AS refund_request_key, r.refunded_at, r.approved_by,
            a.name AS approver_name
        FROM pos_transactions t
        JOIN users u ON u.id = t.user_id
        LEFT JOIN pos_refunds r ON r.transaction_id = t.id
        LEFT JOIN users a ON a.id = r.approved_by
        WHERE ({sees_all} = 1 OR t.user_id = {user_id})
          AND ({filter} = 'all'
            OR ({filter} = 'cash' AND t.payment_method = 'cash')
            OR ({filter} = 'card_or_mobile' AND t.payment_method IN ('card', 'mobile'))
            OR ({filter} = 'refunded' AND r.transaction_id IS NOT NULL))
          AND ({search} = '' OR instr(t.receipt_id, {search}) = 1 OR t.total = {amount})
        ORDER BY COALESCE(t.sold_at, t.created_at) DESC, t.id DESC
        LIMIT {limit} OFFSET {offset}"
    )
    .select_as::<PosTransactionRow>()
    .await?;

    let data = rows.into_iter().map(response).collect::<laravel::Result<Vec<_>>>()?;
    Ok(serde_json::json!({ "data": data, "page": page, "per_page": PER_PAGE, "total": count }))
}

pub async fn show(user: &User, id: i64) -> laravel::Result<serde_json::Value> {
    response(visible(user, id).await?)
}

/// 全額退款。需另一次驗證店長帳號密碼，不切換目前登入者。
pub async fn refund(
    user: &User,
    id: i64,
    manager_account: &str,
    manager_password: &Password,
    request_key: Option<&str>,
) -> laravel::Result<serde_json::Value> {
    visible(user, id).await?;
    let approver = verify_manager(manager_account, manager_password).await?;
    let requested_by = user.id;
    db::transaction(async |tx| {
        // 第一個敘述即寫入以取得 SQLite 寫入鎖；金額直接取自原交易。
        db::query!(tx, "UPDATE pos_transactions SET id = id WHERE id = {id}")
            .update()
            .await?;
        let sale = find(id).await?;
        if sale.refunded_at.is_none() {
            let shift_id = shifts::open_id(requested_by).await?;
            let (now, amount) = (laravel::now(), sale.total);
            db::query!(
                tx,
                "INSERT INTO pos_refunds (transaction_id, requested_by, approved_by, shift_id, request_key, amount, refunded_at)
                VALUES ({id}, {requested_by}, {approver}, {shift_id}, {request_key}, {amount}, {now})"
            )
            .insert()
            .await?;
            // 現金從目前的錢櫃退還，因此計入退款當下的班次。
            if let (Some(shift_id), "cash") = (shift_id, sale.payment_method.as_str()) {
                shifts::record_cash(user, shift_id, &format!("refund:{}", sale.receipt_id), -amount).await?;
            }
        }
        let saved = find(id).await?;
        // 同一次操作重送回原紀錄；已由其他人或另一次操作退款則回 409，避免重複退現金。
        if saved.approved_by != Some(approver) || saved.refund_request_key.as_deref() != request_key {
            return Err(laravel::abort(409));
        }
        response(saved)
    })
    .await
}

async fn verify_manager(account: &str, password: &Password) -> laravel::Result<u64> {
    let manager = User::query()
        .filter(User::email.eq(account))
        .filter(User::role.eq("manager") & User::deactivated_at.is_null())
        .first()
        .await?;
    let verified = match &manager {
        Some(manager) => hash::check(password, &manager.password).await,
        None => {
            // 帳號不存在時也執行一次雜湊，避免由回應時間分辨帳號。
            hash::make(password).await?;
            false
        }
    };
    match manager {
        Some(manager) if verified => Ok(manager.id),
        _ => {
            let mut errors = InvalidInput::new();
            errors.add("manager_password", "店長帳號或密碼不正確。");
            Err(errors.into())
        }
    }
}

async fn find(id: i64) -> laravel::Result<PosTransactionRow> {
    db::query!(
        "SELECT t.id, t.user_id, t.shift_id, u.name AS cashier_name, t.receipt_id, t.payment_method, t.total, t.paid,
            t.change_amount, t.lines, COALESCE(t.sold_at, t.created_at) AS sold_at, t.created_at, r.amount AS refund_amount, r.shift_id AS refund_shift_id, r.request_key AS refund_request_key, r.refunded_at, r.approved_by,
            a.name AS approver_name
        FROM pos_transactions t
        JOIN users u ON u.id = t.user_id
        LEFT JOIN pos_refunds r ON r.transaction_id = t.id
        LEFT JOIN users a ON a.id = r.approved_by
        WHERE t.id = {id}"
    )
    .select_one_as::<PosTransactionRow>()
    .await?
    .or_abort(404)
}

/// 收銀員只能看到自己的交易，店長與老闆可看全部。
async fn visible(user: &User, id: i64) -> laravel::Result<PosTransactionRow> {
    let sees_all = sees_all(user)?;
    let row = find(id).await?;
    if !sees_all && row.user_id != user.id {
        return Err(laravel::abort(403));
    }
    Ok(row)
}

/// 依權限表（POS-S026），三種角色都能結帳；收銀員以外可看全部交易。
fn sees_all(user: &User) -> laravel::Result<bool> {
    Ok(authorize(user, Permission::Checkout)? != Role::Cashier)
}

fn validation_error(error: SaleError) -> laravel::Error {
    let field = match error {
        SaleError::PaymentMethod => "payment_method",
        SaleError::Lines => "lines",
        SaleError::AmountOverflow => "amount",
        SaleError::Paid => "paid",
    };
    let mut errors = InvalidInput::new();
    errors.add(field, error.to_string());
    errors.into()
}

fn response(row: PosTransactionRow) -> laravel::Result<serde_json::Value> {
    let lines: Vec<SaleLine> = serde_json::from_str(&row.lines)?;
    let refund = row.refunded_at.map(|refunded_at| {
        serde_json::json!({
            "amount": row.refund_amount,
            "approved_by": { "id": row.approved_by, "name": row.approver_name },
            "refunded_at": refunded_at,
            "shift_id": row.refund_shift_id,
        })
    });
    Ok(serde_json::json!({
        "id": row.id,
        "receipt_id": row.receipt_id,
        "shift_id": row.shift_id,
        "payment_method": row.payment_method,
        "total": row.total,
        "paid": row.paid,
        "change": row.change_amount,
        "lines": lines,
        "cashier": { "id": row.user_id, "name": row.cashier_name },
        "sold_at": row.sold_at,
        "created_at": row.created_at,
        "refund": refund,
    }))
}
