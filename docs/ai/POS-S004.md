# POS-S004：本機收銀員登入

狀態：開發中；分支 feat/POS-S004-local-login。不得合併或發布。

## 決策與契約

沿用 Laravel Rust v0.2.0 session guard、bcrypt、資料庫 session 及 CSRF 中介層。帳號存於既有 email 欄位，可為使用者名稱或 email，統一去除前後空白及轉小寫；角色為 manager（店長）、cashier（收銀員）。新增角色欄位預設 cashier，舊帳號不自動取得店長權限。

開班需連上本機後端登入一次，HttpOnly session Cookie 由框架管理，不提供 remember me。已開啟畫面離線期間可繼續 POS-S003 本機結帳；重新整理、重新開啟必須重新連線驗證。店長備份與還原每次都要連線授權；登出失敗時立即本機鎖定，後端 Cookie 撤銷需恢復連線再登出。這不是防止裝置擁有者直接讀取 IndexedDB 的安全邊界，也不是離線冷啟動方案。

GET /pos-session（公開）取得目前使用者或 null，同時建立 CSRF Cookie；POST /pos-session 使用 email、password 登入，成功 200、錯誤 422、每 IP 每分鐘最多五次請求後 429；DELETE /pos-session 登出並撤銷 session；GET /pos-manager 要求登入及 manager 角色，未登入 JSON 401、權限不足 403。GET /pos-protected 提供瀏覽器未登入導向 /login 的驗證入口；/login 導向前端登入頁。

CLI users:create 互動詢問帳號、角色及兩次隱藏密碼；自動化指定 --account、--role、--password-stdin，stdin 兩行為密碼及確認。不接受命令列密碼；長度至少 12 字元且最多 72 bytes（bcrypt 上限），重複帳號失敗。沒有預設帳密。

## 模組邊界

帳號、密碼、session 與權限由 backend 擁有；desktop 只保留本次頁面的使用者狀態，交易仍由 POS-S003 IndexedDB 模組擁有。登入不改寫交易、備份格式或同步狀態。備份與還原為店長權限；目前沒有新增設定頁。

## 實作與實際驗證（2026-12-07）

新增 CLI、角色前向 Migration、session 路由、Vue 登入／登出、同源 CSRF 請求及店長備份／還原權限查核；啟動腳本固定資料庫 session／cache。原交易、保存及備份規則模組未修改，既有瀏覽器回歸斷言保留，只增加測試店長登入前置。

新增 17 項測試：後端 12 項（建立帳號、太短、確認不一致、重複、成功登入、錯誤／未知帳號通用錯誤、未登入阻擋、角色拒絕與允許、登出撤銷舊 Cookie、限流及時間恢復、角色／bcrypt 邊界、stdin 兩行與 CRLF、CSRF；其中成功登入合併在建立帳號案例）；前端 5 項（同源 Cookie／CSRF 輪替及 401／422／403／429）。後端案例數為 12，涵蓋多個條件，不以條件數重複計算。

本輪收尾實際執行結果（2026-12-07）：

| 指令 | 實際結果 |
| --- | --- |
| `cargo fmt --manifest-path backend/Cargo.toml` | 完成格式化，只影響本任務 Rust 程式與測試 |
| `cargo fmt --manifest-path backend/Cargo.toml --check` | 通過 |
| `cargo clippy --manifest-path backend/Cargo.toml --all-targets --offline --locked -- -D warnings` | 通過；移除 create_user 未使用的 prelude import，未擴大修改框架骨架 |
| `cargo test --manifest-path backend/Cargo.toml --offline --locked` | 通過，15 項：登入 12、API 版本 1、路由契約 1、首頁 1；文件測試 0 項 |
| `npm --prefix desktop test` | 12 項通過，包含原有 7 項及登入 5 項 |
| `npm --prefix desktop run build` | Vue TypeScript 檢查及 Vite 正式建置通過 |
| `node scripts/check-standard.mjs` | 0.2.1 引用一致；不代表完整架構或 OpenAPI 語意驗證 |
| `node workspace-packages/engineering-standard/scripts/check.mjs` | 規範內容及格式檢查通過 |
| `git diff --check` | 通過 |

以上 Rust 指令在 Repo 根目錄執行，使用 `--manifest-path backend/Cargo.toml`，等同在 backend 執行對應指令。每次 shell 均依派工設定 RUSTUP_HOME、CARGO_HOME、PATH、CARGO_BUILD_BUILD_DIR 與 CARGO_TARGET_DIR；所有 Cargo 編譯與測試均加 `--offline --locked`，未連網或安裝套件。先前離線來源不完整及缺少 rustfmt 的限制已不再阻擋本輪檢查；本輪以實際測試編譯與 Clippy 結果取代舊的「cargo 編譯受阻」結論，不沿用他人執行的 build 結果。

前輪曾記錄 Python、腳本語法檢查，以及 backend 原骨架前端缺 tsc／vp、瀏覽器測試缺 playwright 等結果；本輪沒有重跑這些指令，不將歷史結果列為本輪通過項目。人工實機驗收尚未執行。

## OpenAPI 與雙向路由契約測試

新增 `docs/api/openapi.json`（OpenAPI 3.1.0），涵蓋 GET／POST／DELETE `/pos-session`、GET `/pos-manager`、GET `/api/version`。規格描述 Session Cookie、加密 XSRF Cookie 與標頭、來源檢查、Token 輪替、各操作認證需求、請求／回應 schema 與實際適用的 401／403／419／422／429 錯誤；不將不適用的錯誤碼假列為各端點都會產生。

