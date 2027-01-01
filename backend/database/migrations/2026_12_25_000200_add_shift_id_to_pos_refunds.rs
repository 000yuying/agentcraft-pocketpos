use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // 退款計入退款當下的班次，不一定是原交易的班次；未開班時退款保留空值。
    tx.schema()
        .alter("pos_refunds", |table| {
            table.foreign_id("shift_id").nullable().references("shifts");
        })
        .await
}
