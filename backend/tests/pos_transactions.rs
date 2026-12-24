use app::models::User;
use app::pos_sale::{MAX_AMOUNT, SaleError, SaleLine, calculate};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

const PASSWORD: &str = "test-password-only";

async fn user(account: &str, role: &str) -> laravel::Result<User> {
    create!(User {
        name: account,
        email: account,
        role: role,
        password: PASSWORD
    })
    .await
}

fn line(id: &str, price: i64, quantity: i64) -> SaleLine {
    SaleLine {
        id: id.into(),
        name: id.into(),
        price,
        quantity,
    }
}

fn sale(receipt_id: &str, method: &str, paid: i64) -> Value {
    json!({"receipt_id": receipt_id, "payment_method": method, "paid": paid,
        "lines": [{"id":"latte", "name":"拿鐵", "price":75, "quantity":2}]})
}

fn approval(account: &str, password: &str) -> Value {
    json!({"manager_account": account, "manager_password": password})
}

async fn record(app: &Application, user: &User, body: Value) -> i64 {
    let response = app.post("/pos-transactions").acting_as(user).json(body).await;
    response.assert_ok();
    response.json()["id"].as_i64().unwrap()
}

// 僅核對回應欄位與 OpenAPI 的 required 一致，不是完整的 schema 驗證。
fn assert_required(name: &str, value: &Value) {
    let spec: Value = serde_json::from_str(include_str!("../../docs/api/openapi.json")).unwrap();
    let schema = &spec["components"]["schemas"][name];
    let required: Vec<_> = schema["required"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    let mut actual: Vec<_> = value.as_object().unwrap().keys().map(String::as_str).collect();
    let mut expected = required.clone();
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected, "{name} 欄位與契約不一致");
}

#[test]
fn totals_are_calculated_from_lines() {
    let totals = calculate("cash", 200, &[line("a", 75, 2), line("b", 0, 1)]).unwrap();
    assert_eq!((totals.total, totals.change), (150, 50));
    assert_eq!(calculate("card", 75, &[line("a", 75, 1)]).unwrap().change, 0);
}

#[test]
fn invalid_sales_are_rejected() {
    use SaleError::*;
    let one = [line("a", 75, 1)];
    assert_eq!(calculate("point", 75, &one), Err(PaymentMethod));
    assert_eq!(calculate("cash", 74, &one), Err(Paid));
    assert_eq!(calculate("mobile", 100, &one), Err(Paid));
    assert_eq!(calculate("cash", MAX_AMOUNT + 1, &one), Err(AmountOverflow));
    assert_eq!(calculate("cash", 0, &[]), Err(Lines));
    for lines in [
        vec![line("a", -1, 1)],
        vec![line("a", 1, 0)],
        vec![line("a", 1, 100)],
        vec![line("", 1, 1)],
        vec![line("a", 1, 1), line("a", 1, 1)],
    ] {
        assert_eq!(calculate("cash", 1_000, &lines), Err(Lines));
    }
    assert_eq!(calculate("cash", 0, &[line("a", i64::MAX, 2)]), Err(AmountOverflow));
    assert_eq!(calculate("cash", 0, &[line("a", MAX_AMOUNT, 2)]), Err(AmountOverflow));
}

#[laravel::test]
async fn transactions_are_recorded_once(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let other = user("other", "cashier").await?;
    let mut body = sale("r-1", "cash", 200);
    body["total"] = json!(1);
    let first = app.post("/pos-transactions").acting_as(&cashier).json(body).await;
    first.assert_ok();
    let saved = first.json();
    assert_eq!(saved["total"], 150);
    assert_eq!(saved["change"], 50);
    assert_eq!(saved["refund"], Value::Null);
    assert_eq!(saved["cashier"]["id"], cashier.id);
    assert_required("PosTransaction", &saved);
    let replay = app
        .post("/pos-transactions")
        .acting_as(&cashier)
        .json(sale("r-1", "cash", 200))
        .await;
    replay.assert_ok();
    assert_eq!(replay.json(), saved);
    app.post("/pos-transactions")
        .acting_as(&cashier)
        .json(sale("r-1", "cash", 500))
        .await
        .assert_status(409);
    app.post("/pos-transactions")
        .acting_as(&other)
        .json(sale("r-1", "cash", 200))
        .await
        .assert_status(409);
    app.assert_database_count("pos_transactions", 1).await;
    Ok(())
}

