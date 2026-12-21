//! 後台商品、價格與分類維護（POS-S024）。

use laravel::db;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;

use crate::models::{Category, PriceChange, PriceRow, Product, ProductRow, ScheduledPrice, User};

const TIMEZONE: &str = "Asia/Taipei";

pub struct ProductDetails {
    pub category_id: i64,
    pub name: String,
    pub barcode: Option<String>,
    pub on_sale: bool,
}

#[derive(Clone, Copy)]
pub enum PriceTiming {
    Now,
    Tomorrow,
}

/// 店長與老闆可維護商品、價格與分類。
pub fn authorize_manage(user: &User) -> laravel::Result<()> {
    if user.role != "manager" && user.role != "owner" {
        return Err(laravel::abort(403));
    }
    Ok(())
}

/// 依設計稿，刪除商品與分類限老闆。
fn authorize_delete(user: &User) -> laravel::Result<()> {
    if user.role != "owner" {
        return Err(laravel::abort(403));
    }
    Ok(())
}

pub async fn categories(user: &User) -> laravel::Result<Vec<Category>> {
    authorize_manage(user)?;
    db::query!(
        "SELECT c.id, c.name, c.position, COUNT(p.id) AS product_count
        FROM pos_categories c LEFT JOIN pos_products p ON p.category_id = c.id
        GROUP BY c.id, c.name, c.position
        ORDER BY c.position, c.id"
    )
    .select_as::<Category>()
    .await
}

pub async fn create_category(user: &User, name: &str) -> laravel::Result<Category> {
    authorize_manage(user)?;
    db::transaction(async |tx| {
        lock().await?;
        ensure_unused_category_name(name, None).await?;
        let now = laravel::now();
        db::query!(
            tx,
            "INSERT INTO pos_categories (name, position, created_at, updated_at)
            SELECT {name}, COALESCE(MAX(position), 0) + 1, {now}, {now} FROM pos_categories"
        )
        .insert()
        .await?;
        find_category_by_name(name).await
    })
    .await
}

pub async fn rename_category(user: &User, id: i64, name: &str) -> laravel::Result<Category> {
    authorize_manage(user)?;
    db::transaction(async |tx| {
        lock().await?;
        find_category(user, id).await?;
        ensure_unused_category_name(name, Some(id)).await?;
        let now = laravel::now();
        db::query!(
            tx,
            "UPDATE pos_categories SET name = {name}, updated_at = {now} WHERE id = {id}"
        )
        .update()
        .await?;
        find_category(user, id).await
    })
    .await
}

/// `ids` 必須剛好是現有的全部分類；清單過期（他人新增或刪除）時回 409。
pub async fn reorder_categories(user: &User, ids: &[i64]) -> laravel::Result<Vec<Category>> {
    authorize_manage(user)?;
    db::transaction(async |tx| {
        lock().await?;
        let mut existing: Vec<i64> = categories(user).await?.iter().map(|category| category.id).collect();
        let mut requested = ids.to_vec();
        existing.sort_unstable();
        requested.sort_unstable();
        if existing != requested {
            return Err(laravel::abort(409));
        }
        let now = laravel::now();
        for (position, id) in (1_i64..).zip(ids) {
            db::query!(
                tx,
                "UPDATE pos_categories SET position = {position}, updated_at = {now} WHERE id = {id}"
            )
            .update()
            .await?;
        }
        categories(user).await
    })
    .await
}

pub async fn delete_category(user: &User, id: i64) -> laravel::Result<()> {
    authorize_delete(user)?;
    db::transaction(async |tx| {
        lock().await?;
        if find_category(user, id).await?.product_count > 0 {
            return Err(laravel::abort(409));
        }
        db::query!(tx, "DELETE FROM pos_categories WHERE id = {id}")
            .delete()
            .await?;
        Ok(())
    })
    .await
}

pub async fn products(user: &User, category_id: Option<i64>) -> laravel::Result<Vec<Product>> {
    authorize_manage(user)?;
    let rows = db::query!(
        "SELECT p.* FROM pos_products p JOIN pos_categories c ON c.id = p.category_id
        ORDER BY c.position, c.id, p.id"
    )
    .select_as::<ProductRow>()
    .await?;
    let prices = db::query!("SELECT * FROM pos_product_prices ORDER BY id")
        .select_as::<PriceRow>()
        .await?;
    let now = laravel::now().timestamp();
    rows.into_iter()
        .filter(|row| category_id.is_none_or(|id| row.category_id == id))
        .map(|row| {
            let history: Vec<_> = prices
                .iter()
                .filter(|price| price.product_id == row.id)
                .cloned()
                .collect();
            present(row, history, now)
        })
        .collect()
}

