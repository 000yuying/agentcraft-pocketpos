use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pos_transactions", |table| {
            table.id();
            table.foreign_id("user_id").references("users");
            // 收銀台產生的交易編號；全域唯一，避免不同帳號重複上傳同一筆。
            table.string("receipt_id").unique();
            table.string("payment_method");
            table.big_integer("total");
            table.big_integer("paid");
            table.big_integer("change_amount");
            table.text("lines");
            table.timestamps();
            table.check("pos_transactions_total_nonnegative", col("total").ge(0));
        })
        .await?;

    // 退款另存一筆，不改原交易；主鍵保證每筆交易至多退款一次。
    tx.schema()
        .create("pos_refunds", |table| {
            table
                .foreign_id("transaction_id")
                .primary()
                .references("pos_transactions");
            table.foreign_id("requested_by").references("users");
            table.foreign_id("approved_by").references("users");
            table.big_integer("amount");
            table.timestamp("refunded_at");
        })
        .await
}
