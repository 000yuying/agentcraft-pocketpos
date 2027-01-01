use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // 未開班的交易與既有交易沒有班次，保留空值。
    tx.schema()
        .alter("pos_transactions", |table| {
            table.foreign_id("shift_id").nullable().references("shifts");
        })
        .await
}
