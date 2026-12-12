# PocketPOS

給小型門市店長與收銀員使用的離線收銀作品，可在已登入、已開啟的畫面完成現金結帳，並將交易保存在瀏覽器本機。

## 為什麼做這個

門市結帳若每筆交易都必須等待網路回應，斷線時就可能中斷收銀。本專案練習將交易先存於本機，讓已開啟的收銀畫面在斷線時仍能使用。同時提供備份還原與店長權限，處理資料保存及日常操作分工的需求。目前以本機示範與驗證為主，尚未用於正式營運。

## 主要功能

- 觸控收銀：點選商品、調整數量，輸入現金實收後計算找零。
- 商品搜尋與分類：依名稱或咖啡、茶飲、輕食、甜點分類選取示範商品。
- 離線結帳：已登入且已載入的畫面，可在斷線時繼續保存交易。
- 本機交易紀錄：使用 IndexedDB 保存交易，重新整理並通過登入驗證後可查看紀錄。
- 備份與還原：店長可匯出 JSON 備份，在其他瀏覽器或裝置還原；操作時需連線驗權。
- 角色權限：區分店長與收銀員，備份還原限店長使用。
- 多尺寸介面：提供桌機、平板與手機版面，以及淺色、深色主題。

## 技術棧

- 語言：Rust、TypeScript。
- 後端框架：Laravel Rust 0.2.0。
- 資料庫：SQLite 保存後端帳號與 Session 等資料；IndexedDB 保存瀏覽器交易。
- 前端：Vue 3、Vite；另有 Tauri 2 桌面骨架，原生封裝尚待驗證。
- 測試：Rust 測試、Node.js test runner、Playwright 瀏覽器回歸腳本。
- CI：GitHub Actions 執行後端測試與建置、前端測試與建置、共用工程規範一致性檢查。

## 技術亮點

- **IndexedDB 離線保存**：交易在本機寫入完成後才清空帳單，儲存失敗時保留輸入，避免交易未存就結束結帳。（`desktop/src/receipts.ts`、`desktop/src/App.vue`）
- **整數金額與交易驗證**：以整數新臺幣計算總額、實收與找零，拒絕非法數量、金額及不一致的交易資料。（`desktop/src/checkout.ts`）
- **原子化備份還原**：相同交易略過，編號相同但內容不同則整批取消；利用 IndexedDB transaction 避免部分還原。（`desktop/src/backups.ts`、`desktop/src/receipts.ts`）
- **離線登出先鎖定介面**：先清除畫面中的使用者與帳單；後端登出失敗時提示恢復連線後手動撤銷 Session。（`desktop/src/App.vue`）
- **Session 登入與角色驗權**：使用框架 Session 驗證登入，備份還原前向後端確認店長角色；登入路由限制每分鐘五次請求，前端帶入 CSRF 權杖。（`backend/src/http/handlers/pos_sessions.rs`、`backend/src/routes/web.rs`、`desktop/src/session.ts`）
- **OpenAPI 路由契約測試**：將規格與框架實際路由雙向比對，協助發現新增端點漏寫文件或規格與實作不符。（`docs/api/openapi.json`、`backend/tests/api_contract.rs`）

## 畫面

![收銀畫面](docs/images/checkout.png)
![交易紀錄](docs/images/receipts.png)

## 本機啟動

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

只啟動前端可用 `npm --prefix desktop run dev -- --host 127.0.0.1`；只啟動後端用 `node scripts/local-run.mjs backend`。原生開發與建置入口為 `npm --prefix desktop run tauri dev`、`npm --prefix desktop run tauri build`，尚待原生驗證。完整埠號與人工驗收細節見[開發操作紀錄](docs/development-log.md)。

## 正式環境容器

Docker 多階段建置、Caddy 同源入口、Cloudflare Tunnel、SQLite 備份及沙箱外驗證步驟見[正式環境容器部署說明](docs/deployment/docker.md)。目前設定尚待實際容器建置與 HTTPS 驗證，未部署。

## 測試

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

若 Playwright 無法直接解析，須設定 `PLAYWRIGHT_MODULE`；瀏覽器快取可用 `PLAYWRIGHT_BROWSERS_PATH` 指定。腳本不會自行啟動服務。操作細節見[桌面前端說明](desktop/README.md)。

文件／規範引用檢查：

```sh
node scripts/check-standard.mjs
node workspace-packages/engineering-standard/scripts/check.mjs
```

這兩項只檢查規範一致性，不代表已通過全部架構、靜態分析或 API 語意驗證。

## 專案狀態與限制

- 目前為本機作品，尚未正式部署或用於門市營運，也未完成完整 MVP 驗收。
- 離線功能限已登入且已載入的畫面；尚無 Service Worker，重新整理需連線驗證，不支援離線冷啟動。
- 交易僅存在目前瀏覽器與來源網址，不會自動同步至後端；切換瀏覽器或埠號不共用資料，清除網站資料會刪除紀錄，請先備份。
- 店長備份還原每次需連線驗權；網頁角色權限無法隔離可直接存取 IndexedDB 的裝置擁有者。
- 商品為示範資料；尚未整合退款、正式金流、發票、後端交易同步或 Tauri 原生 SQLite。
- 原生封裝與安裝檔仍待完成，收銀介面已由本人人工驗收；驗證歷史與待辦見[專案進度](docs/progress.md)及[開發操作紀錄](docs/development-log.md)。
- 商品照片來源與授權見[商品照片授權紀錄](docs/photo-credits.md)。

## 開發方式

本專案以 AI Agent 協作開發，每次變更由本人審查程式碼與測試結果後才合併；詳細任務紀錄見 [`docs/ai/`](docs/ai/)，原 README 的操作與驗收原文保留於[開發操作紀錄](docs/development-log.md)。
