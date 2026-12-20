# POS-S018：後端交班日結

- 日期：2026-12-20（保留 2026-12-19 首輪紀錄）
- 分支：`feat/POS-S018-shift-close-backend`
- 狀態：開發中；原三項業務受阻已解除，API 與測試已撰寫，示範重置相容性待本人決定。
- 工作樹初始無未提交變更；未 commit、push、合併或發布。

## 2026-12-19 首輪歷史紀錄

以下內容與 ticket 保留，受阻敘述屬當時狀態；最新內容見後段 2026-12-20 紀錄。

## 現況與範圍缺口

已閱讀根目錄及後端 AGENTS、後端 writing-laravel-rust-apps 技能、README、專案進度、既有任務紀錄與後端路由／使用者模型／登入處理程式，並核對 Portal portfolio.json 的 POS-S018 定義。Repo 無 `.codegraph/`。

後端模型只有 User，migration 只有 users、cache、jobs 與 role；沒有班次、交易、期初備用金或現金進出資料。交易仍保存在前端 IndexedDB，README 亦明載不會同步後端。現有路由僅登入與權限、示範設定、版本與文件等能力，沒有交易新增／修改 API。因此目前無法直接在既有交易寫入流程加上班次鎖定；不得以接受客戶端應有金額或只有日結旗標宣稱達成鎖定驗收。

### 工單留言

```ticket
{"task":"POS-S018","author":"工程","kind":"待人決定","text":"後端沒有班次、交易模型及寫入 API。是否將最小班次與交易新增／修改納入本工單，作為日結計算及鎖定的資料來源？此部分停止實作。","evidence":["file:backend/src/models/mod.rs","file:backend/src/routes/web.rs","file:backend/src/routes/api.rs","file:README.md"],"options":[{"label":"納入最小班次與交易寫入 API","why":"可用後端真實資料計算應有金額並驗證鎖定後禁止新增及修改"},{"label":"先制定契約，另案建置班次與交易後端","why":"避免擴大本工單，但鎖定實作與驗收需等待前置工單"}],"recommend":1}
{"task":"POS-S018","author":"工程","kind":"待人決定","text":"現有角色只有 manager／cashier，尚無日結權限或班次歸屬規則。請確認查看與執行日結的權限，此部分停止實作。","evidence":["file:backend/src/models/user.rs","file:backend/src/http/handlers/pos_sessions.rs"],"options":[{"label":"收銀員限自己班次，店長可操作全部","why":"支援收銀員自行交班，但需建立班次歸屬檢查"},{"label":"僅店長可查看與執行日結","why":"集中控管，但收銀員交班必須等待店長"}]}
{"task":"POS-S018","author":"工程","kind":"待人決定","text":"請確認應有現金公式與差額處理，不自行寫死門檻、時間或核准規則。退款、提領與補入目前也無後端來源，此部分停止實作。","options":[{"label":"期初備用金加本班現金交易淨額，非零差額必填原因，無禁止門檻","why":"可形成最小對帳流程；須明確確認現金進出及退款是否排除本期"},{"label":"先補充現金進出、退款與差額核准規則","why":"避免應有現金漏算，但需本人提供規則後才能設計契約"}],"recommend":1}
{"task":"POS-S018","author":"工程","kind":"疑慮","text":"環境找不到 cargo／rustc，版本文件定位腳本與後端測試均無法啟動。尚未驗證任何日結功能，未修改實作、migration 或 OpenAPI。","evidence":["file:docs/ai/POS-S018.md"]}
{"task":"POS-S018","author":"工程","kind":"證據","text":"兩項工程規範一致性檢查退出碼均為 0；只代表文件規範檢查，不代表日結功能完成。","evidence":["file:docs/ai/POS-S018.md"]}
```

### API 與變更

- 本輪僅新增本任務紀錄及更新 `docs/progress.md`。
- API 清單：尚未新增或修改，等待上述本人確認。
- 未新增依賴、未修改既有測試判定、前端或部署設定。

### 驗證

| 指令 | 結果 |
| --- | --- |
| `node scripts/check-standard.mjs` | 通過，退出碼 0；工程規範引用 0.2.1 一致 |
| `node workspace-packages/engineering-standard/scripts/check.mjs` | 通過，退出碼 0；內容與格式檢查通過 |
| `cd backend && cargo test --offline --locked` | 未執行：退出碼 127，`cargo: command not found`，未啟動測試 |
| `cd backend && sh .agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` | 未能定位版本文件：rustc 與 cargo 均不存在 |
| `cargo fmt --check`、`cargo clippy --all-targets --offline --locked -- -D warnings` | 未執行：同環境缺少 Rust 工具鏈 |

