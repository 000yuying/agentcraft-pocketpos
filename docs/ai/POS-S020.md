# POS-S020：後端交易紀錄與退款

- 日期：2026-12-21
- 分支：`feat/POS-S020-transactions-refunds-backend`（起點 origin/develop fb71899）
- 狀態：交易記錄、查詢與全額退款 API 已實作並通過自動測試；**退款計入日結尚未實作**，示範重置已清除交易與退款，但班次資料仍會讓重置失敗（待本人決定 POS-S018-C007）。整項工單未完成，未經人工驗收。
- 版控狀態見文末「併入 develop 與示範重置修正」；以下「開工前的落差」至「未完成與風險」為首輪紀錄。

## 開工前的落差

| 項目 | 文件／設計稿 | 實際程式 |
| --- | --- | --- |
| 交易資料 | 工單要求交易查詢 API | 後端沒有交易資料表；交易只存在瀏覽器 IndexedDB，前端未上傳 |
| 退款寫入日結 | 工單需求 | 日結在 POS-S018（PR pocketpos#22），尚未併入 develop；工單前置只列 POS-S017 |
| 店長密碼 | 設計稿「退款（需店長密碼）」 | 後端只有帳號密碼，沒有 PIN |
| 發票 | 可用發票號碼搜尋；退款後「發票已作廢」 | 沒有任何發票資料或功能 |
| 付款方式 | 現金、信用卡、行動支付 | 前端只能現金結帳 |
| 示範重置 | `demo_reset.rs` 註解寫伺服器沒有交易資料 | 本任務加入交易資料後不再成立 |

## 做法

為了讓查詢有資料來源，比照 POS-S018 本人決定「納入最小寫入 API」的作法，加入一個最小的交易記錄 API。這項範圍**尚待本人確認**。

- `backend/database/migrations/2026_12_21_000000_create_pos_transactions.rs`：`pos_transactions`、`pos_refunds`。退款另存一筆，不修改原交易；主鍵保證一筆交易至多退款一次。
- `backend/src/pos_sale.rs`：金額規則，與前端 `checkout.ts` 一致，總額與找零由後端計算。
- `backend/src/actions/pos_transactions.rs`、`backend/src/http/handlers/pos_transactions.rs`、`backend/src/models/pos_transaction.rs`。
- `backend/src/routes/web.rs`、`lib.rs`、兩個 `mod.rs`：註冊。
- `docs/api/openapi.json`：四個操作與相關 schema。
- `backend/tests/pos_transactions.rs`：8 項新測試。

| 方法與路徑 | 行為 |
| --- | --- |
| `GET /pos-transactions` | `q`（交易編號開頭或總額）、`filter`（all／cash／card_or_mobile／refunded）、`page`（每頁 50 筆） |
| `POST /pos-transactions` | `receipt_id`、`payment_method`、`paid`、`lines`；相同內容重送回原紀錄，不同則 409 |
| `GET /pos-transactions/{transaction}` | 明細、收銀員、退款資料 |
| `POST /pos-transactions/{transaction}/refund` | `manager_account`、`manager_password`；全額退款 |

### 本版暫定行為（請確認，見下方留言）

- 收銀員只能查詢與退款自己的交易，店長可操作全部。
- 只有整筆退款（設計稿只有單一退款按鈕；部分退貨屬折讓 POS-12）。
- 不限退款期限，不要求退款原因。
- 店長以帳號加密碼核准，可核准自己的交易；嘗試次數沿用登入的每分鐘 5 次。
- 建立時間為後端收件時間，不是收銀台結帳時間。
- 商品名稱與單價採客戶端提供值（POS-S024 商品主檔尚未建立）。

## 驗證

Cargo／rustc 1.100.1（`~/.cargo/bin`），未安裝套件、未改 Cargo 相依。在 `backend/` 執行，環境變數 `CARGO_BUILD_BUILD_DIR=target/build DB_CONNECTION=sqlite`。

