use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::Value;

async fn user(role: &str) -> laravel::Result<User> {
    create!(User {
        name: role,
        email: role,
        role: role,
        password: "test-password-only"
    })
    .await
}

async fn category(app: &Application, user: &User, name: &str) -> i64 {
    let response = app
        .post("/pos-categories")
        .acting_as(user)
        .json(json!({"name": name}))
        .await;
    response.assert_ok();
    response.json()["id"].as_i64().unwrap()
}

async fn product(app: &Application, user: &User, category: i64, key: &str, price: i64) -> i64 {
    let response = app
        .post("/pos-products")
        .acting_as(user)
        .json(json!({"request_key": key, "category_id": category, "name": key, "price": price}))
        .await;
    response.assert_ok();
    response.json()["id"].as_i64().unwrap()
}

async fn fetch(app: &Application, user: &User, path: &str) -> Value {
    let response = app.get(path).acting_as(user).await;
    response.assert_ok();
    response.json()
}

async fn change_price(app: &Application, user: &User, id: i64, price: i64, effective: &str) -> Value {
    let response = app
        .post(format!("/pos-products/{id}/prices"))
        .acting_as(user)
        .json(json!({"price": price, "effective": effective}))
        .await;
    response.assert_ok();
    response.json()
}

fn timestamp(value: &str) -> Timestamp {
    value.parse().unwrap()
}

#[laravel::test]
async fn guests_and_cashiers_cannot_manage_catalog(app: Application) -> laravel::Result<()> {
    app.get("/pos-products")
        .header("accept", "application/json")
        .await
        .assert_status(401);
    let cashier = user("cashier").await?;
    for path in ["/pos-categories", "/pos-products", "/pos-products/1"] {
        app.get(path).acting_as(&cashier).await.assert_status(403);
    }
    app.post("/pos-categories")
        .acting_as(&cashier)
        .json(json!({"name": "咖啡"}))
        .await
        .assert_status(403);
    app.put("/pos-categories/1")
        .acting_as(&cashier)
        .json(json!({"name": "咖啡"}))
        .await
        .assert_status(403);
    app.put("/pos-category-order")
        .acting_as(&cashier)
        .json(json!({"category_ids": [1]}))
        .await
        .assert_status(403);
    app.post("/pos-products")
        .acting_as(&cashier)
        .json(json!({"request_key": "a", "category_id": 1, "name": "a", "price": 1}))
        .await
        .assert_status(403);
    app.put("/pos-products/1")
        .acting_as(&cashier)
        .json(json!({"category_id": 1, "name": "a", "barcode": null, "on_sale": false}))
        .await
        .assert_status(403);
    app.post("/pos-products/1/prices")
        .acting_as(&cashier)
        .json(json!({"price": 1, "effective": "now"}))
        .await
        .assert_status(403);
    app.assert_database_count("pos_categories", 0).await;
    Ok(())
}

#[laravel::test]
async fn categories_can_be_renamed_reordered_and_reject_bad_input(app: Application) -> laravel::Result<()> {
    let manager = user("manager").await?;
    let coffee = category(&app, &manager, "咖啡").await;
    let tea = category(&app, &manager, "茶飲").await;
    for body in [
        json!({"name": "咖啡"}),
        json!({"name": "  "}),
        json!({}),
        json!({"name": "a".repeat(256)}),
    ] {
        app.post("/pos-categories")
            .acting_as(&manager)
            .json(body)
            .await
            .assert_status(422);
    }
    app.put(format!("/pos-categories/{tea}"))
        .acting_as(&manager)
        .json(json!({"name": "咖啡"}))
        .await
        .assert_status(422);
    app.put(format!("/pos-categories/{tea}"))
        .acting_as(&manager)
        .json(json!({"name": "茶"}))
        .await
        .assert_ok();
    app.put("/pos-categories/999")
        .acting_as(&manager)
        .json(json!({"name": "甜點"}))
        .await
        .assert_status(404);
    for ids in [vec![tea], vec![tea, tea], vec![tea, coffee, 999]] {
        app.put("/pos-category-order")
            .acting_as(&manager)
            .json(json!({"category_ids": ids}))
            .await
            .assert_status(409);
    }
    app.put("/pos-category-order")
        .acting_as(&manager)
        .json(json!({"category_ids": [tea, coffee]}))
        .await
        .assert_ok();
    let list = fetch(&app, &manager, "/pos-categories").await;
    assert_eq!(list[0]["id"], tea);
    assert_eq!(list[0]["name"], "茶");
    assert_eq!(list[1]["id"], coffee);
    Ok(())
}

