# POS-S044：發票字軌快用完提醒（後端）

日期：2026-12-22。狀態：後端實作與自動測試完成，待 Code Review 與人工驗收。分支 `feat/POS-S044-invoice-track-alert`，從最新 develop（47a2c73）建立。

## 目的

工單需求只有一句：「字軌配號與剩餘數量」。設計稿 `POSInvoiceTrack.dc.html`（POS-21）另畫了提醒門檻、預估天數、分配給收銀機、下一期取號提醒與提醒紀錄，這些工單沒有明寫，本次不做，列於「待決定」。

## 文件與程式核對（落差）

- 實作前程式沒有任何發票字軌、號碼區間資料表或 API（grep 發票、字軌、invoice 僅有文件提及）。
- `docs/design/POS-S017-frontend-redesign.md` 記載電子發票整合（字軌配號、作廢、折讓）為「不做」，且需另行整合財政部服務；本工單的「配號」因此只解讀為「系統內記錄已取得的號碼區間並依序發號」，不是向財政部取號。
- 工單前置為 POS-S017（前端改版），與後端資料無依賴，前置資料（字軌、區間）本來就不存在，所以由本工單新增「匯入區間」API。
- 設計稿的「收銀機」在後端沒有對應資料，故沒有做分配給收銀機。

## 本次實作

資料表（`backend/database/migrations/2026_12_22_000100_create_invoice_tracks.rs`）：

- `invoice_tracks`：字軌代碼、期別文字（選填）、起訖號碼、下一個號碼、匯入者、`request_key`（唯一）。資料庫檢查：起始非負、結束不小於起始、下一個號碼在起始到結束＋1 之間。
- `invoice_numbers`：每次領號一筆（字軌、領號者、`request_key`、號碼）；同字軌內 `request_key` 與號碼各自唯一。

API（細節見 `docs/api/openapi.json`）：

| 方法與路徑 | 角色 | 行為 |
| --- | --- | --- |
| `GET /pos-invoice-tracks?low_threshold=N` | 店長 | 列出字軌：total、used、remaining、low。low 為剩餘嚴格小於門檻；未帶門檻為 null；後端不儲存門檻。 |
| `POST /pos-invoice-tracks` | 店長 | 匯入區間。同 key 同內容回原資料；同 key 不同內容、或與同字軌既有區間重疊回 409。結束小於起始、號碼超出 0～99999999 回 422。 |
| `POST /pos-invoice-tracks/{track}/numbers` | 收銀員、店長 | 領下一個號碼。同 key 重送回同號；用完回 409；字軌不存在 404。以 SQLite 寫入鎖加交易保證不重複、不跳號。 |

其他：

- 角色沿用現有字串：店長 `manager`、收銀員 `cashier`（設計稿權限表：字軌管理收銀員不可、店長可）。`owner` 角色尚未存在於 develop。
- `demo:reset` 於刪除使用者前先清空兩張新表。
- 沒有新增依賴。

## 測試

在 `backend/` 以 `PATH=$HOME/.cargo/bin:$PATH CARGO_BUILD_BUILD_DIR=target/build DB_CONNECTION=sqlite` 執行：

- `cargo test --offline --locked`：全部通過，無失敗；新增 `tests/invoice_tracks_api.rs`（7 項：領號與剩餘、門檻邊界、用完與重送、匯入冪等與重疊、輸入驗證、角色與未登入、`demo:reset` 清空）與 `tests/invoice_tracks_contract.rs`（1 項：回應對照 OpenAPI，含 409／422）。既有 `api_contract` 的「路由與 OpenAPI 雙向一致」測試也通過。
- `cargo clippy --all-targets --offline --locked -- -D warnings`：無警告。
- `cargo fmt --check`：通過。

未驗證：多連線同時領號的壓力測試（測試環境為單一記憶體資料庫）；`demo:reset` 在已有班次時失敗為既有問題，另案，未處理。

## 待決定（每項附建議）

1. 提醒門檻（剩幾張提醒）與是否由後端儲存：目前由 `low_threshold` 查詢參數帶入。建議由本人定預設值後，另開工單加「提醒設定」表。
2. 「預估幾天內用完」與「每少 20 張再提醒」：需要銷量統計與提醒紀錄，目前不做。建議先上張數門檻，預估天數待有發票用量資料。
3. 字軌格式與號碼範圍：目前只限字軌代碼 ≤10 字元、號碼 0～99999999（假設 8 位數，也避免張數溢位）；未驗證兩碼英文字母、期別規則。建議對照財政部規範後收緊。
4. 分配給多台收銀機：後端沒有收銀機實體。建議先定義收銀機識別，再開工單做分配與自動接續。
5. 號碼作廢、跳號、退回與用完後換下一組：目前領出即不可回收。建議與電子發票開立任務一起定義。
6. 領號是否綁定交易或發票：目前只以 `request_key` 去重，未連結交易。建議等發票開立任務決定。
7. 老闆角色：develop 尚無 `owner`，目前僅店長可管理。#28 合併後再補。
8. 電子發票整合（財政部、Turnkey）：本次不做。

## 可能重疊的待合併 PR

- #25（POS-S020）、#24（POS-S024）、#28（POS-S026）、#29（POS-S028）皆改 `docs/progress.md`、`docs/api/openapi.json`、`backend/src/routes/web.rs`、`backend/src/http/handlers/mod.rs`、`backend/src/actions/mod.rs`、`backend/src/models/mod.rs`、`backend/src/console/demo_reset.rs`。
- #25、#24、#29 另改 `backend/tests/demo.rs`（本次未改，改用獨立測試檔）。#28 改 `backend/src/lib.rs`、`console/create_user.rs`（本次未改）。
- `routes/mod.rs`：#24 也新增 `routes/catalog.rs`；兩邊都在檔尾加一行，可能需手動排序。
- `demo_reset.rs`：#20、#24、#28、#29 都會加刪表語句，順序需注意外鍵（本次兩表先於 users 刪除）。