pub async fn product(user: &User, id: i64) -> laravel::Result<Product> {
    authorize_manage(user)?;
    let row = find_product(id).await?;
    present(row, price_history(id).await?, laravel::now().timestamp())
}

/// 同一 `request_key` 重送相同內容回傳原商品，避免重複按下造成兩筆商品。
pub async fn create_product(
    user: &User,
    request_key: &str,
    details: ProductDetails,
    price: i64,
) -> laravel::Result<Product> {
    authorize_manage(user)?;
    let user_id = user.id;
    let ProductDetails {
        category_id,
        ref name,
        ref barcode,
        on_sale,
    } = details;
    db::transaction(async |tx| {
        lock().await?;
        let existing = db::query!(tx, "SELECT * FROM pos_products WHERE request_key = {request_key}")
            .select_one_as::<ProductRow>()
            .await?;
        if let Some(row) = existing {
            let initial_price = price_history(row.id).await?.first().map(|first| first.price);
            if row.category_id != category_id
                || row.name != *name
                || row.barcode != *barcode
                || row.on_sale != on_sale
                || initial_price != Some(price)
            {
                return Err(laravel::abort(409));
            }
            return product(user, row.id).await;
        }
        ensure_category_exists(category_id).await?;
        ensure_unused_barcode(barcode.as_deref(), None).await?;
        let now = laravel::now();
        db::query!(
            tx,
            "INSERT INTO pos_products (category_id, request_key, name, barcode, on_sale, created_at, updated_at)
            VALUES ({category_id}, {request_key}, {name}, {barcode}, {on_sale}, {now}, {now})"
        )
        .insert()
        .await?;
        let id = db::query!(tx, "SELECT id FROM pos_products WHERE request_key = {request_key}")
            .scalar::<i64>()
            .await?
            .or_abort(404)?;
        insert_price(id, price, now.timestamp(), user_id).await?;
        product(user, id).await
    })
    .await
}

pub async fn update_product(user: &User, id: i64, details: ProductDetails) -> laravel::Result<Product> {
    authorize_manage(user)?;
    let ProductDetails {
        category_id,
        ref name,
        ref barcode,
        on_sale,
    } = details;
    db::transaction(async |tx| {
        lock().await?;
        find_product(id).await?;
        ensure_category_exists(category_id).await?;
        ensure_unused_barcode(barcode.as_deref(), Some(id)).await?;
        let now = laravel::now();
        db::query!(
            tx,
            "UPDATE pos_products SET category_id = {category_id}, name = {name}, barcode = {barcode},
            on_sale = {on_sale}, updated_at = {now} WHERE id = {id}"
        )
        .update()
        .await?;
        product(user, id).await
    })
    .await
}

/// 每個商品最多一筆未生效的排程價；最後一次儲存決定結果。
/// 改價為目前售價即取消排程，重送相同請求不會多寫紀錄。
pub async fn change_price(user: &User, id: i64, price: i64, timing: PriceTiming) -> laravel::Result<Product> {
    authorize_manage(user)?;
    let user_id = user.id;
    db::transaction(async |tx| {
        lock().await?;
        find_product(id).await?;
        let now = laravel::now();
        let effective_at = match timing {
            PriceTiming::Now => now.timestamp(),
            PriceTiming::Tomorrow => now.in_tz(TIMEZONE)?.tomorrow()?.start_of_day()?.timestamp(),
        };
        let history = price_history(id).await?;
        let (effective, pending): (Vec<_>, Vec<_>) =
            history.into_iter().partition(|row| row.effective_at <= now.timestamp());
        let current = effective.last().map(|row| row.price);
        let already_scheduled = matches!(timing, PriceTiming::Tomorrow)
            && pending
                .iter()
                .any(|row| row.price == price && row.effective_at == effective_at);
        if !already_scheduled {
            for row in pending {
                let price_id = row.id;
                db::query!(tx, "DELETE FROM pos_product_prices WHERE id = {price_id}")
                    .delete()
                    .await?;
            }
            if current != Some(price) {
                insert_price(id, price, effective_at, user_id).await?;
                db::query!(tx, "UPDATE pos_products SET updated_at = {now} WHERE id = {id}")
                    .update()
                    .await?;
            }
        }
        product(user, id).await
    })
    .await
}