#[laravel::test]
async fn products_can_be_created_updated_and_filtered(app: Application) -> laravel::Result<()> {
    let manager = user("manager").await?;
    let coffee = category(&app, &manager, "咖啡").await;
    let tea = category(&app, &manager, "茶飲").await;
    let body = json!({"request_key": "latte", "category_id": coffee, "name": "拿鐵",
        "barcode": "4710000000017", "price": 75});
    let created = app.post("/pos-products").acting_as(&manager).json(body.clone()).await;
    created.assert_ok();
    let id = created.json()["id"].as_i64().unwrap();
    assert_eq!(created.json()["price"], 75);
    assert_eq!(created.json()["on_sale"], true);
    assert!(created.json()["scheduled_price"].is_null());
    assert!(created.json()["last_price_change"].is_null());

    let replay = app.post("/pos-products").acting_as(&manager).json(body).await;
    replay.assert_ok();
    assert_eq!(replay.json()["id"], id);
    app.post("/pos-products")
        .acting_as(&manager)
        .json(json!({"request_key": "latte", "category_id": coffee, "name": "拿鐵", "price": 80}))
        .await
        .assert_status(409);

    for body in [
        json!({"request_key": "x", "category_id": 999, "name": "x", "price": 1}),
        json!({"request_key": "x", "category_id": coffee, "name": "x", "price": -1}),
        json!({"request_key": "x", "category_id": coffee, "name": "x", "price": 1.5}),
        json!({"request_key": "x", "category_id": coffee, "name": "x"}),
        json!({"request_key": "x", "category_id": coffee, "name": " ", "price": 1}),
        json!({"request_key": "x", "category_id": coffee, "name": "x", "price": 1,
            "barcode": "4710000000017"}),
    ] {
        app.post("/pos-products")
            .acting_as(&manager)
            .json(body)
            .await
            .assert_status(422);
    }
    app.assert_database_count("pos_products", 1).await;

    // 沒有條碼的商品可以有多筆。
    product(&app, &manager, tea, "oolong", 45).await;
    product(&app, &manager, tea, "green", 40).await;

    app.put(format!("/pos-products/{id}"))
        .acting_as(&manager)
        .json(json!({"category_id": coffee, "name": "熱拿鐵", "on_sale": false}))
        .await
        .assert_status(422);
    let updated = app
        .put(format!("/pos-products/{id}"))
        .acting_as(&manager)
        .json(json!({"category_id": tea, "name": "熱拿鐵", "barcode": null, "on_sale": false}))
        .await;
    updated.assert_ok();
    assert_eq!(updated.json()["name"], "熱拿鐵");
    assert_eq!(updated.json()["on_sale"], false);
    assert_eq!(updated.json()["price"], 75);
    assert!(updated.json()["barcode"].is_null());
    app.put("/pos-products/999")
        .acting_as(&manager)
        .json(json!({"category_id": tea, "name": "x", "barcode": null, "on_sale": true}))
        .await
        .assert_status(404);
    app.get("/pos-products/999")
        .acting_as(&manager)
        .await
        .assert_status(404);

    let tea_products = fetch(&app, &manager, &format!("/pos-products?category_id={tea}")).await;
    assert_eq!(tea_products.as_array().unwrap().len(), 3);
    let coffee_products = fetch(&app, &manager, &format!("/pos-products?category_id={coffee}")).await;
    assert_eq!(coffee_products.as_array().unwrap().len(), 0);
    let categories = fetch(&app, &manager, "/pos-categories").await;
    assert_eq!(categories[1]["product_count"], 3);
    Ok(())
}

