use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shift_ends", |table| {
            table.foreign_id("shift_id").primary().references("shifts");
            table.foreign_id("ended_by").references("users");
            table.timestamp("ended_at");
        })
        .await?;
    // 關班必須建立在日結之後；寫入端檢查之外，再由資料庫擋下繞過 API 的直接寫入。
    tx.query(
        "CREATE TRIGGER shift_ends_require_close BEFORE INSERT ON shift_ends
        WHEN NOT EXISTS (SELECT 1 FROM shift_closes WHERE shift_id = NEW.shift_id)
        BEGIN SELECT RAISE(ABORT, 'shift_not_closed'); END",
    )
    .statement()
    .await?;
    Ok(())
}