pub async fn delete_product(user: &User, id: i64) -> laravel::Result<()> {
    authorize_delete(user)?;
    db::transaction(async |tx| {
        lock().await?;
        find_product(id).await?;
        db::query!(tx, "DELETE FROM pos_product_prices WHERE product_id = {id}")
            .delete()
            .await?;
        db::query!(tx, "DELETE FROM pos_products WHERE id = {id}")
            .delete()
            .await?;
        Ok(())
    })
    .await
}

fn present(row: ProductRow, history: Vec<PriceRow>, now: Timestamp) -> laravel::Result<Product> {
    let (effective, pending): (Vec<_>, Vec<_>) = history.into_iter().partition(|price| price.effective_at <= now);
    let current = effective.last().or_abort(500)?;
    let last_price_change = effective.windows(2).last().map(|pair| PriceChange {
        price: pair[1].price,
        previous_price: pair[0].price,
        effective_at: pair[1].effective_at,
        changed_by: pair[1].changed_by,
    });
    let scheduled_price = pending.last().map(|price| ScheduledPrice {
        price: price.price,
        effective_at: price.effective_at,
        changed_by: price.changed_by,
    });
    Ok(Product {
        id: row.id,
        category_id: row.category_id,
        name: row.name,
        barcode: row.barcode,
        on_sale: row.on_sale,
        price: current.price,
        scheduled_price,
        last_price_change,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

/// 必須是交易內第一個敘述：先取得 SQLite 寫入鎖，避免先讀後寫的競態。
async fn lock() -> laravel::Result<()> {
    db::query!("UPDATE pos_categories SET id = id WHERE id = 0")
        .update()
        .await?;
    Ok(())
}

async fn find_category(user: &User, id: i64) -> laravel::Result<Category> {
    categories(user)
        .await?
        .into_iter()
        .find(|category| category.id == id)
        .or_abort(404)
}

async fn find_category_by_name(name: &str) -> laravel::Result<Category> {
    db::query!("SELECT id, name, position, 0 AS product_count FROM pos_categories WHERE name = {name}")
        .select_one_as::<Category>()
        .await?
        .or_abort(404)
}

async fn find_product(id: i64) -> laravel::Result<ProductRow> {
    db::query!("SELECT * FROM pos_products WHERE id = {id}")
        .select_one_as::<ProductRow>()
        .await?
        .or_abort(404)
}

async fn price_history(product_id: i64) -> laravel::Result<Vec<PriceRow>> {
    db::query!("SELECT * FROM pos_product_prices WHERE product_id = {product_id} ORDER BY id")
        .select_as::<PriceRow>()
        .await
}

async fn insert_price(product_id: i64, price: i64, effective_at: Timestamp, user_id: u64) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO pos_product_prices (product_id, price, effective_at, changed_by)
        VALUES ({product_id}, {price}, {effective_at}, {user_id})"
    )
    .insert()
    .await?;
    Ok(())
}

async fn ensure_unused_category_name(name: &str, except: Option<i64>) -> laravel::Result<()> {
    let owner = db::query!("SELECT id FROM pos_categories WHERE name = {name}")
        .scalar::<i64>()
        .await?;
    if owner.is_some() && owner != except {
        return Err(invalid("name", "分類名稱已存在。"));
    }
    Ok(())
}

async fn ensure_unused_barcode(barcode: Option<&str>, except: Option<i64>) -> laravel::Result<()> {
    let Some(barcode) = barcode else {
        return Ok(());
    };
    let owner = db::query!("SELECT id FROM pos_products WHERE barcode = {barcode}")
        .scalar::<i64>()
        .await?;
    if owner.is_some() && owner != except {
        return Err(invalid("barcode", "條碼已被其他商品使用。"));
    }
    Ok(())
}

async fn ensure_category_exists(id: i64) -> laravel::Result<()> {
    let found = db::query!("SELECT id FROM pos_categories WHERE id = {id}")
        .scalar::<i64>()
        .await?;
    if found.is_none() {
        return Err(invalid("category_id", "分類不存在。"));
    }
    Ok(())
}

fn invalid(field: &str, message: &str) -> laravel::Error {
    let mut errors = InvalidInput::new();
    errors.add(field, message.to_string());
    errors.into()
}
