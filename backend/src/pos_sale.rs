//! 交易金額規則，不依賴 HTTP 與資料庫；與前端 `desktop/src/checkout.ts` 一致。

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// 前端以 JavaScript 整數處理金額，超過此值會失真。
pub const MAX_AMOUNT: i64 = 9_007_199_254_740_991;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SaleLine {
    pub id: String,
    pub name: String,
    pub price: i64,
    pub quantity: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Totals {
    pub total: i64,
    pub change: i64,
}

#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum SaleError {
    #[error("付款方式必須是 cash、card 或 mobile。")]
    PaymentMethod,
    #[error("商品或數量不正確。")]
    Lines,
    #[error("交易金額超出可處理範圍。")]
    AmountOverflow,
    #[error("現金實收不可少於總額；信用卡與行動支付的實收須等於總額。")]
    Paid,
}

/// 總額一律由明細計算，不採用客戶端傳入的總額或找零。
pub fn calculate(payment_method: &str, paid: i64, lines: &[SaleLine]) -> Result<Totals, SaleError> {
    if !matches!(payment_method, "cash" | "card" | "mobile") {
        return Err(SaleError::PaymentMethod);
    }
    if lines.is_empty() {
        return Err(SaleError::Lines);
    }
    let mut ids = BTreeSet::new();
    let mut total = 0_i64;
    for line in lines {
        if line.id.is_empty()
            || line.name.is_empty()
            || line.price < 0
            || !(1..=99).contains(&line.quantity)
            || !ids.insert(line.id.as_str())
        {
            return Err(SaleError::Lines);
        }
        total = line
            .price
            .checked_mul(line.quantity)
            .and_then(|subtotal| total.checked_add(subtotal))
            .filter(|total| *total <= MAX_AMOUNT)
            .ok_or(SaleError::AmountOverflow)?;
    }
    if paid > MAX_AMOUNT {
        return Err(SaleError::AmountOverflow);
    }
    if paid < total || (payment_method != "cash" && paid != total) {
        return Err(SaleError::Paid);
    }
    Ok(Totals {
        total,
        change: paid - total,
    })
}