| 指令 | 結果 |
| --- | --- |
| `cargo test --offline --locked` | 通過 35 項（既有 27＋新增 8），0 失敗 |
| `cargo clippy --all-targets --offline --locked -- -D warnings` | 通過 |
| `cargo fmt --check`；migration 另以 `rustfmt --edition 2024 --check` | 通過 |
| `node scripts/check-standard.mjs`、`node workspace-packages/engineering-standard/scripts/check.mjs` | 通過 |
| `git diff --check` | 通過 |
| 暫時探測測試（示範模式記一筆交易後執行 `demo:reset`，跑完即刪） | **失敗**：`FOREIGN KEY constraint failed ... DELETE FROM users` |

回應欄位與 OpenAPI 的比對只檢查欄位名稱集合（`PosTransaction`、`PosRefund`、`PosTransactionPage`），不是完整 schema 驗證。未執行前端、瀏覽器、並行壓力測試與人工驗收。

## 未完成與風險

- 退款未計入日結：需 POS-S018 併入後，依下列決定串接。
- POS-S018 的 `shift_transactions` 只有現金淨額，與本任務的 `pos_transactions` 沒有關聯，兩者並存會重複記帳。
- **合併前必須先處理示範重置**：只要有人呼叫記錄交易 API（示範帳密公開），`demo:reset` 就會失敗；develop 合併後會自動部署示範站。
- 未做：發票號碼搜尋與作廢、日期篩選、信用卡／行動支付金流、前端串接（POS-S021）。
- 與 POS-S018 併行修改 `openapi.json`、`web.rs`、`lib.rs`、`actions/mod.rs`、`models/mod.rs`、`handlers/mod.rs`、`progress.md`，後合併者需解衝突。

## 併入 develop 與示範重置修正（2026-12-21）

首輪成果已提交並開草稿 PR pocketpos#25。POS-S018、POS-S052 併入 develop 後，本分支以本機 merge commit `4c674a3` 併入並解決衝突，兩邊功能全部保留。

`demo:reset` 現在依外鍵順序清除 `pos_refunds`、`pos_transactions`，再清除帳號；`backend/tests/demo.rs` 新增「記交易、退款、重置」回歸測試。

**仍未解決**：示範站只要有人開過班（`POST /pos-shifts`，POS-S018），`demo:reset` 仍會以 `FOREIGN KEY constraint failed ... DELETE FROM users` 失敗（暫時探測測試實測，跑完即刪）。清除班次與日結需解除鎖定紀錄保護，屬 POS-S018-C007 待決定事項，本次未處理。此問題目前已存在於 develop。

| 指令（`backend/`，環境變數同上） | 結果 |
| --- | --- |
| `cargo test --offline --locked` | 60 項通過，0 失敗 |
| `cargo clippy --all-targets --offline --locked -- -D warnings`、`cargo fmt --check` | 通過 |
| 兩項規範檢查、`git diff --check` | 通過 |

未 push、未合併；前端測試未重跑。上方首輪的「依賴未併入的 POS-S018」已解除，退款計入日結仍待下列決定。

## 工單留言