#[laravel::test]
async fn invalid_input_and_access_are_rejected(app: Application) -> laravel::Result<()> {
    app.get("/pos-transactions")
        .header("accept", "application/json")
        .await
        .assert_status(401);
    let cashier = user("cashier", "cashier").await?;
    let guest_role = user("viewer", "viewer").await?;
    app.get("/pos-transactions")
        .acting_as(&guest_role)
        .await
        .assert_status(403);
    app.post("/pos-transactions")
        .acting_as(&guest_role)
        .json(sale("r", "cash", 200))
        .await
        .assert_status(403);
    for body in [
        json!({}),
        sale("r", "point", 200),
        sale("r", "cash", 149),
        sale("r", "card", 200),
        json!({"receipt_id":"r", "payment_method":"cash", "paid":10, "lines":[]}),
    ] {
        app.post("/pos-transactions")
            .acting_as(&cashier)
            .json(body)
            .await
            .assert_status(422);
    }
    app.get("/pos-transactions/999")
        .acting_as(&cashier)
        .await
        .assert_status(404);
    app.assert_database_count("pos_transactions", 0).await;
    Ok(())
}

#[laravel::test]
async fn queries_filter_and_respect_ownership(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let other = user("other", "cashier").await?;
    let manager = user("manager", "manager").await?;
    let cash = record(&app, &cashier, sale("aaa-1", "cash", 200)).await;
    record(&app, &cashier, sale("bbb-2", "card", 150)).await;
    let theirs = record(&app, &other, sale("ccc-3", "mobile", 150)).await;

    let count = async |user: &User, query: &str| {
        let response = app.get(format!("/pos-transactions{query}")).acting_as(user).await;
        response.assert_ok();
        response.json()["total"].as_i64().unwrap()
    };
    assert_eq!(count(&cashier, "").await, 2);
    assert_eq!(count(&manager, "").await, 3);
    assert_eq!(count(&manager, "?filter=cash").await, 1);
    assert_eq!(count(&manager, "?filter=card_or_mobile").await, 2);
    assert_eq!(count(&manager, "?filter=refunded").await, 0);
    assert_eq!(count(&manager, "?filter=unknown").await, 3);
    assert_eq!(count(&manager, "?q=ccc").await, 1);
    assert_eq!(count(&manager, "?q=150").await, 3);
    assert_eq!(count(&manager, "?q=nothing").await, 0);
    assert_eq!(count(&cashier, "?q=ccc").await, 0);
    assert_eq!(count(&manager, "?q=%27%20OR%201%3D1--").await, 0);

    let list = app.get("/pos-transactions").acting_as(&manager).await;
    assert_required("PosTransactionPage", &list.json());
    assert_eq!(list.json()["data"][0]["id"], theirs);
    let next = app.get("/pos-transactions?page=2").acting_as(&manager).await;
    assert_eq!(next.json()["data"], json!([]));

    app.get(format!("/pos-transactions/{cash}"))
        .acting_as(&cashier)
        .await
        .assert_ok();
    app.get(format!("/pos-transactions/{theirs}"))
        .acting_as(&cashier)
        .await
        .assert_status(403);
    app.post(format!("/pos-transactions/{theirs}/refund"))
        .acting_as(&cashier)
        .json(approval("manager", PASSWORD))
        .await
        .assert_status(403);
    app.assert_database_count("pos_refunds", 0).await;
    Ok(())
}

#[laravel::test]
async fn refund_requires_manager_password_and_happens_once(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let manager = user("manager", "manager").await?;
    user("second", "manager").await?;
    let id = record(&app, &cashier, sale("r-1", "cash", 200)).await;
    let path = format!("/pos-transactions/{id}/refund");

    for body in [
        json!({}),
        approval("manager", "wrong-password"),
        approval("cashier", PASSWORD),
        approval("missing", PASSWORD),
    ] {
        app.post(&path).acting_as(&cashier).json(body).await.assert_status(422);
    }
    app.assert_database_count("pos_refunds", 0).await;

    let refunded = app
        .post(&path)
        .acting_as(&cashier)
        .json(approval("MANAGER", PASSWORD))
        .await;
    refunded.assert_ok();
    let result = refunded.json();
    assert_eq!(result["refund"]["amount"], 150);
    assert_eq!(result["refund"]["approved_by"]["id"], manager.id);
    assert_eq!(result["total"], 150);
    assert_required("PosRefund", &result["refund"]);
    let list = app.get("/pos-transactions?filter=refunded").acting_as(&cashier).await;
    assert_eq!(list.json()["data"][0], result);
    app.assert_database_count("pos_refunds", 1).await;
    Ok(())
}

