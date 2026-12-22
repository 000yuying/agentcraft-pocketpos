# POS-S028：後端員工打卡

- 日期：2026-12-22
- 分支：`feat/POS-S028-time-clock-backend`（工作樹 pocketpos-POS-S028，來自最新 origin/develop）
- 狀態：後端、契約與測試完成，待人工驗收；未 commit、push、開 PR。
- 範圍：只含後端與本機 SQLite，不含前端畫面、ShiftFlow 同步、離線佇列。

## 讀過的依據

AGENTS.md、docs/engineering.md、工單 POS-S028（只寫「打卡紀錄 API，可與 ShiftFlow 共用設計」）、設計稿 POSClockIn（收銀機員工打卡）。設計稿給出：四個動作（上班、休息開始、休息結束、下班）、時間以收銀機時鐘為準並記錄機台編號、離線先存本機再補送、只打卡不登入收銀也不開錢櫃、工時扣休息、打卡更正需店長核准、同步 ShiftFlow。

## 實作

- migration `2026_12_22_000000_create_time_clock_events`：`time_clock_events`（user_id 外鍵、request_key、kind、device_code、occurred_at、timestamps），`(user_id, request_key)` 唯一，kind 有 CHECK。
- `src/time_clock.rs`：純邏輯狀態機與工時計算（含單元測試），不碰資料庫。
- API（契約已寫入 `docs/api/openapi.json`）：
  - `POST /pos-time-clock`：歸屬目前登入者；只新增、不可修改或刪除。
  - `GET /pos-time-clock`：自己的狀態、可用動作、已完成工時秒數與全部紀錄。
  - `GET /pos-time-clock/users/{user}`：店長可查任何帳號；收銀員只能查自己。
- 規則：順序為上班 → 休息開始 → 休息結束 → 下班（休息中不可直接下班；下班後可再上班）；非法轉換 409；打卡時間早於上一筆 422；相同 request_key 與相同內容重送回原紀錄（200），內容不同 409；寫入前取得 SQLite 寫入鎖避免兩台機器同時打卡的競態。
- `occurred_at` 是收銀機時間（微秒），`created_at` 是伺服器收到時間，離線補送可區分。
- `demo:reset` 先清 `time_clock_events` 再刪帳號，並有測試。
- 為降低與 PR #25、#26、#27 的衝突，新邏輯集中在新檔；既有檔案只加一行引用（mod.rs、lib.rs、web.rs 三行路由、openapi 新增 paths／schemas 與 info 描述一段、demo_reset 兩行、demo.rs 附加測試）。

## 核對落差

- 工單只有一句話，沒有欄位、狀態或權限規則；上述規則是依設計稿推得，未寫入工單者列在「待決定」。
- 現有 develop 的 `demo:reset` 在已有 POS-S018 班次時就會因 `FOREIGN KEY constraint failed (DELETE FROM users)` 失敗（以暫時測試實測，已移除）。這是 S018 既有問題，本任務未修改（S018 已列待決定）；本任務只保證打卡資料不會讓重置失敗。

## 驗證（backend 目錄，CARGO_BUILD_BUILD_DIR=target/build DB_CONNECTION=sqlite）

- `cargo test --offline --locked`：全數通過（新增 8 項打卡 API、1 項契約、5 項單元、1 項示範重置）。
- `cargo clippy --offline --locked --all-targets -- -D warnings`：通過。
- `cargo fmt --check`：通過。
- `node scripts/check-standard.mjs`、`node workspace-packages/engineering-standard/scripts/check.mjs`：通過。
- 未做瀏覽器、真機或實際離線補送驗證。

## 待決定（附建議）

```ticket
{"task":"POS-S028","author":"工程","kind":"待人決定","text":"ShiftFlow 同步：設計稿寫打卡「同步到 ShiftFlow 計算工時」，ShiftFlow 尚無對應 API。本工單先只存本機，是否另案做同步契約與重送機制？","options":[{"label":"本工單只存本機，另案做同步","why":"範圍清楚，request_key 已可作冪等鍵"},{"label":"本工單一併定義同步","why":"需 ShiftFlow 先提供契約"}],"recommend":0}
{"task":"POS-S028","author":"工程","kind":"待人決定","text":"打卡更正流程（設計稿：需店長在後台核准）目前不提供修改或刪除。要新增更正申請與核准 API 嗎？","options":[{"label":"另開工單做更正申請／核准，保留原始紀錄","why":"稽核與工時可追溯"},{"label":"允許店長直接改","why":"簡單但失去原始紀錄"}],"recommend":0}
{"task":"POS-S028","author":"工程","kind":"待人決定","text":"休息規則：設計稿有「可休 30 分鐘」與「超過 60 分鐘通知店長」，目前後端不限制休息次數或時長，也不發通知。是否要後端強制，數值是多少？","options":[{"label":"後端不強制，由前端提示，另案做逾時通知","why":"避免寫死門檻"},{"label":"後端限制次數與時長","why":"需本人提供數值"}],"recommend":0}
{"task":"POS-S028","author":"工程","kind":"待人決定","text":"店長查看「今天全店打卡紀錄」需要日期範圍與營業日（時區、跨午夜班）定義，目前只提供單一帳號全部紀錄。是否要新增全店列表與日期篩選？","options":[{"label":"另案新增，並先定營業日規則","why":"跨午夜班需明確歸屬"},{"label":"現在先用 UTC 日期切","why":"可能把夜班切成兩天"}],"recommend":0}
{"task":"POS-S028","author":"工程","kind":"待人決定","text":"打卡時間以收銀機時鐘為準；目前不限制未來時間或過久以前的補送時間。是否要容許誤差或補送期限（例如拒絕未來超過 N 分鐘）？","options":[{"label":"暫不限制，只要求不早於上一筆","why":"避免離線補送被誤擋"},{"label":"加入誤差與期限","why":"需本人提供數值"}],"recommend":0}
{"task":"POS-S028","author":"工程","kind":"待人決定","text":"機台編號 device_code 目前只限長度 64，未對照機台清單；同一人是否可同時在兩台機器打卡、是否要排班檢查（遲到、無排班打卡）也未實作。","options":[{"label":"暫不檢查，待機台與班表資料來源確定","why":"目前沒有機台與班表資料"}],"recommend":0}
```