未修改前端，未執行前端建置及瀏覽器測試。日結正常、驗證錯誤、權限、整數邊界、重複送出及鎖定後新增／修改拒絕測試均尚未實作或執行，不列為通過。

### 後續交接

本人確認上述選項後，再讀鎖定框架相關指南與共用設計規範，沿用既有 Session／CSRF／錯誤格式，設計 migration、API 與契約測試。重複送出與交易／日結競態必須在資料庫交易中驗證，避免先檢查再寫入的鎖定漏洞。

Portal 全域進度位於本工作樹可寫範圍外，本輪未修改；請派工者同步 POS-S018「受阻」及本紀錄連結，不標為完成。


## 2026-12-20 本輪實作

### 本人決定與範圍

派工者轉達的三項本人決定已生效，原三項「待人決定」不再阻擋實作：

1. 納入最小班次與現金交易新增／修改後端 API，作為日結計算及鎖定的資料來源；不修改前端 IndexedDB。
2. 收銀員只能查看及操作自己的班次；店長可操作全部班次。
3. 應有現金＝期初備用金＋本班現金交易淨額；差額非零必填原因，不設差額禁止門檻。

本輪沒有安裝工具鏈、下載新套件或變更 Cargo 相依。初查只有無預設工具鏈的 rustup shim，版本文件不存在；下載框架文件的核准請求被拒絕（`approval request failed`）。後續環境已有 Cargo／rustc 1.100.1 及鎖定版 registry 快取，故直接讀取現有 0.2.0 的 database、queries、migrations、schema、handlers、validation、testing 文件並執行離線檢查。環境前後狀態分開記錄，不沿用上一輪「未執行」作為本輪結果，也不宣稱由本 Agent 安裝。

### 模組、資料與一致性

- `src/http/handlers/shifts.rs`、`shift_transactions.rs`、`shift_closes.rs`：typed input、登入驗證、路徑參數與 JSON 回應；沿用 web 群組 Session、CSRF 及框架 401／403／404／409／419／422 錯誤格式。
- `src/actions/shifts.rs`：協調班次歸屬、重送、資料庫讀寫及交易；SQL 值一律參數綁定。`src/models/shift.rs` 使用官方 `db::FromRow`，承接三張表的資料。
- `src/shift_close.rs`：不依賴 HTTP／ORM 的整數對帳與角色／歸屬規則。面額乘數量、應有及差額採 checked 整數運算；現金淨額先以 i128 累加後檢查 i64 範圍，避免正負交易的讀取順序造成中間溢位。
- forward-only migration 新增 `shifts`、`shift_transactions`、`shift_closes`。班次擁有者連到 users；交易連到班次；一班至多一筆日結（shift_id 主鍵），重送鍵分別有使用者／班次範圍的唯一約束。
- SQLite 不支援 SELECT FOR UPDATE。新增／修改交易及日結均在 `db::transaction` 中先執行 `UPDATE shifts SET id = id` 取得寫入鎖，再檢查歸屬／開放狀態、讀取現金來源並保存結果。取得鎖之前不讀取交易快照。
- 日結快照與班次 closed_at 同一交易提交；任何驗證失敗均回滾，不會留下半筆日結或鎖定。
- SQLite trigger 另擋已鎖定班次的交易 INSERT／UPDATE／DELETE，UPDATE 同時檢查原班次與新班次，避免移動交易繞過鎖定。沒有交易刪除或班次解鎖 HTTP API。
- 日結重送將面額排序、原因去除前後空白後比較；相同內容回原操作人、時間及快照，有效但不同內容回 409，無效輸入回 422。班次及交易 POST 用 request_key 去重，同鍵不同現存內容回 409；交易鎖定後包含相同 key 的 POST 亦回 409。

### API 清單

皆要求 `Accept: application/json` 與既有 Session；寫入另須既有 CSRF。成功及相同內容重送均回 200。契約沿用 `docs/api/openapi.json`，非 production 文件頁直接提供同一份檔案。