已查閱鎖定的 laravel-rust 0.2.0 文件及實作：`docs/routing.md`、`docs/csrf.md`、`docs/session.md`、`docs/testing.md`、`docs/errors.md`，以及 `Application::routes()`、`RouteList`、`RouteInfo`、`PreventRequestForgery` 和 Session 設定。Cookie 名稱預設由 APP_NAME 衍生，範例環境為 `pocketpos_session`，可由 SESSION_COOKIE 覆寫。`X-XSRF-TOKEN` 使用 URL 解碼後的加密 Cookie 值，框架解密後比對；`X-CSRF-TOKEN` 與 `_token` 接收原始 Token。`Sec-Fetch-Site: same-origin` 可通過來源檢查，其餘寫入請求須通過 Token 驗證。

`backend/tests/api_contract.rs` 直接讀取框架實際註冊的 `Application::routes().iter()`，與 `route:list` 使用同一集合，不解析路由原始碼、不手寫預期 JSON API 清單。僅逐一排除已核對的網頁／導向、HTML 健康頁與框架協定／fallback；完整名單記錄在規格 `x-route-contract-filter`。其餘路由全部納入，包括 `/api` 前綴以外的 JSON API。統一參數表示與方法大小寫，只忽略 GET 自動產生的 HEAD，明確註冊的 OPTIONS 與獨立 HEAD 保留；規格只取 HTTP 方法鍵。任一方向有差異即列出清單並失敗，也驗證 JSON 可解析、版本以 `3.1.` 開頭及 paths 為物件。

初次全套測試在契約測試失敗，指出漏列 GET `/_workflow/resume`；調整時另一次指出 POST 同一路由。核對框架 `workflow/url.rs` 確認該協定同時註冊 GET／POST，完整補上排除規則後，全套重跑 15 項通過。這些失敗是篩選規則開發過程，沒有跳過契約測試。

`engineering-standard.lock.json` 頂層已加入 `api.openapi`，README 已加入規格位置與測試指令。目前鎖定 0.2.1 的引用校驗器尚無 STD-S006 API 宣告檢查，未修改共用快照；本輪由 Rust 契約測試驗證規格與實際路由。沒有使用完整 OpenAPI 語意驗證器，不宣稱已驗證全部 OpenAPI 語意。

## 派工者技術驗收：真實後端 HTTP 實測（2026-12-07）

由派工者（Claude）在本 worktree 親自執行。後端以 `cargo run --offline --locked -- serve --host 127.0.0.1 --port 8014` 啟動，`SESSION_DRIVER=database`、`CACHE_STORE=database`，並以 `DATABASE_URL` 指向暫存目錄的獨立 SQLite 檔（不使用本專案既有資料庫，也不借用其他專案設定）。先執行 `migrate`（含角色 Migration），再以 `users:create --password-stdin` 建立 manager@test.com 與 Cashier@Test.com 兩個臨時帳號；密碼為隨機產生、只放在暫存檔，未進 Repo。以 curl 模擬同源前端（帶 XSRF Cookie 與 `X-XSRF-TOKEN`）實測：

| 項目 | 實際結果 |
| --- | --- |
| CLI 建立帳號（實際程序 stdin 兩行） | 成功；帳號自動轉小寫，密碼以 bcrypt 儲存 |
| CLI 重複帳號／密碼太短／角色錯誤 | 分別顯示「帳號已存在」「密碼至少 12 字元且最多 72 bytes」「角色必須是 manager 或 cashier」，重複帳號結束碼 1 |
| 未登入 GET /pos-session | 200 `{"user":null}`，同時發出 XSRF Cookie |
| 未登入 GET /pos-manager | 401 |
| GET /pos-protected | 302 導向 /login，/login 再 302 導向 http://127.0.0.1:1423/login |
| 未帶 CSRF 登入 | 419 |
| 店長登入（帳號含大寫及前後空白） | 200；Session ID 輪替；session Cookie 為 HttpOnly；回應不含密碼雜湊 |
| 店長 GET /pos-manager | 200 `{"allowed":true}` |
| 登出 DELETE /pos-session | 200；之後 /pos-manager 為 401；複製登出前的舊 Cookie 再請求仍為 401 |
| 收銀員登入後 GET /pos-manager | 403 |
| 錯誤密碼／不存在帳號 | 皆 422，錯誤訊息完全相同 |
| 同 IP 連續登入 | 第 6 次起 429；等待 61 秒後可正常登入 |

未執行：真實瀏覽器回歸（`npm --prefix desktop run test:local` 需要的 playwright 模組未安裝，依規定不安裝）、Vue 畫面上的結帳／備份／還原人工操作、離線情境、Tauri 原生封裝。

## 待人工驗收

依根 README 建立自選店長／收銀員帳密並以 `sh scripts/start-local.sh` 啟動，在瀏覽器確認登入頁、結帳、交易保存、店長備份／還原、收銀員看不到備份還原、登出及離線行為。後端 HTTP 行為已由上表實測，瀏覽器操作與畫面仍需人工確認。

仍維持開發中、待審查，不宣稱完整 MVP 或 Tauri 原生封裝已完成。Portal 全域進度由派工者另行更新。
