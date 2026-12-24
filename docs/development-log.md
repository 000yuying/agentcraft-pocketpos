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


## POS-S007 版 README 原文（POS-S009 改寫前保留）

以下為 POS-S009 改寫前的 README 全文，標題各降兩級、相對連結改為以 docs/ 為基準，其餘文字未變更。

### PocketPOS

給小型門市店長與收銀員使用的離線收銀作品，可在已登入、已開啟的畫面完成現金結帳，並將交易保存在瀏覽器本機。

#### 為什麼做這個

門市結帳若每筆交易都必須等待網路回應，斷線時就可能中斷收銀。本專案練習將交易先存於本機，讓已開啟的收銀畫面在斷線時仍能使用。同時提供備份還原與店長權限，處理資料保存及日常操作分工的需求。目前以本機示範與驗證為主，尚未用於正式營運。

#### 主要功能

- 觸控收銀：點選商品、調整數量，輸入現金實收後計算找零。
- 商品搜尋與分類：依名稱或咖啡、茶飲、輕食、甜點分類選取示範商品。
- 離線結帳：已登入且已載入的畫面，可在斷線時繼續保存交易。
- 本機交易紀錄：使用 IndexedDB 保存交易，重新整理並通過登入驗證後可查看紀錄。
- 備份與還原：店長可匯出 JSON 備份，在其他瀏覽器或裝置還原；操作時需連線驗權。
- 角色權限：區分店長與收銀員，備份還原限店長使用。
- 多尺寸介面：提供桌機、平板與手機版面，以及淺色、深色主題。

#### 技術棧

- 語言：Rust、TypeScript。
- 後端框架：Laravel Rust 0.2.0。
- 資料庫：SQLite 保存後端帳號與 Session 等資料；IndexedDB 保存瀏覽器交易。
- 前端：Vue 3、Vite；另有 Tauri 2 桌面骨架，原生封裝尚待驗證。
- 測試：Rust 測試、Node.js test runner、Playwright 瀏覽器回歸腳本。
- CI：GitHub Actions 執行後端測試與建置、前端測試與建置、共用工程規範一致性檢查。

#### 技術亮點

- **IndexedDB 離線保存**：交易在本機寫入完成後才清空帳單，儲存失敗時保留輸入，避免交易未存就結束結帳。（`desktop/src/receipts.ts`、`desktop/src/App.vue`）
- **整數金額與交易驗證**：以整數新臺幣計算總額、實收與找零，拒絕非法數量、金額及不一致的交易資料。（`desktop/src/checkout.ts`）
- **原子化備份還原**：相同交易略過，編號相同但內容不同則整批取消；利用 IndexedDB transaction 避免部分還原。（`desktop/src/backups.ts`、`desktop/src/receipts.ts`）
- **離線登出先鎖定介面**：先清除畫面中的使用者與帳單；後端登出失敗時提示恢復連線後手動撤銷 Session。（`desktop/src/App.vue`）
- **Session 登入與角色驗權**：使用框架 Session 驗證登入，備份還原前向後端確認店長角色；登入路由限制每分鐘五次請求，前端帶入 CSRF 權杖。（`backend/src/http/handlers/pos_sessions.rs`、`backend/src/routes/web.rs`、`desktop/src/session.ts`）
- **OpenAPI 路由契約測試**：將規格與框架實際路由雙向比對，協助發現新增端點漏寫文件或規格與實作不符。（`docs/api/openapi.json`、`backend/tests/api_contract.rs`）

#### 畫面

![收銀畫面](images/checkout.png)
![交易紀錄](images/receipts.png)

#### 本機啟動

需要 Node.js 22.18 以上與 Rust／Cargo；既有 CI 使用 Rust 1.100.1。以下指令從 Repo 根目錄執行。

1. 複製環境範例並安裝前端依賴：

   ```sh
   cp .env.example .env
   cp backend/.env.example backend/.env
   npm --prefix desktop ci
   ```