| 方法與路徑 | 輸入／行為 |
| --- | --- |
| `POST /pos-shifts` | request_key、opening_cash；建立歸目前登入者的班次 |
| `GET /pos-shifts/{shift}` | 查看班次與 closed_at |
| `POST /pos-shifts/{shift}/transactions` | request_key、cash_amount；新增本班現金淨額資料 |
| `PUT /pos-shifts/{shift}/transactions/{transaction}` | cash_amount；覆寫本班指定交易金額 |
| `POST /pos-shifts/{shift}/close` | counts、選填 difference_reason；保存對帳、鎖定本班交易 |
| `GET /pos-shifts/{shift}/close` | 讀取保存的日結快照，未日結回 404 |

金額及數量使用 i64，期初／清點數量不得負數，現金交易淨額可正、零或負；面額只要求正整數，沒有寫死面額白名單。清點 counts 必須提供，可為空陣列代表實點零；重複面額拒絕。差額＝實點－應有，正值溢收、負值短少。客戶端提交的應有金額／淨額不採用，來源只取本班後端交易。

本期沒有自動換日、營業日分組、截止時間、單人可開班數、差額門檻、核准程序或解鎖能力；不以寫死常數填補這些未定需求。cash_amount 只代表現金淨額，不是完整商品訂單、退款核准、提領工作流程、發票或正式金流實作。

### 檔案清單

新增：

- `backend/database/migrations/2026_12_20_000000_create_shifts.rs`
- `backend/src/models/shift.rs`
- `backend/src/actions/mod.rs`、`backend/src/actions/shifts.rs`
- `backend/src/shift_close.rs`
- `backend/src/http/handlers/shifts.rs`、`shift_transactions.rs`、`shift_closes.rs`
- `backend/tests/shift_close.rs`、`shift_close_api.rs`、`shift_close_contract.rs`

修改：

- `backend/src/lib.rs`、`backend/src/models/mod.rs`、`backend/src/http/handlers/mod.rs`：模組註冊。
- `backend/src/routes/web.rs`：六個 JSON 路由。
- `docs/api/openapi.json`：六個操作、輸入／回應 schema、認證及失敗／重送語意。
- `docs/ai/POS-S018.md`、`docs/progress.md`：本輪交接及進度。

### 驗證紀錄

最終檢查使用 Cargo／rustc 1.100.1，未安裝或更新工具鏈。以下指令在 backend 執行（最後兩項規範檢查及 Git 指令在 Repo 根目錄）。

| 指令 | 實際結果 |
| --- | --- |
| `CARGO_BUILD_BUILD_DIR=target/build DB_CONNECTION=sqlite DATABASE_URL=sqlite::memory: cargo test --offline --locked` | 退出碼 0；50 項通過，0 失敗（既有 27 項＋新增 23 項） |
| `cargo fmt --check` | 退出碼 0 |
| `CARGO_BUILD_BUILD_DIR=target/build DB_CONNECTION=sqlite DATABASE_URL=sqlite::memory: cargo clippy --all-targets --offline --locked -- -D warnings` | 退出碼 0，未放寬警告判定 |
| `rustfmt --edition 2024 --check database/migrations/2026_12_20_000000_create_shifts.rs` | 退出碼 0；另查 macro 內嵌 migration 的格式 |
| `node scripts/check-standard.mjs` | 退出碼 0，引用 0.2.1 一致 |
| `node workspace-packages/engineering-standard/scripts/check.mjs` | 退出碼 0，內容與格式通過 |
| `git diff --check` | 退出碼 0 |

新增 23 項分為核心規則 10、HTTP／資料庫 12、實際回應契約 1。既有測試未修改。未執行前端／瀏覽器測試，因本輪沒有前端變更。真實多程序壓力及人工驗收未執行。

初次嘗試的失敗保留如下：

- 原樣 `cargo test --offline --locked`／Clippy：Cargo 預設 build-dir 在沙箱可寫範圍外，無法建立 build 目錄；未開始功能測試。後續以 `CARGO_BUILD_BUILD_DIR=target/build` 指向工作樹內目錄。
- 首次編譯發現 migration 的 primary 呼叫順序與 ZonedDateTime／Timestamp 型別不符，已依編譯診斷修正。
- 首次 HTTP 功能測試：未設定 DB_CONNECTION，框架預設 postgres，9 項在 app boot 階段失敗；不是功能通過。後續明確指定 `DB_CONNECTION=sqlite DATABASE_URL=sqlite::memory:`，不變更 .env 或部署設定。
- 首次 Clippy：1 項 needless_question_mark，已移除多餘 Ok／?；不放寬 lint。

