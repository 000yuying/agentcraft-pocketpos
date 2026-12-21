use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shifts", |table| {
            table.id();
            table.foreign_id("user_id").references("users");
            table.string("request_key");
            table.big_integer("opening_cash");
            table.timestamp("closed_at").nullable();
            table.timestamps();
            table.unique(["user_id", "request_key"]);
            table.check("shifts_opening_cash_nonnegative", col("opening_cash").ge(0));
        })
        .await?;

    tx.schema()
        .create("shift_transactions", |table| {
            table.id();
            table.foreign_id("shift_id").references("shifts");
            table.string("request_key");
            table.big_integer("cash_amount");
            table.timestamps();
            table.unique(["shift_id", "request_key"]);
        })
        .await?;

    tx.schema()
        .create("shift_closes", |table| {
            table.foreign_id("shift_id").primary().references("shifts");
            table.foreign_id("closed_by").references("users");
            table.text("reconciliation");
            table.timestamp("closed_at");
        })
        .await?;

    // SQLite 不支援 SELECT FOR UPDATE；交易內的班次寫入鎖與此處防線共同保護鎖定。
    tx.query(
        "CREATE TRIGGER shift_transactions_locked_insert BEFORE INSERT ON shift_transactions
        WHEN EXISTS (SELECT 1 FROM shifts WHERE id = NEW.shift_id AND closed_at IS NOT NULL)
        BEGIN SELECT RAISE(ABORT, 'shift_closed'); END",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TRIGGER shift_transactions_locked_update BEFORE UPDATE ON shift_transactions
        WHEN EXISTS (SELECT 1 FROM shifts WHERE id IN (OLD.shift_id, NEW.shift_id) AND closed_at IS NOT NULL)
        BEGIN SELECT RAISE(ABORT, 'shift_closed'); END",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TRIGGER shift_transactions_locked_delete BEFORE DELETE ON shift_transactions
        WHEN EXISTS (SELECT 1 FROM shifts WHERE id = OLD.shift_id AND closed_at IS NOT NULL)
        BEGIN SELECT RAISE(ABORT, 'shift_closed'); END",
    )
    .statement()
    .await?;
    Ok(())
}
