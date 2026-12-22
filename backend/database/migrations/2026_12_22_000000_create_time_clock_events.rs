use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("time_clock_events", |table| {
            table.id();
            table.foreign_id("user_id").references("users");
            table.string("request_key");
            table.string("kind");
            table.string("device_code");
            // 收銀機時鐘記錄的打卡時間；created_at 才是伺服器收到的時間。
            table.timestamp("occurred_at");
            table.timestamps();
            table.unique(["user_id", "request_key"]);
            table.index(["user_id", "occurred_at"]);
            table.check(
                "time_clock_events_kind_known",
                col("kind").is_in(["clock_in", "break_start", "break_end", "clock_out"]),
            );
        })
        .await?;
    Ok(())
}
