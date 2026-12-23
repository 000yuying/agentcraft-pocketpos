use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pos_categories", |table| {
            table.id();
            table.string("name").unique();
            table.big_integer("position");
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("pos_products", |table| {
            table.id();
            table.foreign_id("category_id").references("pos_categories");
            table.string("request_key").unique();
            table.string("name");
            table.string("barcode").nullable().unique();
            table.boolean("on_sale");
            table.timestamps();
        })
        .await?;

    // 價格只追加不覆寫；目前售價是最後一筆已到生效時間的紀錄。
    tx.schema()
        .create("pos_product_prices", |table| {
            table.id();
            table.foreign_id("product_id").references("pos_products");
            table.big_integer("price");
            table.timestamp("effective_at");
            table.foreign_id("changed_by").references("users");
            table.check("pos_product_prices_nonnegative", col("price").ge(0));
        })
        .await
}