核心測試涵蓋零元／空班、正負現金淨額、差額原因、無禁止門檻、重複面額、無效數量、所有金額運算溢位與累加順序。HTTP／資料庫測試涵蓋輸入驗證、越權／店長／收銀員／未登入、CSRF、缺資料、跨班交易、重送與衝突、失敗不鎖定、鎖定後新增／修改拒絕、直接 SQL 異動拒絕、並行新增／修改與日結、並行重複日結。契約沿用既有路由雙向比較，另核對本功能實際回應的 required／type／integer range／巢狀 schema 子集，不宣稱完整 OpenAPI 語意驗證。

### 未做與風險

- 未改前端 IndexedDB、畫面、部署設定或既有測試判定；未 commit、push、合併或發布。
- 需要有人在合併及啟用 API 前確認下列示範模式重置規則；此部分未自行修改。
- 真實多程序／多連線檔案 SQLite 壓力測試及人工驗收未執行。並行 HTTP 測試使用框架隔離的 SQLite 測試資料庫，不等於正式主機壓力證據。
- 日結目前讀取本班現金金額至記憶體，以整數計算；超大量班次需另行評估串流累加及效能。
- Portal workspace-management 全域索引在本工作樹可寫範圍外，尚未修改；請派工者依本紀錄同步實際結果與新增待決事項，不沿用原三項業務受阻，也不標示已合併／發布。

### 本輪工單留言

```ticket
{"task":"POS-S018","author":"工程","kind":"提案","text":"依 2026-12-20 本人定案納入最小班次與現金交易 API；以資料庫交易與班次寫入鎖協調對帳及鎖定，另以 SQLite trigger 擋鎖定交易異動。原三項待人決定保留為歷史並解除受阻。","evidence":["file:backend/src/actions/shifts.rs","file:backend/database/migrations/2026_12_20_000000_create_shifts.rs","file:docs/ai/POS-S018.md"]}
{"task":"POS-S018","author":"工程","kind":"待人決定","text":"既有 demo:reset 只刪 Session／帳號。新增班次與日結外鍵後，已有班次的帳號不能直接刪除，示範重置有相容性風險；此部分停止修改，請確認示範後端資料保留規則。","evidence":["file:backend/src/console/demo_reset.rs","file:backend/database/migrations/2026_12_20_000000_create_shifts.rs"],"options":[{"label":"示範重置一併清除後端班次、交易與日結","why":"保留既有示範帳號重建行為，需明確允許僅在示範重置時清除鎖定紀錄"},{"label":"示範模式停用本輪新增 API","why":"維持原重置範圍，但示範站無法試用後端交班日結"}],"recommend":1}
{"task":"POS-S018","author":"工程","kind":"證據","text":"六個班次／現金交易／日結 API、migration、整數對帳與鎖定測試已實作。最終離線後端回歸 50 項、格式、Clippy、兩項規範及差異檢查通過；未 commit 或 push。示範重置相容性仍待本人決定，不列為整項驗收完成。","evidence":["file:docs/ai/POS-S018.md","file:docs/api/openapi.json","file:backend/tests/shift_close.rs","file:backend/tests/shift_close_api.rs","file:backend/tests/shift_close_contract.rs"]}
```

## 派工者驗收（2026-12-20）

- Rust 1.100.1：`cargo test --offline --locked --no-fail-fast` 50 項通過（臨時 APP_KEY、SQLite 記憶體資料庫）；`cargo clippy --all-targets -- -D warnings`、`cargo fmt --check` 通過。
- 前端目前仍把交易存在 IndexedDB，沒有寫入本任務的後端 API；POS-S019 需一併處理，否則日結金額不含實際交易。

## CI 修正（2026-12-21）

- PR #22 的 `backend` 失敗 3 項：首次日結回應的 `closed_at` 為奈秒精度，重送與查詢讀回資料庫只到微秒。本機 macOS 時鐘只到微秒，先前未出現。
- 修正：寫入後讀回日結紀錄再回傳。新增以 `travel_to` 固定奈秒時間的回歸測試，修正前在本機失敗、修正後通過。
- `cargo test --offline --locked` 51 項通過；`cargo clippy --all-targets -- -D warnings`、`cargo fmt --check` 通過。
