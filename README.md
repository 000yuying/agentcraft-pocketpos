# pocketpos

本專案用途與 Agent 協作開發紀錄見 docs/ai/POS-S002.md。既有私人 Repository、任務編號與 spikes 試作保留；產品尚未完成。

目前採用方向：Laravel Rust v0.2.0、Rust 1.100.1、SQLite。實際初始化位於 backend/；[決策及驗證](docs/adr/framework-initialization.md)列出成功項目與限制。舊候選說明屬歷史，已由本次人工指定取代。

操作方式見 backend/README.md；開發前先閱讀 AGENTS.md，涉及官方框架 API 時主動讀取附帶的 Agent Skills 與版本文件。

POS-S003 已新增可操作的本機結帳流程，操作及限制見 [桌面前端說明](desktop/README.md)。POS-S005 的商品圖為 Unsplash 實拍照片（本地 WebP，不連外），攝影者與授權見 [商品照片授權紀錄](docs/photo-credits.md)。瀏覽器 IndexedDB 保存與正式後端分離；本輪不是原生封裝或同步驗收完成。

## 本機埠號設定（POS-S006／STD-S008）

需要 Node.js 22.18 以上。在根目錄複製 `.env.example` 為 `.env`，修改 `APP_PORT`（預設 8130）與 `API_PORT`（預設 8131），再執行 `sh scripts/start-local.sh`。沒有根目錄環境檔仍使用預設值；Infrastructure 傳入的環境變數優先於檔案。實際環境檔均不提交。後端資料庫及密鑰仍使用 `backend/.env`。

埠號預設集中於 `scripts/local-ports.json`，範例檔列出相同值。只啟動前端用 `npm --prefix desktop run dev -- --host 127.0.0.1`；只啟動後端用 `node scripts/local-run.mjs backend`。請使用此腳本啟動後端：它明確傳入 `serve --host 127.0.0.1 --port <API_PORT>`，並將 APP_URL 設為後端網址；直接呼叫框架 serve 會採框架自己的預設。

前端保持 strictPort，請用 APP_PORT 設定埠號，避免額外傳入 Vite `--port`。Vite 同源代理依 API_PORT 指向本機後端；前端登入導向、測試 baseURL、Tauri devUrl 及 CORS 依 APP_PORT 推算。CORS 僅允許 http 的 localhost／127.0.0.1 與 APP_PORT，不使用萬用來源。舊 POS_BACKEND_ORIGIN、POS_BASE_URL 已移除，請改用 APP_PORT／API_PORT。切換埠號會改變 IndexedDB 來源，請先備份。

