use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("invoice_tracks", |table| {
            table.id();
            table.foreign_id("created_by").references("users");
            table.string("request_key").unique();
            table.string("track");
            table.string("period").nullable();
            table.big_integer("start_number");
            table.big_integer("end_number");
            table.big_integer("next_number");
            table.timestamps();
            table.check("invoice_tracks_start_nonnegative", col("start_number").ge(0));
            table.check("invoice_tracks_range_ordered", col("end_number").ge(col("start_number")));
            table.check("invoice_tracks_next_not_before_start", col("next_number").ge(col("start_number")));
            table.check("invoice_tracks_next_within_range", col("next_number").le(col("end_number") + 1));
        })
        .await?;

    tx.schema()
        .create("invoice_numbers", |table| {
            table.id();
            table.foreign_id("track_id").references("invoice_tracks");
            table.foreign_id("user_id").references("users");
            table.string("request_key");
            table.big_integer("number");
            table.timestamps();
            table.unique(["track_id", "request_key"]);
            table.unique(["track_id", "number"]);
        })
        .await?;
    Ok(())
}