#[laravel::test]
async fn price_changes_apply_now_or_at_next_taipei_midnight(app: Application) -> laravel::Result<()> {
    let manager = user("manager").await?;
    let coffee = category(&app, &manager, "咖啡").await;
    // 臺北時間 12/21 23:00。
    app.travel_to(timestamp("2026-12-21T15:00:00Z"));
    let id = product(&app, &manager, coffee, "latte", 70).await;

    let changed = change_price(&app, &manager, id, 75, "now").await;
    assert_eq!(changed["price"], 75);
    assert_eq!(changed["last_price_change"]["previous_price"], 70);
    assert_eq!(changed["last_price_change"]["changed_by"], manager.id);
    change_price(&app, &manager, id, 75, "now").await;
    app.assert_database_count("pos_product_prices", 2).await;

    let scheduled = change_price(&app, &manager, id, 80, "tomorrow").await;
    assert_eq!(scheduled["price"], 75);
    assert_eq!(scheduled["scheduled_price"]["price"], 80);
    assert_eq!(
        timestamp(scheduled["scheduled_price"]["effective_at"].as_str().unwrap()),
        timestamp("2026-12-21T16:00:00Z")
    );
    change_price(&app, &manager, id, 80, "tomorrow").await;
    app.assert_database_count("pos_product_prices", 3).await;

    // 新排程取代舊排程；改回目前售價即取消。
    let replaced = change_price(&app, &manager, id, 85, "tomorrow").await;
    assert_eq!(replaced["scheduled_price"]["price"], 85);
    app.assert_database_count("pos_product_prices", 3).await;
    let cancelled = change_price(&app, &manager, id, 75, "now").await;
    assert!(cancelled["scheduled_price"].is_null());
    app.assert_database_count("pos_product_prices", 2).await;

    change_price(&app, &manager, id, 90, "tomorrow").await;
    app.travel_to(timestamp("2026-12-21T15:59:59Z"));
    assert_eq!(fetch(&app, &manager, &format!("/pos-products/{id}")).await["price"], 75);
    app.travel_to(timestamp("2026-12-21T16:00:00Z"));
    let applied = fetch(&app, &manager, &format!("/pos-products/{id}")).await;
    assert_eq!(applied["price"], 90);
    assert!(applied["scheduled_price"].is_null());
    assert_eq!(applied["last_price_change"]["previous_price"], 75);
    assert_eq!(fetch(&app, &manager, "/pos-products").await[0]["price"], 90);

    for body in [
        json!({"price": -1, "effective": "now"}),
        json!({"price": 10, "effective": "next_week"}),
        json!({"price": 10}),
    ] {
        app.post(format!("/pos-products/{id}/prices"))
            .acting_as(&manager)
            .json(body)
            .await
            .assert_status(422);
    }
    app.post("/pos-products/999/prices")
        .acting_as(&manager)
        .json(json!({"price": 10, "effective": "now"}))
        .await
        .assert_status(404);
    Ok(())
}

#[laravel::test]
async fn only_owner_deletes_and_categories_with_products_are_kept(app: Application) -> laravel::Result<()> {
    let manager = user("manager").await?;
    let owner = user("owner").await?;
    let coffee = category(&app, &manager, "咖啡").await;
    let id = product(&app, &manager, coffee, "latte", 75).await;
    for path in [format!("/pos-products/{id}"), format!("/pos-categories/{coffee}")] {
        app.delete(path).acting_as(&manager).await.assert_status(403);
    }
    app.delete(format!("/pos-categories/{coffee}"))
        .acting_as(&owner)
        .await
        .assert_status(409);
    app.delete(format!("/pos-products/{id}"))
        .acting_as(&owner)
        .await
        .assert_ok();
    app.delete(format!("/pos-products/{id}"))
        .acting_as(&owner)
        .await
        .assert_status(404);
    app.assert_database_count("pos_product_prices", 0).await;
    app.delete(format!("/pos-categories/{coffee}"))
        .acting_as(&owner)
        .await
        .assert_ok();
    app.delete(format!("/pos-categories/{coffee}"))
        .acting_as(&owner)
        .await
        .assert_status(404);
    app.assert_database_count("pos_categories", 0).await;
    Ok(())
}
