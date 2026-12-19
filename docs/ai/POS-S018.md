# POS-S018：後端交班日結

- 日期：2026-12-19
- 分支：`feat/POS-S018-shift-close-backend`
- 狀態：受阻，等待本人確認業務規則及交易後端範圍。
- 工作樹初始無未提交變更；未 commit、push、合併或發布。

## 現況與範圍缺口

已閱讀根目錄及後端 AGENTS、後端 writing-laravel-rust-apps 技能、README、專案進度、既有任務紀錄與後端路由／使用者模型／登入處理程式，並核對 Portal portfolio.json 的 POS-S018 定義。Repo 無 `.codegraph/`。

後端模型只有 User，migration 只有 users、cache、jobs 與 role；沒有班次、交易、期初備用金或現金進出資料。交易仍保存在前端 IndexedDB，README 亦明載不會同步後端。現有路由僅登入與權限、示範設定、版本與文件等能力，沒有交易新增／修改 API。因此目前無法直接在既有交易寫入流程加上班次鎖定；不得以接受客戶端應有金額或只有日結旗標宣稱達成鎖定驗收。

## 工單留言

```ticket
{"task":"POS-S018","author":"工程","kind":"待人決定","text":"後端沒有班次、交易模型及寫入 API。是否將最小班次與交易新增／修改納入本工單，作為日結計算及鎖定的資料來源？此部分停止實作。","evidence":["file:backend/src/models/mod.rs","file:backend/src/routes/web.rs","file:backend/src/routes/api.rs","file:README.md"],"options":[{"label":"納入最小班次與交易寫入 API","why":"可用後端真實資料計算應有金額並驗證鎖定後禁止新增及修改"},{"label":"先制定契約，另案建置班次與交易後端","why":"避免擴大本工單，但鎖定實作與驗收需等待前置工單"}],"recommend":1}
{"task":"POS-S018","author":"工程","kind":"待人決定","text":"現有角色只有 manager／cashier，尚無日結權限或班次歸屬規則。請確認查看與執行日結的權限，此部分停止實作。","evidence":["file:backend/src/models/user.rs","file:backend/src/http/handlers/pos_sessions.rs"],"options":[{"label":"收銀員限自己班次，店長可操作全部","why":"支援收銀員自行交班，但需建立班次歸屬檢查"},{"label":"僅店長可查看與執行日結","why":"集中控管，但收銀員交班必須等待店長"}]}
{"task":"POS-S018","author":"工程","kind":"待人決定","text":"請確認應有現金公式與差額處理，不自行寫死門檻、時間或核准規則。退款、提領與補入目前也無後端來源，此部分停止實作。","options":[{"label":"期初備用金加本班現金交易淨額，非零差額必填原因，無禁止門檻","why":"可形成最小對帳流程；須明確確認現金進出及退款是否排除本期"},{"label":"先補充現金進出、退款與差額核准規則","why":"避免應有現金漏算，但需本人提供規則後才能設計契約"}],"recommend":1}
{"task":"POS-S018","author":"工程","kind":"疑慮","text":"環境找不到 cargo／rustc，版本文件定位腳本與後端測試均無法啟動。尚未驗證任何日結功能，未修改實作、migration 或 OpenAPI。","evidence":["file:docs/ai/POS-S018.md"]}
{"task":"POS-S018","author":"工程","kind":"證據","text":"兩項工程規範一致性檢查退出碼均為 0；只代表文件規範檢查，不代表日結功能完成。","evidence":["file:docs/ai/POS-S018.md"]}
```

## API 與變更

- 本輪僅新增本任務紀錄及更新 `docs/progress.md`。
- API 清單：尚未新增或修改，等待上述本人確認。
- 未新增依賴、未修改既有測試判定、前端或部署設定。

## 驗證

| 指令 | 結果 |
| --- | --- |
| `node scripts/check-standard.mjs` | 通過，退出碼 0；工程規範引用 0.2.1 一致 |
| `node workspace-packages/engineering-standard/scripts/check.mjs` | 通過，退出碼 0；內容與格式檢查通過 |
| `cd backend && cargo test --offline --locked` | 未執行：退出碼 127，`cargo: command not found`，未啟動測試 |
| `cd backend && sh .agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` | 未能定位版本文件：rustc 與 cargo 均不存在 |
| `cargo fmt --check`、`cargo clippy --all-targets --offline --locked -- -D warnings` | 未執行：同環境缺少 Rust 工具鏈 |

未修改前端，未執行前端建置及瀏覽器測試。日結正常、驗證錯誤、權限、整數邊界、重複送出及鎖定後新增／修改拒絕測試均尚未實作或執行，不列為通過。

## 後續交接

本人確認上述選項後，再讀鎖定框架相關指南與共用設計規範，沿用既有 Session／CSRF／錯誤格式，設計 migration、API 與契約測試。重複送出與交易／日結競態必須在資料庫交易中驗證，避免先檢查再寫入的鎖定漏洞。

Portal 全域進度位於本工作樹可寫範圍外，本輪未修改；請派工者同步 POS-S018「受阻」及本紀錄連結，不標為完成。
