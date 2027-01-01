use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // 每次退款操作的識別；用來分辨回應遺失後的重送與另一次退款。既有退款沒有這項資料，保留空值。
    tx.schema()
        .alter("pos_refunds", |table| {
            table.string("request_key").nullable();
        })
        .await
}
