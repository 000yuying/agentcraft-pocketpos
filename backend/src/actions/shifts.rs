use laravel::db;
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::models::{Shift, ShiftClose, ShiftTransaction, User};
use crate::shift_close::{DenominationCount, Reconciliation, ReconciliationError, can_access_shift};

#[derive(db::FromRow)]
struct SalesTotal {
    payment_method: String,
    count: i64,
    total: i64,
}

pub async fn store(user: &User, request_key: &str, opening_cash: i64) -> laravel::Result<Shift> {
    authorize_role(user)?;
    let user_id = user.id;
    let now = laravel::now();
    db::transaction(async |tx| {
        db::query!(
            tx,
            "INSERT INTO shifts (user_id, request_key, opening_cash, created_at, updated_at)
            VALUES ({user_id}, {request_key}, {opening_cash}, {now}, {now})
            ON CONFLICT (user_id, request_key) DO NOTHING"
        )
        .insert()
        .await?;
        let shift = db::query!(
            tx,
            "SELECT * FROM shifts WHERE user_id = {user_id} AND request_key = {request_key}"
        )
        .select_one_as::<Shift>()
        .await?
        .or_abort(404)?;
        if shift.opening_cash != opening_cash {
            return Err(laravel::abort(409));
        }
        Ok(shift)
    })
    .await
}

/// 本人目前未日結的班次與累計；沒有開班時為 `None`。應有現金以後端紀錄計算。
pub async fn current(user: &User) -> laravel::Result<Option<serde_json::Value>> {
    authorize_role(user)?;
    let user_id = user.id;
    let Some(id) = open_id(user_id).await? else {
        return Ok(None);
    };
    let shift = show(user, id).await?;
    let sales = db::query!(
        "SELECT payment_method, COUNT(*) AS count, SUM(total) AS total
        FROM pos_transactions WHERE shift_id = {id} GROUP BY payment_method"
    )
    .select_as::<SalesTotal>()
    .await?;
    let cash_net = db::query!("SELECT COALESCE(SUM(cash_amount), 0) FROM shift_transactions WHERE shift_id = {id}")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    let cash_refunds = db::query!(
        "SELECT COALESCE(SUM(r.amount), 0) FROM pos_refunds r
        JOIN pos_transactions t ON t.id = r.transaction_id
        WHERE r.shift_id = {id} AND t.payment_method = 'cash'"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    let by_method = |method: &str| {
        let row = sales.iter().find(|row| row.payment_method == method);
        serde_json::json!({"count": row.map_or(0, |row| row.count), "total": row.map_or(0, |row| row.total)})
    };
    Ok(Some(serde_json::json!({
        "id": id,
        "opening_cash": shift.opening_cash,
        "opened_at": shift.created_at,
        "sales": {
            "cash": by_method("cash"),
            "card": by_method("card"),
            "mobile": by_method("mobile"),
        },
        "cash_refunds": cash_refunds,
        "cash_net": cash_net,
        "expected_cash": shift.opening_cash.checked_add(cash_net).or_abort(409)?,
    })))
}

/// 指定員工尚未日結的最新班次。
pub async fn open_id(user_id: u64) -> laravel::Result<Option<i64>> {
    db::query!("SELECT id FROM shifts WHERE user_id = {user_id} AND closed_at IS NULL ORDER BY id DESC LIMIT 1")
        .scalar::<i64>()
        .await
}

/// 在交易或退款寫入的同一個資料庫交易內計入班次；班次不是本人的或已日結時整筆不寫入。
pub async fn record_cash(user: &User, id: i64, request_key: &str, cash_amount: i64) -> laravel::Result<()> {
    let shift = lock(user, id).await?;
    if shift.user_id != user.id {
        return Err(laravel::abort(403));
    }
    ensure_open(&shift)?;
    if cash_amount == 0 {
        return Ok(());
    }
    let now = laravel::now();
    db::query!(
        "INSERT INTO shift_transactions (shift_id, request_key, cash_amount, created_at, updated_at)
        VALUES ({id}, {request_key}, {cash_amount}, {now}, {now})"
    )
    .insert()
    .await?;
    Ok(())
}

pub async fn show(user: &User, id: i64) -> laravel::Result<Shift> {
    let shift = db::query!("SELECT * FROM shifts WHERE id = {id}")
        .select_one_as::<Shift>()
        .await?
        .or_abort(404)?;
    authorize(user, &shift)?;
    Ok(shift)
}

/// 由交易與退款自動產生的現金紀錄，不開放手動新增或修改。
fn is_generated(request_key: &str) -> bool {
    request_key.starts_with("sale:") || request_key.starts_with("refund:")
}

pub async fn store_transaction(
    user: &User,
    id: i64,
    request_key: &str,
    cash_amount: i64,
) -> laravel::Result<ShiftTransaction> {
    if is_generated(request_key) {
        let mut errors = InvalidInput::new();
        errors.add("request_key", "這個編號保留給交易與退款使用。");
        return Err(errors.into());
    }
    db::transaction(async |tx| {
        let shift = lock(user, id).await?;
        ensure_open(&shift)?;
        let now = laravel::now();
        db::query!(
            tx,
            "INSERT INTO shift_transactions (shift_id, request_key, cash_amount, created_at, updated_at)
            VALUES ({id}, {request_key}, {cash_amount}, {now}, {now})
            ON CONFLICT (shift_id, request_key) DO NOTHING"
        )
        .insert()
        .await?;
        let transaction = db::query!(
            tx,
            "SELECT * FROM shift_transactions WHERE shift_id = {id} AND request_key = {request_key}"
        )
        .select_one_as::<ShiftTransaction>()
        .await?
        .or_abort(404)?;
        if transaction.cash_amount != cash_amount {
            return Err(laravel::abort(409));
        }
        Ok(transaction)
    })
    .await
}