原生開發執行 `npm --prefix desktop run tauri dev`。啟動器使用 Tauri 官方支援的 JSON `--config` 合併 `build.devUrl`，以相同環境啟動 beforeDevCommand，不產生或提交本機覆寫檔；原生建置仍可用 `npm --prefix desktop run tauri build`。直接呼叫 tauri dev 不會套用此入口。官方說明：[CLI](https://v2.tauri.app/reference/cli/)、[設定合併](https://v2.tauri.app/develop/configuration-files/)。原生與實際預設／自訂埠啟動仍待派工者驗證。

## 本機人工驗收（POS-S004）

先使用已準備的 Rust 工具鏈設定 `CARGO_HOME`、`RUSTUP_HOME` 並將 `$CARGO_HOME/bin` 加入 PATH；不安裝新套件。首次在 `backend/` 複製 `.env.example` 為未追蹤的 `.env`，保留 `SESSION_DRIVER=database`、`CACHE_STORE=database`；`APP_URL` 由本機啟動腳本推算。在根目錄執行：

```sh
(cd backend && CARGO_TARGET_DIR="$PWD/target" cargo run --offline --locked -- key:generate)
(cd backend && CARGO_TARGET_DIR="$PWD/target" cargo run --offline --locked -- migrate)
(cd backend && CARGO_TARGET_DIR="$PWD/target" cargo run --offline --locked -- users:create)
```

建立帳號時輸入自己選擇的帳號、`manager`（店長）或 `cashier`（收銀員），再輸入兩次至少 12 字元、最多 72 bytes 的密碼；密碼不回顯，不提供預設帳密。再執行一次建立另一角色。自動化可使用 `users:create --account <測試帳號> --role cashier --password-stdin`，stdin 必須有密碼及確認兩行，切勿把密碼放在命令列或寫入檔案。

一行啟動前後端（根目錄）：

```sh
sh scripts/start-local.sh
```

登入網址：http://127.0.0.1:8130/login 。後端 HTTP 行為（登入、CSRF、角色 403、登出、限流）已由派工者實測，見 docs/ai/POS-S004.md；以下瀏覽器人工驗收尚待執行：

1. 未登入開啟收銀網址應顯示登入頁；直接開啟 http://127.0.0.1:8131/pos-protected 應導向登入。
2. 使用自行建立的店長登入，選商品、輸入現金、完成結帳；重新整理應保留交易。下載備份、重匯略過相同交易、另一瀏覽器登入店長後還原備份。
3. 登出再以收銀員登入，只可結帳，無備份／還原操作；同源請求 `/pos-manager` 應回應 403。登出後請求該端點應回應 401；舊 session Cookie 不得繼續使用。
4. 分別使用不存在帳號及錯誤密碼，皆顯示相同通用訊息；同 IP 每分鐘五次登入請求後回應 429，稍候再試。
5. 登入後用瀏覽器切離線，已開啟畫面仍可結帳；備份／還原須連上本機後端。離線重新整理會鎖定，需恢復連線驗證。離線登出只先本機鎖定，恢復連線按「撤銷後端登入」完成後端撤銷。

瀏覽器回歸測試沿用 `npm --prefix desktop run test:local`，需先啟動前後端，以環境變數 `POS_TEST_ACCOUNT`、`POS_TEST_PASSWORD` 提供已建立的測試店長（不提交值）；所有原結帳與備份斷言保留。原生 Tauri 封裝與離線冷啟動不在本次驗證範圍。


## JSON API 契約（POS-S004）

規格位於 [docs/api/openapi.json](docs/api/openapi.json)，採 OpenAPI 3.1.0，涵蓋 `/pos-session`、`/pos-manager` 與 `/api/version`。Session Cookie、CSRF、輸入／回應結構及錯誤碼以該檔為準。異動 JSON API 時須同步更新規格與契約測試。

非 production（例如 `APP_ENV=local`）啟動後，Swagger UI 網址為 http://127.0.0.1:8131/docs，規格原檔為 http://127.0.0.1:8131/docs/openapi.json。頁面與資源全部由後端本機提供，不使用 CDN 或外部規格驗證服務；`APP_ENV=production`（含未設定時的框架預設）不註冊文件及資源路由，回應 404。規格採相對伺服器路徑 `/`，可同源使用「Try it out」；登入與 CSRF 仍依既有契約處理。

設定本機既有 Rust 工具鏈及本 worktree 的建置目錄後，在 `backend/` 執行：

```sh
cargo test --offline --locked --test api_contract
cargo test --offline --locked
cargo fmt --check
cargo clippy --all-targets --offline --locked -- -D warnings
```

契約測試直接讀取框架 `Application::routes()`（與 `route:list` 相同來源），以實際路由與規格雙向比對。只逐一排除網頁／導向及框架協定端點，完整規則見規格 `x-route-contract-filter` 與 `backend/tests/api_contract.rs`；未列為排除的新增路由一律納入，避免漏掉 JSON API。框架隨 GET 產生的 HEAD 忽略，獨立 HEAD 與明確註冊 OPTIONS 保留；方法統一大寫、路徑參數統一表示。規格只取 HTTP 方法鍵。

根目錄執行 `node scripts/check-standard.mjs` 檢查規範引用一致性。目前鎖定的 0.2.1 校驗器尚未實作 STD-S006 的 `api` 宣告檢查；OpenAPI JSON、版本與實際路由由 Rust 契約測試驗證，不將引用檢查視為完整 OpenAPI 語意驗證。
