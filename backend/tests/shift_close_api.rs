use app::models::User;
use laravel::testing::prelude::*;
use laravel::{db, model::create};

async fn user(account: &str, role: &str) -> laravel::Result<User> {
    create!(User {
        name: account,
        email: account,
        role: role,
        password: "test-password-only"
    })
    .await
}

async fn open(app: &Application, user: &User, key: &str, opening: i64) -> i64 {
    let response = app
        .post("/pos-shifts")
        .acting_as(user)
        .json(json!({"request_key": key, "opening_cash": opening}))
        .await;
    response.assert_ok();
    response.json()["id"].as_i64().unwrap()
}

async fn cash(app: &Application, user: &User, shift: i64, key: &str, amount: i64) -> i64 {
    let response = app
        .post(format!("/pos-shifts/{shift}/transactions"))
        .acting_as(user)
        .json(json!({"request_key": key, "cash_amount": amount}))
        .await;
    response.assert_ok();
    response.json()["id"].as_i64().unwrap()
}

#[laravel::test]
async fn shift_close_uses_persisted_transactions_and_locks_writes(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let shift = open(&app, &cashier, "shift", 1_000).await;
    let sale = cash(&app, &cashier, shift, "sale", 300).await;
    cash(&app, &cashier, shift, "outflow", -50).await;
    app.put(format!("/pos-shifts/{shift}/transactions/{sale}"))
        .acting_as(&cashier)
        .json(json!({"cash_amount": 400}))
        .await
        .assert_ok();
    let body = json!({"counts": [{"denomination": 50, "quantity": 27}],
        "expected_cash": 999999, "cash_net": 999999});
    let close = app
        .post(format!("/pos-shifts/{shift}/close"))
        .acting_as(&cashier)
        .json(body.clone())
        .await;
    close.assert_ok();
    let result = close.json();
    assert_eq!(result["reconciliation"]["cash_net"], 350);
    assert_eq!(result["reconciliation"]["expected_cash"], 1_350);
    assert_eq!(result["reconciliation"]["counted_cash"], 1_350);
    assert_eq!(result["reconciliation"]["difference"], 0);
    assert_eq!(result["closed_by"], cashier.id);
    let fetched = app.get(format!("/pos-shifts/{shift}/close")).acting_as(&cashier).await;
    fetched.assert_ok();
    assert_eq!(fetched.json(), result);
    let shifted = app.get(format!("/pos-shifts/{shift}")).acting_as(&cashier).await;
    shifted.assert_ok();
    assert!(!shifted.json()["closed_at"].is_null());
    app.post(format!("/pos-shifts/{shift}/transactions"))
        .acting_as(&cashier)
        .json(json!({"request_key":"late", "cash_amount":10}))
        .await
        .assert_status(409);
    app.post(format!("/pos-shifts/{shift}/transactions"))
        .acting_as(&cashier)
        .json(json!({"request_key":"sale", "cash_amount":400}))
        .await
        .assert_status(409);
    app.put(format!("/pos-shifts/{shift}/transactions/{sale}"))
        .acting_as(&cashier)
        .json(json!({"cash_amount": 1}))
        .await
        .assert_status(409);
    app.assert_database_count("shift_transactions", 2).await;
    app.assert_database_count("shift_closes", 1).await;
    assert_eq!(
        db::query!("SELECT cash_amount FROM shift_transactions WHERE id = {sale}")
            .scalar::<i64>()
            .await?,
        Some(400)
    );
    Ok(())
}

