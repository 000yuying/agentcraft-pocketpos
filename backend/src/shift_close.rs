use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DenominationCount {
    pub denomination: i64,
    pub quantity: i64,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct Reconciliation {
    pub opening_cash: i64,
    pub cash_net: i64,
    pub expected_cash: i64,
    pub counted_cash: i64,
    pub difference: i64,
    pub counts: Vec<DenominationCount>,
    pub difference_reason: Option<String>,
}

#[derive(Debug, Eq, PartialEq, thiserror::Error)]
pub enum ReconciliationError {
    #[error("期初備用金不可為負數。")]
    NegativeOpeningCash,
    #[error("面額必須為正整數。")]
    InvalidDenomination,
    #[error("同一面額不可重複清點。")]
    DuplicateDenomination,
    #[error("清點數量不可為負數。")]
    NegativeQuantity,
    #[error("金額超出有號 64 位元整數範圍。")]
    AmountOverflow,
    #[error("差額非零時必須填寫原因。")]
    MissingDifferenceReason,
}

impl Reconciliation {
    /// cash_amounts 必須來自本班後端交易，不能採用客戶端傳入的應有金額。
    /// 呼叫端須在持有班次寫入鎖的資料庫交易內讀取來源及保存結果。
    pub fn calculate(
        opening_cash: i64,
        cash_amounts: impl IntoIterator<Item = i64>,
        counts: Vec<DenominationCount>,
        difference_reason: Option<String>,
    ) -> Result<Self, ReconciliationError> {
        use ReconciliationError::*;

        if opening_cash < 0 {
            return Err(NegativeOpeningCash);
        }

        // 使用較寬的整數累加，避免同一組正負交易因讀取順序不同而溢位。
        let cash_net = cash_amounts.into_iter().try_fold(0_i128, |net, amount| {
            net.checked_add(i128::from(amount)).ok_or(AmountOverflow)
        })?;
        let cash_net = i64::try_from(cash_net).map_err(|_| AmountOverflow)?;
        let expected_cash = opening_cash.checked_add(cash_net).ok_or(AmountOverflow)?;

        let mut denominations = BTreeSet::new();
        let mut counted_cash = 0_i64;
        for count in &counts {
            if count.denomination <= 0 {
                return Err(InvalidDenomination);
            }
            if count.quantity < 0 {
                return Err(NegativeQuantity);
            }
            if !denominations.insert(count.denomination) {
                return Err(DuplicateDenomination);
            }
            let subtotal = count.denomination.checked_mul(count.quantity).ok_or(AmountOverflow)?;
            counted_cash = counted_cash.checked_add(subtotal).ok_or(AmountOverflow)?;
        }

        let difference = counted_cash.checked_sub(expected_cash).ok_or(AmountOverflow)?;
        let difference_reason = difference_reason
            .map(|reason| reason.trim().to_owned())
            .filter(|reason| !reason.is_empty());
        if difference != 0 && difference_reason.is_none() {
            return Err(MissingDifferenceReason);
        }

        Ok(Self {
            opening_cash,
            cash_net,
            expected_cash,
            counted_cash,
            difference,
            counts,
            difference_reason,
        })
    }
}

pub fn can_access_shift(user_id: u64, role: &str, owner_id: u64) -> bool {
    role == "manager" || (role == "cashier" && user_id == owner_id)
}