#[laravel::test]
async fn repeated_refunds_do_not_overwrite(app: Application) -> laravel::Result<()> {
    let manager = user("manager", "manager").await?;
    user("second", "manager").await?;
    let id = record(&app, &manager, sale("r-1", "card", 150)).await;
    let path = format!("/pos-transactions/{id}/refund");
    let send = async |account: &str| {
        app.post(&path)
            .acting_as(&manager)
            .json(approval(account, PASSWORD))
            .await
    };
    let first = send("manager").await;
    first.assert_ok();
    let replay = send("manager").await;
    replay.assert_ok();
    assert_eq!(replay.json(), first.json());
    send("second").await.assert_status(409);
    app.assert_database_count("pos_refunds", 1).await;
    Ok(())
}

#[laravel::test]
async fn a_second_refund_attempt_is_not_reported_as_success(app: Application) -> laravel::Result<()> {
    let manager = user("manager", "manager").await?;
    let id = record(&app, &manager, sale("r-1", "cash", 200)).await;
    let send = async |key: Value| {
        let mut body = approval("manager", PASSWORD);
        body["request_key"] = key;
        app.post(format!("/pos-transactions/{id}/refund"))
            .acting_as(&manager)
            .json(body)
            .await
    };
    let first = send(json!("device-1")).await;
    first.assert_ok();
    // 同一次操作的重送回原紀錄；另一台裝置再退一次則明確拒絕，避免重複退現金。
    let replay = send(json!("device-1")).await;
    replay.assert_ok();
    assert_eq!(replay.json(), first.json());
    send(json!("device-2")).await.assert_status(409);
    send(Value::Null).await.assert_status(409);
    app.assert_database_count("pos_refunds", 1).await;
    Ok(())
}

#[laravel::test]
async fn refund_attempts_are_rate_limited(app: Application) -> laravel::Result<()> {
    let manager = user("manager", "manager").await?;
    let id = record(&app, &manager, sale("r-1", "cash", 200)).await;
    let path = format!("/pos-transactions/{id}/refund");
    for _ in 0..5 {
        app.post(&path)
            .acting_as(&manager)
            .json(approval("manager", "wrong-password"))
            .await
            .assert_status(422);
    }
    app.post(&path)
        .acting_as(&manager)
        .json(approval("manager", PASSWORD))
        .await
        .assert_status(429);
    app.assert_database_count("pos_refunds", 0).await;
    Ok(())
}

