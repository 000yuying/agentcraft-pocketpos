# POS-S018：示範重置一併清除班次與日結

- 日期：2026-12-22
- 分支：`fix/POS-S018-demo-reset`（基於含 POS-S018 的 origin/develop `47a2c73`）
- 依據：本人已決定「示範重置一併清除後端班次、交班與日結資料」。
- 未 commit、push、開 PR、合併或部署；未改 Portal、未加依賴。

## 根因

POS-S018 新增 `shifts.user_id`、`shift_closes.closed_by` 兩個指向 `users` 的外鍵，以及 `shift_transactions.shift_id`、`shift_closes.shift_id` 指向 `shifts`。原本 `demo:reset` 只刪 `sessions` 與 `users`，只要示範站有人開過班，`DELETE FROM users` 就因外鍵失敗：

```
FOREIGN KEY constraint failed (Connection: sqlite, Driver: SQLite, SQL: DELETE FROM users)
```

整段在同一個資料庫交易內，所以失敗時不會刪掉任何資料，但示範站之後每次排程重置都會失敗，帳號、密碼與公開資料無法回到初始狀態。

## 修正

`backend/src/console/demo_reset.rs` 在同一個資料庫交易內依外鍵順序清除：

1. `sessions`
2. `shift_closes`（參照班次與帳號）
3. `UPDATE shifts SET closed_at = NULL WHERE closed_at IS NOT NULL`（解除交易鎖定，見下節）
4. `shift_transactions`（參照班次）
5. `shifts`（參照帳號）
6. `users`，再重建兩個示範帳號

`GET /api/demo` 的程式與回應欄位未改。

## 交易鎖定觸發器的處理方式與風險

migration 建立 `shift_transactions_locked_insert／update／delete` 三個 SQLite 觸發器：班次 `closed_at` 不為空時，對該班交易的新增、修改、刪除一律 `RAISE(ABORT, 'shift_closed')`。只依外鍵順序刪除仍會失敗；已實測暫時拿掉第 3 步時，錯誤為 `shift_closed (... SQL: DELETE FROM shift_transactions)`。

採用方式：同一個資料庫交易內先把已關班班次的 `closed_at` 清空，再刪交易與班次。觸發器只掛在 `shift_transactions`，`shifts` 沒有觸發器，所以這一步不會被擋。

未採用的做法：

- `DROP TRIGGER` 後重建：屬於結構變更，中途失敗或程式與 migration 定義不同步時，正式資料庫可能永久失去鎖定防線。
- 改 migration 加 `ON DELETE CASCADE` 或在觸發器加例外條件：要改已合併的 migration 或新增 migration，範圍超出本次修正；觸發器例外條件也會讓一般 API 多一條繞過路徑。

風險：

- 這一步的意義是「重置時暫時解除鎖定」，只在 `demo:reset` 內執行，而且該指令在未開示範模式或示範密碼不合格時拒絕執行，正式站不會跑到。
- SQLite 寫入交易期間持有寫入鎖，其他連線看不到 `closed_at` 被清空的中間狀態；任何一步失敗整段還原。
- 若日後新增其他依 `shifts.closed_at` 判斷的觸發器（例如掛在 `shifts` 上的 UPDATE 觸發器），這一步可能被擋，需要同步調整。

## 測試

`backend/tests/demo.rs` 新增 `reset_clears_shifts_closes_and_locked_transactions`：先重置建立示範帳號，以收銀員建立一個已關班（含現金交易與日結）、一個未關班的班次並登入，連續重置兩次，確認 `shift_closes`、`shift_transactions`、`shifts`、`sessions` 皆為 0、`users` 為 2；兩個示範帳號都能登入，收銀員能用相同 request_key 重新開班與關班；`/api/demo` 仍回原本的重置分鐘數與密碼。既有 `demo_info_lists_both_roles` 未改，持續驗證 `/api/demo` 完整回應。

| 指令（在 `backend/`，前置 `PATH=$HOME/.cargo/bin:$PATH CARGO_BUILD_BUILD_DIR=target/build DB_CONNECTION=sqlite`） | 結果 |
| --- | --- |
| 修正前 `cargo test --offline --locked --test demo` | 新測試失敗：`FOREIGN KEY constraint failed ... DELETE FROM users`；其餘 7 項通過 |
| 暫時拿掉解除鎖定步驟 `cargo test --offline --locked --test demo reset_clears` | 失敗：`shift_closed ... DELETE FROM shift_transactions`（驗證後已還原） |
| 修正後 `cargo test --offline --locked` | 通過，共 52 項（demo 8 項） |
| `cargo clippy --all-targets --offline --locked -- -D warnings` | 通過，退出碼 0 |
| `cargo fmt --check` | 通過，退出碼 0 |
| `node scripts/check-standard.mjs`（Repo 根目錄） | 通過，工程規範引用 0.2.1 一致 |
| `node workspace-packages/engineering-standard/scripts/check.mjs` | 通過 |
| `git diff --check` | 通過 |

未在示範站或正式資料庫實測；未執行遠端 CI。

## 尚未合併 PR 合併後需要追加的清除

本次不處理下列 PR 的資料表。各 PR 分支目前已各自在 `demo:reset` 加了清除步驟（以 2026-12-22 的遠端分支內容核對），合併時須與本次修改解衝突並保留以下整體順序，全部放在 `DELETE FROM users` 之前：

| PR | 資料表 | 外鍵 | 清除順序 |
| --- | --- | --- | --- |
| #25 POS-S020 交易與退款 | `pos_refunds`、`pos_transactions` | 退款參照交易與帳號（`requested_by`、`approved_by`）；交易參照帳號 | 先 `pos_refunds` 再 `pos_transactions` |
| #26 POS-S024 商品管理 | `pos_product_prices`、`pos_products`、`pos_categories` | 價格參照商品與帳號（`changed_by`）；商品參照分類 | `pos_product_prices` → `pos_products` → `pos_categories`（分類與商品不參照帳號，但示範站要回到乾淨狀態，仍一併清除） |
| #29 POS-S028 員工打卡 | `time_clock_events` | 參照帳號 | 在 `users` 之前任一位置 |
| #27 POS-S019 交班畫面、#28 POS-S026 權限 | 無新增資料表 | — | 不需追加；#28 若改角色值，需確認 `ACCOUNTS` 重建的角色仍合法 |

建議合併後的完整順序：

1. `sessions`
2. `pos_refunds` → `pos_transactions`
3. `pos_product_prices` → `pos_products` → `pos_categories`
4. `shift_closes` → 解除班次鎖定 → `shift_transactions` → `shifts`
5. `time_clock_events`
6. `users`，重建示範帳號

注意：#25 的 `pos_transactions` 目前與 `shifts` 沒有外鍵；若後續讓交易參照班次，或對 `pos_transactions` 加上類似的關班鎖定觸發器，需改成先處理鎖定再刪交易，並調整第 2、4 步的先後。每個 PR 合併時都應比照本次測試，先寫入該表資料再重置，確認不會外鍵失敗。

## 待決定

- 本修正與 #25、#26、#29 都改到 `demo_reset.rs` 同一段，合併順序會造成衝突。建議先合併本修正（develop 已有班次表，示範站目前即會重置失敗），再讓其餘 PR 跟上 develop 解衝突。