#[laravel::test]
async fn repeated_requests_do_not_duplicate_or_overwrite_records(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let shift = open(&app, &cashier, "same", 100).await;
    assert_eq!(open(&app, &cashier, "same", 100).await, shift);
    app.post("/pos-shifts")
        .acting_as(&cashier)
        .json(json!({"request_key":"same", "opening_cash":101}))
        .await
        .assert_status(409);
    let transaction = cash(&app, &cashier, shift, "same", 50).await;
    assert_eq!(cash(&app, &cashier, shift, "same", 50).await, transaction);
    app.post(format!("/pos-shifts/{shift}/transactions"))
        .acting_as(&cashier)
        .json(json!({"request_key":"same", "cash_amount":60}))
        .await
        .assert_status(409);
    let close = app
        .post(format!("/pos-shifts/{shift}/close"))
        .acting_as(&cashier)
        .json(json!({"counts":[{"denomination":100,"quantity":1},{"denomination":50,"quantity":1}]}))
        .await;
    close.assert_ok();
    let replay = app
        .post(format!("/pos-shifts/{shift}/close"))
        .acting_as(&cashier)
        .json(json!({"counts":[{"denomination":50,"quantity":1},{"denomination":100,"quantity":1}]}))
        .await;
    replay.assert_ok();
    assert_eq!(replay.json(), close.json());
    app.post(format!("/pos-shifts/{shift}/close"))
        .acting_as(&cashier)
        .json(json!({"counts":[], "difference_reason":"現金短少"}))
        .await
        .assert_status(409);
    app.assert_database_count("shifts", 1).await;
    app.assert_database_count("shift_transactions", 1).await;
    app.assert_database_count("shift_closes", 1).await;
    Ok(())
}

