# POS-S024：後台商品、價格、分類管理（後端）

這份紀錄給接手的工程師、審查者與 POS-S025（前端）使用。狀態：實作與自動化測試完成，待審查與人工驗收；未 commit、push、合併或發布。日期：2026-12-21。

## 做了什麼

店長與老闆可以用 JSON API 維護分類、商品與售價。例如店長可以把拿鐵從 75 元改成 80 元，並選擇「立即生效」或「明天 00:00 生效」。完整欄位與錯誤碼見 [OpenAPI](../api/openapi.json)。

| 方法與路徑 | 用途 | 角色 |
| --- | --- | --- |
| `GET`／`POST /pos-categories` | 列出（含商品數）、新增分類 | manager、owner |
| `PUT /pos-categories/{category}` | 改名 | manager、owner |
| `PUT /pos-category-order` | 調整順序（送出全部分類 id） | manager、owner |
| `DELETE /pos-categories/{category}` | 刪除空分類 | owner |
| `GET`／`POST /pos-products` | 列出（可用 `category_id` 篩選）、新增商品 | manager、owner |
| `GET`／`PUT /pos-products/{product}` | 查詢、修改名稱／分類／條碼／上下架 | manager、owner |
| `POST /pos-products/{product}/prices` | 改價或排程改價 | manager、owner |
| `DELETE /pos-products/{product}` | 刪除商品與價格紀錄 | owner |

## 規則

- 金額是整數新臺幣（含稅），不可為負數。
- 價格紀錄放在 `pos_product_prices`，目前售價是最後一筆已到生效時間的紀錄；不需要排程工作。
- 「明天 00:00」以臺北時間（`Asia/Taipei`）計算。
- 每個商品最多一筆排程價，最後一次儲存決定結果；價格改為目前售價即取消排程。被取代或取消的排程直接刪除，不保留紀錄。
- 分類名稱不可重複；條碼選填，有值時不可重複；商品名稱可重複。
- 新增商品須帶 `request_key`，相同內容重送回原商品（防止重複按下）。
- 分類內有商品時不可刪除（409）。分類排序清單與現況不一致時回 409。
- 收銀員一律 403。欄位驗證早於角色檢查，收銀員送出無效內容會先得到 422，不會寫入資料。
- 示範站 `demo:reset` 會一併清除分類、商品與價格紀錄。

## 主要檔案

新增：`backend/database/migrations/2026_12_21_000100_create_catalog.rs`、`backend/src/{actions,models,routes}/catalog.rs`、`backend/src/http/handlers/pos_categories.rs`、`pos_category_orders.rs`（分類排序）、`pos_products.rs`、`pos_product_prices.rs`（改價）、`backend/tests/catalog_api.rs`、`catalog_contract.rs`。

小幅修改：各 `mod.rs`、`routes/web.rs`（一行接線）、`console/demo_reset.rs`、`tests/demo.rs`、`docs/api/openapi.json`。未加依賴。

## 測試結果

於 `backend/` 執行（Rust 1.100.1，離線）：

- `cargo test --offline --locked`：58 項通過、0 失敗。
- `cargo clippy --offline --locked --all-targets -- -D warnings`：通過。
- `cargo fmt --check`：通過。
- `node scripts/check-standard.mjs`、`node workspace-packages/engineering-standard/scripts/check.mjs`、`git diff --check`：通過。

未驗證：多連線同時寫入的競態（測試使用記憶體資料庫）、真實瀏覽器與 CSRF 實機呼叫、與前端整合。敏感資訊只做人工檢視差異（僅測試用假密碼），未使用專用掃描工具。

## 設計稿與程式的落差

- 目前沒有 `owner`（老闆）角色，帳號指令只接受 manager／cashier，所以現在沒有人能刪除商品與分類。角色屬於 POS-S026。
- 收銀台仍使用 `desktop/src/catalog.ts` 寫死的 20 項商品；資料庫沒有預載商品，也沒有收銀員可讀的菜單 API，改價不會同步到收銀機。
- 設計稿的加購選項、Excel 匯入、稅別欄位、商品照片管理未實作。
- 商品以數字 id 識別；前端照片與交易紀錄使用字串 id（例如 `latte`），兩者尚無對應。

## 既有問題（非本工單修改）

develop 上只要示範帳號開過班，`demo:reset` 就會因 `shifts.user_id` 外鍵失敗並整批回滾（本次以暫時測試重現：`FOREIGN KEY constraint failed ... DELETE FROM users`），本工單的商品資料也會跟著清不掉。這是 POS-S018-C007 的待決事項。POS-S020（未合併）的 `pos_transactions`、`pos_refunds` 也參照 `users`，合併時需一併處理。

## 合併注意

POS-S020 與目前 develop 已有衝突（`actions/mod.rs`、`models/mod.rs`、`routes/web.rs`、`openapi.json`、`progress.md`）；本工單沒有增加上述程式與契約檔的衝突區塊數。OpenAPI 新內容放在 `paths` 與 `schemas` 開頭。

## 派工者驗收（2026-12-21）

58 項測試、clippy、fmt 通過。未驗證：併發寫入、瀏覽器與前端整合。

## 審查修正（2026-12-23，PR #26）

依 `backend/AGENTS.md` 的資源導向處理器規範，改價移到 `pos_product_prices::store`，分類排序移到 `pos_category_orders::update`；本工單其他處理器只用標準動作。網址、方法、請求與回應、權限、OpenAPI 與測試均未變更。

隔離編譯下 `cargo test --locked --jobs 3` 59 項通過、0 失敗；`cargo clippy --locked --jobs 3 --all-targets -- -D warnings`、`cargo fmt --check`、兩項規範檢查與 `git diff --check` 通過。
