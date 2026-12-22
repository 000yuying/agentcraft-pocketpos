# POS-S034：後端未日結不能關班

- 日期：2026-12-22
- 分支：`feat/POS-S034-shift-close-guard`（基於含 POS-S018 的 develop）
- 狀態：後端實作完成，待審查。前端另有工單，不含畫面。

## 文件與程式核對（落差）

1. 工單範圍只寫「關班前日結狀態檢查」。設計稿 `POSCloseGuard`（POS-16）的關班清單有四項：交易全部上傳、掛單已處理、現金清點與日結、發票已上傳財政部，另有「店長強制關班」（需店長 PIN 與原因並通知老闆）。
2. 程式現況：POS-S018 的「日結」會同時寫入 `shifts.closed_at` 並鎖定交易，沒有獨立的「關班」動作；因此「未日結不能關班」沒有可檢查的對象。
3. 後端只有班次、現金交易與日結資料。掛單在前端 IndexedDB（POS-S052），發票上傳與交易同步沒有後端資料；強制關班需要 PIN 與通知機制，後端也沒有。這些無法由後端判斷，本工單未實作。
4. POS-S018 紀錄寫「六個 API」，與程式一致；develop 已合併 POS-S018 的 `demo:reset` 修正；本工單追加 `shift_ends` 清除，避免關班後重置因外鍵失敗。

## 做了什麼

新增「關班」動作，建立在日結之後，不改動 POS-S018 的日結與鎖定語意：

| 方法與路徑 | 行為 |
| --- | --- |
| `POST /pos-shifts/{shift}/end` | 已日結才寫入關班紀錄；未日結回 409 且不寫入；重送回原紀錄（原操作人與時間） |
| `GET /pos-shifts/{shift}/end` | 回傳 `can_end`、`missing`（目前只可能是 `shift_close`）、`ended_by`、`ended_at` |

- 權限沿用既有規則：收銀員只能操作自己的班次，店長可操作全部；未登入 401、無權限 403、班次不存在 404、缺 CSRF 419。
- 一致性：在班次寫入鎖內檢查日結並寫入關班；另有 SQLite trigger `shift_ends_require_close`，直接寫入而未日結會被資料庫拒絕。
- migration `2026_12_22_000000_create_shift_ends.rs`（forward-only）新增 `shift_ends`（shift_id 主鍵、ended_by、ended_at），不更動既有資料表。
- `docs/api/openapi.json` 追加兩個操作與 `ShiftEnd`、`ShiftEndStatus` schema。

## 檔案

新增：`backend/database/migrations/2026_12_22_000000_create_shift_ends.rs`、`backend/src/actions/shift_ends.rs`、`backend/src/http/handlers/shift_ends.rs`、`backend/tests/shift_end.rs`、本檔。

修改（皆為追加）：`backend/src/actions/mod.rs`（1 行）、`backend/src/http/handlers/mod.rs`（1 行）、`backend/src/routes/web.rs`（2 行路由，用完整路徑）、`docs/api/openapi.json`、`docs/progress.md`；另修改 `backend/src/console/demo_reset.rs`、`backend/tests/demo.rs` 與 README，補齊關班後的示範重置。

可能與 #25～#29 重疊：`routes/web.rs`、`http/handlers/mod.rs`、`actions/mod.rs`、`docs/api/openapi.json`、`docs/progress.md`（皆為追加，衝突應只在相鄰行）；未改 `shifts.rs`、`models`、`lib.rs`；既有 demo 回歸測試追加關班與清除斷言，原檢查皆保留。

## 測試

在 `backend` 目錄，環境 `PATH=$HOME/.cargo/bin:$PATH CARGO_BUILD_BUILD_DIR=target/build DB_CONNECTION=sqlite`：

| 指令 | 結果 |
| --- | --- |
| `cargo test --offline --locked` | 退出碼 0；56 項通過、0 失敗（既有 52＋新增 4；demo 8 項） |
| `cargo clippy --all-targets --offline --locked -- -D warnings` | 退出碼 0（本輪無警告） |
| `cargo fmt --check` | 退出碼 0 |
| `node scripts/check-standard.mjs`（Repo 根目錄） | 退出碼 0；工程規範引用 0.2.1 一致 |
| `node workspace-packages/engineering-standard/scripts/check.mjs` | 退出碼 0 |
| `git diff --check` | 退出碼 0 |

新增 4 項：未日結拒絕與日結後成功／重送一致／狀態查詢、越權／未登入／不存在班次／店長可操作、資料庫 trigger 拒絕直接寫入、實際回應對照 OpenAPI（含 409）。未測：前端、真實多程序並行、人工驗收。

### 關班後示範重置回歸

擴充既有 `reset_clears_shifts_closes_and_locked_transactions`：經 API 建立班次、現金交易、日結與關班，確認 `shift_ends` 有 1 筆，再連續重置兩次，各次確認 `shift_ends`、日結、交易、班次、Session 為 0，帳號為 2；兩個示範帳號皆可登入，收銀員可沿用舊 request_key 重新開班、日結與關班。既有 `/api/demo` 斷言保留，未增加測試函式數。

修正前執行 `cargo test --offline --locked --test demo reset_clears -- --nocapture`，退出碼 101、1 項失敗，實際錯誤：

```text
FOREIGN KEY constraint failed (Connection: sqlite, Driver: SQLite, SQL: DELETE FROM shifts)
```

`demo_reset.rs` 在原有交易內先刪 `shift_ends`，再刪 `shift_closes`、解除交易鎖定、刪班次交易、班次與帳號；不更動觸發器、依賴或一般 API 行為。README 同步列出關班紀錄也會重置。本輪只修改目前工作樹，Portal 全域索引交派工者同步，未在示範站驗證或部署。

## 待決定

1. 店長強制關班（設計稿有）：需 PIN、原因、通知老闆，後端無對應機制。建議另開工單，待決定通知方式與是否留稽核紀錄；本工單不提供繞過。
2. 「未結清」的定義：本工單只以「已日結」判斷。掛單、交易上傳、發票上傳是否也要擋關班，因資料不在後端未實作。建議由前端工單沿用 POS-S052 的掛單提示並串接本 API，發票待有後端資料來源再納入 `missing`。
3. 關班後是否登出、可否重新開班、是否需要撤銷：未提供。建議先不提供，需求明確後另案。
4. 同一帳號可否在前一班未關班時開新班：POS-S018 無限制，本工單未改。建議由本人決定後另案。

### 工單留言

```ticket
{"task":"POS-S034","author":"工程","kind":"待人決定","text":"設計稿有店長強制關班（PIN、原因、通知老闆），後端無對應機制；本工單不提供繞過。","options":[{"label":"另開工單處理強制關班與稽核","why":"需先定通知與稽核方式"},{"label":"不做強制關班","why":"最嚴格，但日結無法完成時班次會卡住"}],"recommend":0}
{"task":"POS-S034","author":"工程","kind":"證據","text":"新增 POST/GET /pos-shifts/{shift}/end，未日結回 409；後端 56 項測試、Clippy、fmt 通過；未 commit 或 push。","evidence":["file:docs/ai/POS-S034.md","file:docs/api/openapi.json","file:backend/tests/shift_end.rs"]}
```