#[laravel::test]
async fn offline_sales_keep_the_register_time(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let send = async |receipt: &str, sold_at: Value| {
        let mut body = sale(receipt, "cash", 200);
        body["sold_at"] = sold_at;
        app.post("/pos-transactions").acting_as(&cashier).json(body).await
    };
    let live = send("live", Value::Null).await;
    live.assert_ok();
    assert_eq!(live.json()["sold_at"], live.json()["created_at"]);
    let late = send("late", json!("2026-12-20T03:04:05.678Z")).await;
    late.assert_ok();
    let sold_at = late.json()["sold_at"].as_str().unwrap().to_owned();
    assert!(sold_at.starts_with("2026-12-20T03:04:05"), "{sold_at}");
    // 補傳重送只看內容，不因時間不同而衝突或改寫。
    let replay = send("late", json!("2026-12-21T00:00:00Z")).await;
    replay.assert_ok();
    assert_eq!(replay.json(), late.json());
    // 裝置時鐘超前時，以收件時間為準。
    let future = send("future", json!("2999-01-01T00:00:00Z")).await;
    future.assert_ok();
    assert_eq!(future.json()["sold_at"], future.json()["created_at"]);
    send("bad", json!("昨天")).await.assert_status(422);
    let list = app.get("/pos-transactions").acting_as(&cashier).await.json();
    let order: Vec<_> = list["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["receipt_id"].as_str().unwrap())
        .collect();
    assert_eq!(order, ["future", "live", "late"]);
    Ok(())
}

#[laravel::test]
async fn owner_can_sell_and_see_every_sale(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let owner = user("owner", "owner").await?;
    let theirs = record(&app, &cashier, sale("a", "cash", 200)).await;
    record(&app, &owner, sale("b", "cash", 200)).await;
    let list = app.get("/pos-transactions").acting_as(&owner).await;
    assert_eq!(list.json()["total"], 2);
    app.get(format!("/pos-transactions/{theirs}"))
        .acting_as(&owner)
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn sales_are_counted_in_the_open_shift_once(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let other = user("other", "cashier").await?;
    let manager = user("manager", "manager").await?;
    let current = async |user: &User| {
        let response = app.get("/pos-shifts/current").acting_as(user).await;
        response.assert_ok();
        response.json()["shift"].clone()
    };
    assert_eq!(current(&cashier).await, Value::Null);
    let opened = app
        .post("/pos-shifts")
        .acting_as(&cashier)
        .json(json!({"request_key": "s-1", "opening_cash": 1000}))
        .await;
    let shift = opened.json()["id"].as_i64().unwrap();
    let send = async |user: &User, receipt: &str, method: &str, paid: i64, shift: Value| {
        let mut body = sale(receipt, method, paid);
        body["shift_id"] = shift;
        app.post("/pos-transactions").acting_as(user).json(body).await
    };
    let first = send(&cashier, "a", "cash", 200, json!(shift)).await;
    first.assert_ok();
    assert_eq!(first.json()["shift_id"], shift);
    send(&cashier, "a", "cash", 200, json!(shift)).await.assert_ok();
    send(&cashier, "b", "card", 150, json!(shift)).await.assert_ok();
    send(&cashier, "no-shift", "cash", 200, Value::Null).await.assert_ok();
    // 內容相同但班次不同，視為衝突。
    send(&cashier, "a", "cash", 200, Value::Null).await.assert_status(409);
    // 不可記到別人的班次，店長也不行；整筆都不寫入。
    send(&other, "c", "cash", 200, json!(shift)).await.assert_status(403);
    send(&manager, "c", "cash", 200, json!(shift)).await.assert_status(403);
    send(&cashier, "c", "cash", 200, json!(9999)).await.assert_status(404);
    app.assert_database_count("pos_transactions", 3).await;

    let summary = current(&cashier).await;
    assert_required("CurrentShift", &summary);
    assert_eq!(summary["sales"]["cash"], json!({"count": 1, "total": 150}));
    assert_eq!(summary["sales"]["card"], json!({"count": 1, "total": 150}));
    assert_eq!(summary["cash_net"], 150);
    assert_eq!(summary["expected_cash"], 1150);
    assert_eq!(current(&manager).await, Value::Null);

    let close = app
        .post(format!("/pos-shifts/{shift}/close"))
        .acting_as(&cashier)
        .json(json!({"counts": [{"denomination": 50, "quantity": 23}]}))
        .await;
    close.assert_ok();
    assert_eq!(close.json()["reconciliation"]["difference"], 0);
    assert_eq!(current(&cashier).await, Value::Null);
    // 日結後不收新交易，但已入帳的重送仍成功。
    send(&cashier, "late", "cash", 200, json!(shift))
        .await
        .assert_status(409);
    send(&cashier, "late-card", "card", 150, json!(shift))
        .await
        .assert_status(409);
    send(&cashier, "a", "cash", 200, json!(shift)).await.assert_ok();
    app.assert_database_count("pos_transactions", 3).await;
    app.assert_database_count("shift_transactions", 1).await;
    Ok(())
}

#[laravel::test]
async fn cash_refunds_reduce_the_requesters_open_shift(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let manager = user("manager", "manager").await?;
    let current = async |user: &User| app.get("/pos-shifts/current").acting_as(user).await.json()["shift"].clone();
    let refund = async |user: &User, id: i64| {
        let response = app
            .post(format!("/pos-transactions/{id}/refund"))
            .acting_as(user)
            .json(approval("manager", PASSWORD))
            .await;
        response.assert_ok();
        response.json()["refund"].clone()
    };
    let before = record(&app, &cashier, sale("before", "cash", 200)).await;
    let opened = app
        .post("/pos-shifts")
        .acting_as(&cashier)
        .json(json!({"request_key": "s-1", "opening_cash": 1000}))
        .await;
    let shift = opened.json()["id"].as_i64().unwrap();
    let mut body = sale("cash", "cash", 200);
    body["shift_id"] = json!(shift);
    let cash = record(&app, &cashier, body).await;
    let card = record(&app, &cashier, sale("card", "card", 150)).await;

    // 開班前賣出的交易，現金一樣從目前的錢櫃退還。
    assert_eq!(refund(&cashier, before).await["shift_id"], shift);
    assert_eq!(refund(&cashier, before).await["shift_id"], shift);
    refund(&cashier, card).await;
    let summary = current(&cashier).await;
    assert_eq!(summary["cash_refunds"], 150);
    assert_eq!(summary["cash_net"], 0);
    assert_eq!(summary["expected_cash"], 1000);
    assert_eq!(summary["sales"]["cash"]["total"], 150);

    // 店長沒有開班時代為退款，不動用收銀員的班次。
    assert_eq!(refund(&manager, cash).await["shift_id"], Value::Null);
    assert_eq!(current(&cashier).await, summary);
    app.assert_database_count("shift_transactions", 2).await;
    Ok(())
}

#[laravel::test]
async fn deactivated_managers_cannot_approve_refunds(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let manager = user("manager", "manager").await?;
    let id = record(&app, &cashier, sale("r-1", "cash", 200)).await;
    let (now, manager_id) = (laravel::now(), manager.id);
    laravel::db::query!("UPDATE users SET deactivated_at = {now} WHERE id = {manager_id}")
        .update()
        .await?;
    app.post(format!("/pos-transactions/{id}/refund"))
        .acting_as(&cashier)
        .json(approval("manager", PASSWORD))
        .await
        .assert_status(422);
    app.assert_database_count("pos_refunds", 0).await;
    Ok(())
}

#[laravel::test]
async fn sales_from_a_tab_showing_another_user_are_refused(app: Application) -> laravel::Result<()> {
    let alice = user("alice@test", "cashier").await?;
    let bob = user("bob@test", "cashier").await?;
    // 畫面上是 Alice，但另一個分頁已改由 Bob 登入。
    app.post("/pos-transactions")
        .acting_as(&bob)
        .header("x-pos-user", alice.id.to_string())
        .json(sale("tab-1", "cash", 150))
        .await
        .assert_status(401);
    app.assert_database_count("pos_transactions", 0).await;
    app.post("/pos-transactions")
        .acting_as(&alice)
        .header("x-pos-user", alice.id.to_string())
        .json(sale("tab-1", "cash", 150))
        .await
        .assert_ok();
    // 沒有登入、但畫面仍顯示使用者時同樣視為登入過期。
    app.get("/pos-permissions")
        .header("x-pos-user", bob.id.to_string())
        .await
        .assert_status(401);
    Ok(())
}

#[laravel::test]
async fn cash_recorded_by_sales_cannot_be_edited(app: Application) -> laravel::Result<()> {
    let cashier = user("cashier", "cashier").await?;
    let opened = app
        .post("/pos-shifts")
        .acting_as(&cashier)
        .json(json!({"request_key": "s-1", "opening_cash": 1000}))
        .await;
    let shift = opened.json()["id"].as_i64().unwrap();
    let mut body = sale("a", "cash", 200);
    body["shift_id"] = json!(shift);
    record(&app, &cashier, body).await;
    let row = laravel::db::query!("SELECT id FROM shift_transactions WHERE shift_id = {shift}")
        .scalar::<i64>()
        .await?
        .unwrap();
    // 收銀員不能把交易的現金改少，也不能預先佔用交易與退款的編號。
    app.put(format!("/pos-shifts/{shift}/transactions/{row}"))
        .acting_as(&cashier)
        .json(json!({"cash_amount": 0}))
        .await
        .assert_status(409);
    for key in ["sale:b", "refund:a"] {
        app.post(format!("/pos-shifts/{shift}/transactions"))
            .acting_as(&cashier)
            .json(json!({"request_key": key, "cash_amount": -150}))
            .await
            .assert_status(422);
    }
    let summary = app.get("/pos-shifts/current").acting_as(&cashier).await;
    assert_eq!(summary.json()["shift"]["expected_cash"], 1150);
    Ok(())
}
