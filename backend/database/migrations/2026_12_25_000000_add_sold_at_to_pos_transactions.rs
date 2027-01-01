use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // 收銀台實際結帳的時間；斷線補傳時會早於 created_at（後端收件時間）。既有交易沒有這項資料，保留空值。
    tx.schema()
        .alter("pos_transactions", |table| {
            table.timestamp("sold_at").nullable();
        })
        .await
}