pub async fn update_transaction(
    user: &User,
    id: i64,
    transaction_id: i64,
    cash_amount: i64,
) -> laravel::Result<ShiftTransaction> {
    db::transaction(async |tx| {
        let shift = lock(user, id).await?;
        ensure_open(&shift)?;
        let request_key = db::query!(
            tx,
            "SELECT request_key FROM shift_transactions WHERE id = {transaction_id} AND shift_id = {id}"
        )
        .scalar::<String>()
        .await?
        .or_abort(404)?;
        if is_generated(&request_key) {
            return Err(laravel::abort(409));
        }
        let now = laravel::now();
        let changed = db::query!(
            tx,
            "UPDATE shift_transactions SET cash_amount = {cash_amount}, updated_at = {now}
            WHERE id = {transaction_id} AND shift_id = {id}"
        )
        .update()
        .await?;
        if changed == 0 {
            return Err(laravel::abort(404));
        }
        db::query!(
            tx,
            "SELECT * FROM shift_transactions WHERE id = {transaction_id} AND shift_id = {id}"
        )
        .select_one_as::<ShiftTransaction>()
        .await?
        .or_abort(404)
    })
    .await
}

pub async fn close(
    user: &User,
    id: i64,
    mut counts: Vec<DenominationCount>,
    reason: Option<String>,
) -> laravel::Result<serde_json::Value> {
    counts.sort_by_key(|count| count.denomination);
    db::transaction(async |tx| {
        let shift = lock(user, id).await?;
        let existing = db::query!(tx, "SELECT * FROM shift_closes WHERE shift_id = {id}")
            .select_one_as::<ShiftClose>()
            .await?;
        let amounts = db::query!(tx, "SELECT cash_amount FROM shift_transactions WHERE shift_id = {id}")
            .select_as::<i64>()
            .await?;
        let reconciliation = Reconciliation::calculate(shift.opening_cash, amounts, counts.clone(), reason.clone())
            .map_err(validation_error)?;
        let reconciliation = serde_json::to_string(&reconciliation)?;
        if let Some(existing) = existing {
            if existing.reconciliation != reconciliation {
                return Err(laravel::abort(409));
            }
            return response(existing);
        }
        ensure_open(&shift)?;
        let now = laravel::now();
        let closed_by = user.id;
        db::query!(
            tx,
            "INSERT INTO shift_closes (shift_id, closed_by, reconciliation, closed_at)
            VALUES ({id}, {closed_by}, {reconciliation}, {now})"
        )
        .insert()
        .await?;
        db::query!(
            tx,
            "UPDATE shifts SET closed_at = {now}, updated_at = {now} WHERE id = {id}"
        )
        .update()
        .await?;
        // 回傳資料庫實際存下的紀錄：時間只到微秒，直接回傳 now 會和重送、查詢的結果不一致。
        let saved = db::query!(tx, "SELECT * FROM shift_closes WHERE shift_id = {id}")
            .select_one_as::<ShiftClose>()
            .await?
            .or_abort(404)?;
        response(saved)
    })
    .await
}

pub async fn show_close(user: &User, id: i64) -> laravel::Result<serde_json::Value> {
    show(user, id).await?;
    let close = db::query!("SELECT * FROM shift_closes WHERE shift_id = {id}")
        .select_one_as::<ShiftClose>()
        .await?
        .or_abort(404)?;
    response(close)
}

async fn lock(user: &User, id: i64) -> laravel::Result<Shift> {
    // 在任何來源讀取前取得 SQLite 寫入鎖，避免 deferred transaction 的讀取快照競態。
    db::query!("UPDATE shifts SET id = id WHERE id = {id}").update().await?;
    show(user, id).await
}

fn authorize_role(user: &User) -> laravel::Result<()> {
    if user.role != "cashier" && user.role != "manager" {
        return Err(laravel::abort(403));
    }
    Ok(())
}

fn authorize(user: &User, shift: &Shift) -> laravel::Result<()> {
    if !can_access_shift(user.id, &user.role, shift.user_id) {
        return Err(laravel::abort(403));
    }
    Ok(())
}

fn ensure_open(shift: &Shift) -> laravel::Result<()> {
    if shift.closed_at.is_some() {
        return Err(laravel::abort(409));
    }
    Ok(())
}

fn validation_error(error: ReconciliationError) -> laravel::Error {
    use ReconciliationError::*;
    let field = match error {
        NegativeOpeningCash => "opening_cash",
        MissingDifferenceReason => "difference_reason",
        InvalidDenomination | DuplicateDenomination | NegativeQuantity => "counts",
        AmountOverflow => "amount",
    };
    let mut errors = InvalidInput::new();
    errors.add(field, error.to_string());
    errors.into()
}

fn response(close: ShiftClose) -> laravel::Result<serde_json::Value> {
    let reconciliation: serde_json::Value = serde_json::from_str(&close.reconciliation)?;
    Ok(serde_json::json!({
        "shift_id": close.shift_id,
        "closed_by": close.closed_by,
        "closed_at": close.closed_at,
        "reconciliation": reconciliation,
    }))
}