#[laravel::test]
async fn cashier_cannot_access_other_shifts_manager_can(app: Application) -> laravel::Result<()> {
    let owner = user("owner", "cashier").await?;
    let other = user("other", "cashier").await?;
    let manager = user("manager", "manager").await?;
    let shift = open(&app, &owner, "shift", 0).await;
    let transaction = cash(&app, &owner, shift, "sale", 10).await;
    for path in [format!("/pos-shifts/{shift}"), format!("/pos-shifts/{shift}/close")] {
        app.get(path).acting_as(&other).await.assert_status(403);
    }
    app.post(format!("/pos-shifts/{shift}/transactions"))
        .acting_as(&other)
        .json(json!({"request_key":"forged", "cash_amount":1}))
        .await
        .assert_status(403);
    app.put(format!("/pos-shifts/{shift}/transactions/{transaction}"))
        .acting_as(&other)
        .json(json!({"cash_amount":1}))
        .await
        .assert_status(403);
    app.post(format!("/pos-shifts/{shift}/close"))
        .acting_as(&other)
        .json(json!({"counts":[]}))
        .await
        .assert_status(403);
    app.get(format!("/pos-shifts/{shift}"))
        .acting_as(&manager)
        .await
        .assert_ok();
    app.put(format!("/pos-shifts/{shift}/transactions/{transaction}"))
        .acting_as(&manager)
        .json(json!({"cash_amount":20}))
        .await
        .assert_ok();
    cash(&app, &manager, shift, "manager-sale", 10).await;
    let closed = app
        .post(format!("/pos-shifts/{shift}/close"))
        .acting_as(&manager)
        .json(json!({"counts":[{"denomination":10,"quantity":3}]}))
        .await;
    closed.assert_ok();
    assert_eq!(closed.json()["closed_by"], manager.id);
    app.get(format!("/pos-shifts/{shift}/close"))
        .acting_as(&owner)
        .await
        .assert_ok();
    app.get(format!("/pos-shifts/{shift}/close"))
        .acting_as(&manager)
        .await
        .assert_ok();
    app.get(format!("/pos-shifts/{shift}/close"))
        .acting_as(&other)
        .await
        .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn guest_and_cross_site_writes_are_rejected(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let shift = open(&app, &cashier, "shift", 0).await;
    let transaction = cash(&app, &cashier, shift, "sale", 0).await;
    for path in [format!("/pos-shifts/{shift}"), format!("/pos-shifts/{shift}/close")] {
        app.get(path)
            .header("Accept", "application/json")
            .await
            .assert_status(401);
    }
    for (path, body) in [
        (
            "/pos-shifts".to_owned(),
            json!({"request_key":"guest","opening_cash":0}),
        ),
        (
            format!("/pos-shifts/{shift}/transactions"),
            json!({"request_key":"guest","cash_amount":0}),
        ),
        (format!("/pos-shifts/{shift}/close"), json!({"counts":[]})),
    ] {
        app.post(&path).json(body.clone()).await.assert_status(401);
        app.post(&path)
            .acting_as(&cashier)
            .header("Sec-Fetch-Site", "cross-site")
            .json(body)
            .await
            .assert_status(419);
    }
    let path = format!("/pos-shifts/{shift}/transactions/{transaction}");
    app.put(&path).json(json!({"cash_amount":0})).await.assert_status(401);
    app.put(&path)
        .acting_as(&cashier)
        .header("Sec-Fetch-Site", "cross-site")
        .json(json!({"cash_amount":0}))
        .await
        .assert_status(419);
    Ok(())
}

#[laravel::test]
async fn invalid_money_counts_and_missing_fields_do_not_lock_shift(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    for body in [
        json!({}),
        json!({"request_key":"s","opening_cash":-1}),
        json!({"request_key":"s","opening_cash":1.5}),
        json!({"request_key":"　","opening_cash":0}),
        json!({"request_key":"s","opening_cash":9223372036854775808_u64}),
    ] {
        app.post("/pos-shifts")
            .acting_as(&cashier)
            .json(body)
            .await
            .assert_status(422);
    }
    app.assert_database_count("shifts", 0).await;
    let shift = open(&app, &cashier, "shift", 100).await;
    for body in [
        json!({}),
        json!({"request_key":"t","cash_amount":1.5}),
        json!({"request_key":"t","cash_amount":9223372036854775808_u64}),
    ] {
        app.post(format!("/pos-shifts/{shift}/transactions"))
            .acting_as(&cashier)
            .json(body)
            .await
            .assert_status(422);
    }
    for body in [
        json!({}),
        json!({"counts":null}),
        json!({"counts":[]}),
        json!({"counts":[],"difference_reason":"　 "}),
        json!({"counts":[{"denomination":0,"quantity":1}]}),
        json!({"counts":[{"denomination":1,"quantity":-1}]}),
        json!({"counts":[{"denomination":1.5,"quantity":1}]}),
        json!({"counts":[{"denomination":1,"quantity":0.5}]}),
        json!({"counts":[{"denomination":100,"quantity":1},{"denomination":100,"quantity":0}]}),
        json!({"counts":[{"denomination":i64::MAX,"quantity":2}]}),
    ] {
        app.post(format!("/pos-shifts/{shift}/close"))
            .acting_as(&cashier)
            .json(body)
            .await
            .assert_status(422);
    }
    app.assert_database_count("shift_closes", 0).await;
    let closed = app
        .post(format!("/pos-shifts/{shift}/close"))
        .acting_as(&cashier)
        .json(json!({"counts":[],"difference_reason":" 現金待查 "}))
        .await;
    closed.assert_ok();
    assert_eq!(closed.json()["reconciliation"]["difference"], -100);
    assert_eq!(closed.json()["reconciliation"]["difference_reason"], "現金待查");
    Ok(())
}

#[laravel::test]
async fn amount_overflow_rolls_back_and_can_be_corrected(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let shift = open(&app, &cashier, "shift", 1).await;
    let sale = cash(&app, &cashier, shift, "sale", i64::MAX).await;
    app.post(format!("/pos-shifts/{shift}/close"))
        .acting_as(&cashier)
        .json(json!({"counts":[],"difference_reason":"待查"}))
        .await
        .assert_status(422);
    app.assert_database_count("shift_closes", 0).await;
    app.put(format!("/pos-shifts/{shift}/transactions/{sale}"))
        .acting_as(&cashier)
        .json(json!({"cash_amount":0}))
        .await
        .assert_ok();
    app.post(format!("/pos-shifts/{shift}/close"))
        .acting_as(&cashier)
        .json(json!({"counts":[{"denomination":1,"quantity":1}]}))
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn missing_records_and_cross_shift_transaction_are_not_modified(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let shift = open(&app, &cashier, "shift", 0).await;
    let other = open(&app, &cashier, "other", 0).await;
    let sale = cash(&app, &cashier, shift, "sale", 1).await;
    for path in ["/pos-shifts/999999".to_owned(), format!("/pos-shifts/{shift}/close")] {
        app.get(path).acting_as(&cashier).await.assert_status(404);
    }
    app.post("/pos-shifts/999999/transactions")
        .acting_as(&cashier)
        .json(json!({"request_key":"sale","cash_amount":1}))
        .await
        .assert_status(404);
    app.post("/pos-shifts/999999/close")
        .acting_as(&cashier)
        .json(json!({"counts":[]}))
        .await
        .assert_status(404);
    app.put(format!("/pos-shifts/{other}/transactions/{sale}"))
        .acting_as(&cashier)
        .json(json!({"cash_amount":10}))
        .await
        .assert_status(404);
    app.put(format!("/pos-shifts/{shift}/transactions/999999"))
        .acting_as(&cashier)
        .json(json!({"cash_amount":10}))
        .await
        .assert_status(404);
    assert_eq!(
        db::query!("SELECT cash_amount FROM shift_transactions WHERE id = {sale}")
            .scalar::<i64>()
            .await?,
        Some(1)
    );
    Ok(())
}

#[laravel::test]
async fn database_itself_rejects_locked_transaction_mutations(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let shift = open(&app, &cashier, "shift", 0).await;
    let sale = cash(&app, &cashier, shift, "sale", 0).await;
    let other = open(&app, &cashier, "other", 0).await;
    app.post(format!("/pos-shifts/{shift}/close"))
        .acting_as(&cashier)
        .json(json!({"counts":[]}))
        .await
        .assert_ok();
    let now = laravel::now();
    assert!(
        db::query!(
            "INSERT INTO shift_transactions (shift_id, request_key, cash_amount, created_at, updated_at)
        VALUES ({shift}, 'bypass', 1, {now}, {now})"
        )
        .insert()
        .await
        .is_err()
    );
    assert!(
        db::query!("UPDATE shift_transactions SET cash_amount = 99 WHERE id = {sale}")
            .update()
            .await
            .is_err()
    );
    assert!(
        db::query!("UPDATE shift_transactions SET shift_id = {other} WHERE id = {sale}")
            .update()
            .await
            .is_err()
    );
    assert!(
        db::query!("DELETE FROM shift_transactions WHERE id = {sale}")
            .delete()
            .await
            .is_err()
    );
    app.assert_database_count("shift_transactions", 1).await;
    assert_eq!(
        db::query!("SELECT cash_amount FROM shift_transactions WHERE id = {sale}")
            .scalar::<i64>()
            .await?,
        Some(0)
    );
    Ok(())
}

#[laravel::test]
async fn simultaneous_close_and_transaction_cannot_escape_snapshot(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let shift = open(&app, &cashier, "shift", 0).await;
    let close_path = format!("/pos-shifts/{shift}/close");
    let sale_path = format!("/pos-shifts/{shift}/transactions");
    let (close, sale) = tokio::join!(
        app.post(&close_path)
            .acting_as(&cashier)
            .json(json!({"counts":[], "difference_reason":"並行核對"})),
        app.post(&sale_path)
            .acting_as(&cashier)
            .json(json!({"request_key":"race", "cash_amount":10})),
    );
    close.assert_ok();
    let net = close.json()["reconciliation"]["cash_net"].as_i64().unwrap();
    if net == 0 {
        sale.assert_status(409);
        app.assert_database_count("shift_transactions", 0).await;
    } else {
        assert_eq!(net, 10);
        sale.assert_ok();
        app.assert_database_count("shift_transactions", 1).await;
    }
    app.assert_database_count("shift_closes", 1).await;
    Ok(())
}

#[laravel::test]
async fn concurrent_close_and_update_preserve_one_snapshot(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let shift = open(&app, &cashier, "shift", 0).await;
    let transaction = cash(&app, &cashier, shift, "sale", 0).await;
    let path = format!("/pos-shifts/{shift}/close");
    let (close, update) = tokio::join!(
        app.post(&path)
            .acting_as(&cashier)
            .json(json!({"counts":[], "difference_reason":"並行核對"})),
        app.put(format!("/pos-shifts/{shift}/transactions/{transaction}"))
            .acting_as(&cashier)
            .json(json!({"cash_amount":10})),
    );
    close.assert_ok();
    let net = close.json()["reconciliation"]["cash_net"].as_i64().unwrap();
    if net == 0 {
        update.assert_status(409);
    } else {
        assert_eq!(net, 10);
        update.assert_ok();
    }
    assert_eq!(
        db::query!("SELECT cash_amount FROM shift_transactions WHERE id = {transaction}")
            .scalar::<i64>()
            .await?,
        Some(net)
    );
    app.assert_database_count("shift_closes", 1).await;
    Ok(())
}

#[laravel::test]
async fn concurrent_duplicate_closes_return_the_original_record(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let shift = open(&app, &cashier, "shift", 0).await;
    let path = format!("/pos-shifts/{shift}/close");
    let (first, second) = tokio::join!(
        app.post(&path).acting_as(&cashier).json(json!({"counts":[]})),
        app.post(&path).acting_as(&cashier).json(json!({"counts":[]})),
    );
    first.assert_ok();
    second.assert_ok();
    assert_eq!(first.json(), second.json());
    app.assert_database_count("shift_closes", 1).await;
    Ok(())
}

#[laravel::test]
async fn empty_drawer_and_integer_boundaries_have_no_business_threshold(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let shift = open(&app, &cashier, "empty", 0).await;
    app.post(format!("/pos-shifts/{shift}/close"))
        .acting_as(&cashier)
        .json(json!({}))
        .await
        .assert_status(422);
    let close = app
        .post(format!("/pos-shifts/{shift}/close"))
        .acting_as(&cashier)
        .json(json!({"counts":[]}))
        .await;
    close.assert_ok();
    assert_eq!(close.json()["reconciliation"]["expected_cash"], 0);
    let boundary = open(&app, &cashier, "boundary", 0).await;
    cash(&app, &cashier, boundary, "max", i64::MAX).await;
    let negative = cash(&app, &cashier, boundary, "min", i64::MIN).await;
    app.put(format!("/pos-shifts/{boundary}/transactions/{negative}"))
        .acting_as(&cashier)
        .json(json!({}))
        .await
        .assert_status(422);
    app.put(format!("/pos-shifts/{boundary}/transactions/{negative}"))
        .acting_as(&cashier)
        .json(json!({"cash_amount":1.5}))
        .await
        .assert_status(422);
    let close = app
        .post(format!("/pos-shifts/{boundary}/close"))
        .acting_as(&cashier)
        .json(json!({"counts":[],"difference_reason":"現金淨流出核對"}))
        .await;
    close.assert_ok();
    assert_eq!(close.json()["reconciliation"]["expected_cash"], -1);
    assert_eq!(close.json()["reconciliation"]["difference"], 1);
    Ok(())
}

#[laravel::test]
async fn close_response_matches_stored_time_with_nanosecond_clock(app: Application) -> laravel::Result<()> {
    // Linux 時鐘到奈秒，資料庫只存到微秒；固定時間讓任何平台都能重現。
    app.travel_to(
        "2026-12-20T16:00:30.123456789Z"
            .parse::<laravel::time::Timestamp>()
            .unwrap(),
    );
    let cashier = user("nanos", "cashier").await?;
    let shift = open(&app, &cashier, "shift", 0).await;
    let close = app
        .post(format!("/pos-shifts/{shift}/close"))
        .acting_as(&cashier)
        .json(json!({"counts": []}))
        .await;
    close.assert_ok();
    let fetched = app.get(format!("/pos-shifts/{shift}/close")).acting_as(&cashier).await;
    fetched.assert_ok();
    assert_eq!(fetched.json(), close.json());
    Ok(())
}
