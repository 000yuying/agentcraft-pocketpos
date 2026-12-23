use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("pin").nullable();
            table.big_integer("pin_version").default(0);
            table.timestamp("deactivated_at").nullable();
        })
        .await?;

    // 以送出的帳號字串為鍵、不設外鍵：不存在的帳號也照樣計數與鎖定，避免由鎖定與否分辨帳號是否存在。
    tx.schema()
        .create("pin_login_attempts", |table| {
            table.string("account").primary();
            table.big_integer("failed_count");
            table.timestamp("locked_until").nullable();
            table.timestamp("updated_at").index();
        })
        .await
}