2. 準備後端相依、產生密鑰、建立資料表與自選帳號：

   ```sh
   (cd backend && cargo fetch --locked)
   mkdir -p backend/storage/app
   (cd backend && cargo run --offline --locked -- key:generate)
   (cd backend && cargo run --offline --locked -- migrate)
   (cd backend && cargo run --offline --locked -- users:create)
   ```

   依提示輸入自選帳號、`manager`（店長）或 `cashier`（收銀員），以及兩次密碼（至少 12 字元、最多 72 bytes）。沒有預設帳密。後端保留 `SESSION_DRIVER=database`、`CACHE_STORE=database`。

3. 啟動前後端：

   ```sh
   sh scripts/start-local.sh
   ```

   前端登入頁為 <http://127.0.0.1:8130/login>，後端為 <http://127.0.0.1:8131>。非 production 環境的 API 文件為 <http://127.0.0.1:8131/docs>。

根目錄 `.env` 可設定 `APP_PORT`（預設 8130）與 `API_PORT`（預設 8131），程序環境變數優先。請透過這兩個變數調整埠號，Vite 保持 strictPort；後端資料庫與密鑰仍使用 `backend/.env`。啟動腳本採離線 Cargo 模式，首次須先取得相依套件。

只啟動前端可用 `npm --prefix desktop run dev -- --host 127.0.0.1`；只啟動後端用 `node scripts/local-run.mjs backend`。原生開發與建置入口為 `npm --prefix desktop run tauri dev`、`npm --prefix desktop run tauri build`，尚待原生驗證。完整埠號與人工驗收細節見[開發操作紀錄](development-log.md)。

#### 正式環境容器

Docker 多階段建置、Caddy 同源入口、Cloudflare Tunnel、SQLite 備份及沙箱外驗證步驟見[正式環境容器部署說明](deployment/docker.md)。目前設定尚待實際容器建置與 HTTPS 驗證，未部署。

#### 測試

前端單元測試、型別檢查與建置：

```sh
npm --prefix desktop test
npm --prefix desktop run build
```

後端測試、格式與靜態檢查（相依套件須已備妥）：

```sh
(cd backend && cargo test --offline --locked)
(cd backend && cargo fmt --check)
(cd backend && cargo clippy --all-targets --offline --locked -- -D warnings)
```

瀏覽器回歸：先啟動前後端、建立測試店長，於環境變數設定 `POS_TEST_ACCOUNT`、`POS_TEST_PASSWORD`，並準備 Playwright 與 Chromium，再執行：

```sh
npm --prefix desktop run test:local
```

若 Playwright 無法直接解析，須設定 `PLAYWRIGHT_MODULE`；瀏覽器快取可用 `PLAYWRIGHT_BROWSERS_PATH` 指定。腳本不會自行啟動服務。操作細節見[桌面前端說明](../desktop/README.md)。

文件／規範引用檢查：

```sh
node scripts/check-standard.mjs
node workspace-packages/engineering-standard/scripts/check.mjs
```

這兩項只檢查規範一致性，不代表已通過全部架構、靜態分析或 API 語意驗證。

#### 專案狀態與限制

- 目前為本機作品，尚未正式部署或用於門市營運，也未完成完整 MVP 驗收。
- 離線功能限已登入且已載入的畫面；尚無 Service Worker，重新整理需連線驗證，不支援離線冷啟動。
- 交易先存在目前瀏覽器，再自動上傳到後端（POS-S054）；「交易紀錄」頁仍只顯示本機交易，切換瀏覽器或埠號不共用資料，清除網站資料會刪除紀錄，請先備份。
- 店長備份還原每次需連線驗權；網頁角色權限無法隔離可直接存取 IndexedDB 的裝置擁有者。
- 商品為示範資料；尚未整合退款、正式金流、發票、後端交易同步或 Tauri 原生 SQLite。
- 原生封裝與安裝檔仍待完成，收銀介面已由本人人工驗收；驗證歷史與待辦見[專案進度](progress.md)及[開發操作紀錄](development-log.md)。
- 商品照片來源與授權見[商品照片授權紀錄](photo-credits.md)。

#### 開發方式

本專案以 AI Agent 協作開發，每次變更由本人審查程式碼與測試結果後才合併；詳細任務紀錄見 [`docs/ai/`](ai/)，原 README 的操作與驗收原文保留於[開發操作紀錄](development-log.md)。