```ticket
{"task":"POS-S020","author":"工程","kind":"待人決定","text":"後端沒有交易資料。本版加入最小的交易記錄 API（POST /pos-transactions）作為查詢與退款來源，是否納入本工單？","evidence":["file:backend/src/actions/pos_transactions.rs","file:docs/ai/POS-S020.md"],"options":[{"label":"納入本工單","why":"查詢與退款才有真實資料，比照 POS-S018 的決定"},{"label":"移出，另開交易同步工單","why":"可一併設計離線同步與結帳時間，但本工單無法實際使用"}],"recommend":1}
{"task":"POS-S020","author":"工程","kind":"待人決定","text":"退款如何寫入日結？本版尚未實作，需 POS-S018 先併入。","evidence":["file:docs/ai/POS-S020.md"],"options":[{"label":"現金退款記入執行退款者目前開啟的班次；沒有開班則拒絕現金退款","why":"錢實際從當下的錢櫃拿出，已日結的班次不需解鎖"},{"label":"記回原交易的班次","why":"營收歸屬清楚，但原班次日結後已鎖定，需另訂解鎖或更正流程"}],"recommend":1}
{"task":"POS-S020","author":"工程","kind":"待人決定","text":"現金交易如何對應日結？pos_transactions 與 POS-S018 的 shift_transactions 目前各記各的。","evidence":["file:docs/ai/POS-S020.md"],"options":[{"label":"交易帶班次，日結直接由 pos_transactions 與退款計算","why":"單一資料來源，避免重複記帳；需調整 POS-S018"},{"label":"記錄交易時同步寫一筆 shift_transactions","why":"POS-S018 改動少，但兩份資料需保持一致"}],"recommend":1}
{"task":"POS-S020","author":"工程","kind":"待人決定","text":"demo:reset 在有交易紀錄後會因外鍵失敗（已實測）。合併前請決定。","evidence":["file:backend/src/console/demo_reset.rs","file:docs/ai/POS-S020.md"],"options":[{"label":"示範重置一併清除交易與退款","why":"與 POS-S018-C007 建議一致，示範站仍可試用"},{"label":"示範模式停用新增 API","why":"重置程式不動，但示範站無法試用"}],"recommend":1}
{"task":"POS-S020","author":"工程","kind":"待人決定","text":"誰可以查詢與退款哪些交易？","evidence":[],"options":[{"label":"收銀員限自己的交易，店長全部（本版）","why":"與 POS-S018 班次權限一致"},{"label":"收銀員可查全部、退款需店長密碼","why":"顧客隔班退貨時收銀員可自行找到交易"}],"recommend":2}
{"task":"POS-S020","author":"工程","kind":"待人決定","text":"退款規則：期限與原因是否要限制？","evidence":[],"options":[{"label":"不限期限、不要求原因（本版）","why":"設計稿沒有這些欄位"},{"label":"要求選擇退款原因，期限另訂","why":"利於稽核與例外事件報表；期限天數需本人提供"}],"recommend":1}
{"task":"POS-S020","author":"工程","kind":"待人決定","text":"店長密碼的驗證方式？","evidence":["file:backend/src/actions/pos_transactions.rs"],"options":[{"label":"店長帳號＋密碼，每分鐘 5 次（本版）","why":"後端現有能力即可完成"},{"label":"改用店長 PIN","why":"符合收銀台操作，但需先完成後端 PIN 與鎖定規則"}],"recommend":1}
{"task":"POS-S020","author":"工程","kind":"疑慮","text":"demo:reset 已清除交易與退款；但開過班次後仍因外鍵失敗（已實測，develop 現況亦同），需 POS-S018-C007 決定。","evidence":["file:backend/src/console/demo_reset.rs","file:backend/tests/demo.rs","file:docs/ai/POS-S020.md"]}
{"task":"POS-S020","author":"工程","kind":"證據","text":"交易記錄、查詢與全額退款 API 已實作；cargo test 35 項、clippy、fmt、兩項規範與差異檢查通過。退款計入日結未實作，未 commit。","evidence":["file:docs/ai/POS-S020.md","file:backend/tests/pos_transactions.rs","file:docs/api/openapi.json"]}
```

## 派工者驗收（2026-12-21）

35 項測試、clippy、fmt 通過。未驗證：前端、並行壓力與人工驗收。

## 審查修正（2026-12-23，PR #25）

依 `backend/AGENTS.md` 的資源導向處理器規範，退款移到 `backend/src/http/handlers/pos_refunds.rs` 的 `store`；本工單其他處理器只用標準動作。網址、方法、請求與回應、權限、限流、OpenAPI 與測試均未變更。

隔離編譯下 `cargo test --locked --jobs 3` 61 項通過、0 失敗；`cargo clippy --locked --jobs 3 --all-targets -- -D warnings`、`cargo fmt --check`、兩項規範檢查與 `git diff --check` 通過。
