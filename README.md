# PocketPOS 使用說明

PocketPOS 是一套給小型門市店長與收銀員使用的收銀網頁，目前在「自己電腦本機」執行與示範。
它的特色是：登入並打開收銀畫面後，就算網路斷了，也能繼續用現金結帳。

它可以幫你：

- 點選商品、調整數量，輸入客人付的現金後自動算出找零。
- 用名稱搜尋商品，或依咖啡、茶飲、輕食、甜點分類挑選。
- 把每筆交易存在這台裝置的瀏覽器裡，重新整理後還找得到。
- 讓店長下載交易備份檔，並在別的瀏覽器或裝置還原。
- 區分店長與收銀員：只有店長能做備份與還原。

> **重要原則：** PocketPOS 目前是作品與練習專案，**還沒有用在真正的門市營運**。
> 交易只存在你正在使用的瀏覽器裡，**不會**自動上傳到伺服器；清除瀏覽器資料就會刪掉紀錄，請記得先備份。
> 它**不會**處理信用卡等金流，也**不會**開立發票；商品是示範資料。本機沒有預設帳號密碼；公開示範站會提供共用的示範帳號（見下方「公開示範模式」）。

---

## 為什麼做這個

想像一家小咖啡店在尖峰時段突然斷網。
如果每一筆結帳都要等網路回應，收銀就會卡住，客人只能排隊等。
PocketPOS 練習的是「先把交易存在本機」：已打開的收銀畫面在斷線時仍可結帳。
另外加上備份還原與店長權限，處理「資料不能弄丟」和「誰可以做什麼」這兩件日常需求。

## 畫面

![收銀畫面](docs/images/checkout.png)
![交易紀錄](docs/images/receipts.png)

---

## 一、第一次啟動要怎麼設定？

開始前，請先確認電腦已經裝好：

| 工具 | 用途 |
| --- | --- |
| Node.js 22.18 以上與 npm | 安裝並啟動收銀畫面（前端，也就是你在瀏覽器看到的部分） |
| Rust 與 Cargo | 編譯並啟動後端（負責登入與權限驗證的服務）；自動檢查使用 Rust 1.100.1 |
| Git | 取得與管理程式碼 |

以下指令都在 PocketPOS 資料夾（Repo 根目錄，也就是專案程式資料夾的最上層）執行。

### 1. 建立設定檔並安裝前端套件

```sh
cp .env.example .env
cp backend/.env.example backend/.env
npm --prefix desktop ci
```

看到 `added ... packages` 而且沒有出現 `npm ERR!`，就代表安裝成功。

### 2. 下載後端套件、產生密鑰、建立資料表

```sh
(cd backend && cargo fetch --locked)
mkdir -p backend/storage/app
(cd backend && cargo run --offline --locked -- key:generate)
(cd backend && cargo run --offline --locked -- migrate)
```

- `cargo fetch` 會先把後端需要的套件下載好；指令結束時沒有錯誤訊息就代表成功。
- `key:generate` 會產生加密用的密鑰（APP_KEY），看到 `Application key set.` 就代表成功。
- `migrate` 會建立資料表（Migration，用程式建立或調整資料庫結構）。第一次執行看到 `4 migrations ran.` 就代表成功；之後再執行會顯示 `No pending migrations found.`，表示已經是最新。

第一次編譯 Rust 會比較久，請耐心等候。

### 3. 建立你自己的登入帳號

```sh
(cd backend && cargo run --offline --locked -- users:create)
```

依畫面提示輸入：

1. 帳號（email 或使用者名稱）。
2. 角色：`manager`（店長）或 `cashier`（收銀員）。
3. 兩次密碼：至少 12 個字元、最多 72 bytes，輸入時畫面不會顯示。

看到 `帳號已建立。` 就代表成功。想同時試兩種角色，就再執行一次，建立另一個帳號。
**千萬不要把密碼交給 AI Agent（會自己寫程式的 AI 助手），也不要把 `.env` 推上 Git。**

### 4. 同時啟動前端與後端

```sh
sh scripts/start-local.sh
```

看到下面兩段訊息，就代表兩邊都啟動了：

- 後端：``Server running at `http://127.0.0.1:8131`. Press Ctrl+C to stop.``
- 前端：`Local:   http://127.0.0.1:8130/`

打開瀏覽器連到 <http://127.0.0.1:8130/login>，會看到「收銀員登入」頁。要停止時，在終端機按 `Ctrl+C`。

### 本機設定（埠號與環境變數）

- **埠號**是網址冒號後面的數字。預設收銀畫面用 `8130`、後端用 `8131`，兩者不能相同。
- 要換埠號，改根目錄 `.env` 的 `APP_PORT`（收銀畫面）和 `API_PORT`（後端）。終端機裡設定的同名環境變數會優先。
- 請只用這兩個設定改埠號，不要另外對前端加 `--port`；前端設定成「埠號被佔用就直接失敗」，避免悄悄換到別的埠。
- **換埠號等於換了網址，瀏覽器會把它當成另一個網站，看不到原本的交易紀錄。** 換之前請先由店長下載備份。
- 後端的資料庫位置與密鑰放在 `backend/.env`。
- 只想啟動其中一邊：前端用 `npm --prefix desktop run dev -- --host 127.0.0.1`，後端用 `node scripts/local-run.mjs backend`。
- 後端在非正式環境（不是 production）會提供 API 文件頁：<http://127.0.0.1:8131/docs>。正式環境不提供，會回應 404（找不到頁面）。

---

## 二、日常怎麼操作？（常見情境）

### 1. 登入與登出

開班前請先連上網路，用已建立的帳號登入。登入後右上角會顯示你的名稱與角色（店長或收銀員）。

- 帳號不存在或密碼錯誤，畫面都只顯示同一句通用錯誤，不會透露是哪一個錯。
- **會被擋下的情況：** 同一台電腦一分鐘內嘗試登入超過 5 次，會顯示「嘗試過於頻繁，請稍後再試。」
- 後端沒有啟動時，打開網頁會顯示「請先啟動本機後端以驗證登入。」

按左側「登出」會先清掉畫面上的使用者與帳單，把畫面鎖住。
如果當下斷網、後端登出沒成功，畫面會提醒你；恢復連線後，在登入頁按「撤銷後端登入」補做即可。

### 2. 幫客人結帳

1. 在「收銀」頁點選商品，可以搜尋名稱或切換分類；同一商品最多 99 份。
2. 在右側帳單輸入客人付的現金，或按「剛好」「$100」「$500」「$1000」快速填入。系統會即時算出找零；金額不足時顯示「待輸入足額現金」。
3. 按「收款」後，交易先存進這台裝置，存好之後才清空帳單，並顯示「交易已儲存在此裝置，找零 ○○。」

**會被擋下的情況：**

- 帳單是空的：「收款」按鈕無法按。
- 輸入的不是整數：「請輸入整數實收金額。」
- 現金不夠：「實收金額須為足額的整數新臺幣。」
- 瀏覽器存檔失敗時，帳單會保留，不會讓交易「看起來結好了其實沒存」。

手機畫面上，帳單會收在下方摘要，點「查看帳單」再打開。

### 3. 網路斷線時繼續收銀

右上角會顯示「● 連線中」或「○ 離線中」。

- 已登入、已打開的收銀畫面，斷線時仍可結帳。
- **注意：** 斷線時不要重新整理。重新整理需要連線向後端確認登入，斷線時會無法進入。
- 備份與還原也需要連線，因為每次都要確認你是店長。

### 4. 查看交易紀錄

點左側「交易紀錄」，可以看到這台裝置上的交易，每筆都標示「僅本機保存」。
紀錄只屬於「這個瀏覽器＋這個網址」；換瀏覽器、換埠號或清除網站資料，都看不到原本的紀錄。

### 5. 店長備份與還原交易

只有店長的左側選單會出現「備份還原」。

- **下載交易備份：** 產生一個 JSON 檔（一種純文字資料格式）。下載不代表已經上傳到伺服器。
- **還原交易備份：** 選擇備份檔後匯入。完全相同的交易會自動略過，不會重複。

**會被擋下的情況：**

- 不是店長：「權限不足，僅店長可操作。」
- 檔案超過 5 MiB、超過 10,000 筆，或不是 PocketPOS 的備份格式。
- 同一個交易編號、內容卻不一樣：整批還原取消，原本的紀錄完全不變。

---

## 三、目前狀態與限制

- 目前只在本機示範，尚未正式上線、也還沒用在門市營運，還不是完整版。
- 收銀介面已由本人親自操作驗收。
- 離線只適用於「已登入、已打開」的畫面；還不支援斷網時直接打開網頁（離線冷啟動）。
- 交易不會同步到後端；換瀏覽器或清除網站資料前，請先備份。
- 權限控管只在網頁上有效；能直接操作這台裝置瀏覽器資料的人，仍然可以讀取本機交易。
- 退款、正式金流、發票都還沒做；商品是示範資料。
- 桌面應用程式（Tauri，把網頁包成電腦程式的工具）只有骨架，打包與安裝檔還沒驗證。
- 正式上線用的容器（Docker，把程式和執行環境打包在一起的工具）設定已完成，並在本機實測；還沒有真正部署，也還沒透過正式 HTTPS 網址用瀏覽器完整驗證。做法見[正式環境容器部署說明](docs/deployment/docker.md)。
- 商品照片的來源與授權見[商品照片授權紀錄](docs/photo-credits.md)；進度見[專案進度](docs/progress.md)。

---

### 公開示範模式（示範站使用）

示範站上的訪客不用自己建帳號：登入頁會列出「店長」與「收銀員」兩個示範帳號，點一下就帶入帳號密碼。示範模式預設關閉，只在主機的 `deploy/.env` 設定 `POCKETPOS_DEMO_MODE=true` 與至少 12 字元的 `POCKETPOS_DEMO_PASSWORD` 時才會開啟。

- **資料重置**：主機排程每小時執行一次 `pocketpos demo:reset`，刪除所有帳號與登入狀態，重建兩個示範帳號。交易紀錄存在訪客自己的瀏覽器，不會被別的訪客看到，也不需要伺服器重置。
- **防止大量嘗試登入**：同一個訪客每分鐘最多嘗試登入 5 次。主機前面有 Cloudflare 與 Caddy 兩層轉送，要設定 `TRUSTED_PROXIES` 與 `CADDY_TRUSTED_PROXIES`，限流才會以真實訪客 IP 計算，而不是所有人共用同一個代理位址。
- **部署**：主機上的設定檔放在 Infrastructure（`deploy/server/pocketpos/`）。之後的版本由 GitHub Actions 手動觸發部署（Run workflow 選 dev）。

## 四、給開發者：技術組成與設計重點

### 技術組成

| 用途 | 使用技術 |
| --- | --- |
| 後端（登入、權限） | Rust、Laravel Rust 0.2.0 |
| 後端資料庫 | SQLite，保存帳號、登入狀態（Session）等 |
| 收銀畫面 | Vue 3、TypeScript、Vite |
| 交易保存 | 瀏覽器內建資料庫 IndexedDB |
| 桌面應用程式骨架 | Tauri 2（原生打包待驗證） |
| 正式環境容器 | Docker 多階段建置、Caddy（轉送網址請求的網頁伺服器） |
| 測試 | Rust 測試、Node.js 內建測試工具、Playwright（自動操作瀏覽器的測試工具） |
| 自動檢查 | GitHub Actions：後端測試與建置、前端測試與建置、共用工程規範檢查 |

### 設計重點

| 要解決的問題 | 做法 | 相關檔案 |
| --- | --- | --- |
| 斷網時交易不能遺失 | 交易寫進 IndexedDB 成功後才清空帳單；存檔失敗就保留輸入 | [`receipts.ts`](desktop/src/receipts.ts)、[`App.vue`](desktop/src/App.vue) |
| 金額計算不能有誤差 | 全部用整數新臺幣計算總額、實收與找零，拒絕不合理的數量與金額 | [`checkout.ts`](desktop/src/checkout.ts) |
| 還原時不能只還原一半 | 用 IndexedDB 交易（transaction，全部成功或全部取消）一次寫入；相同略過、衝突整批取消 | [`backups.ts`](desktop/src/backups.ts)、[`receipts.ts`](desktop/src/receipts.ts) |
| 離線登出也要馬上鎖住畫面 | 先清除畫面上的使用者與帳單，再嘗試後端登出；失敗時提示補做 | [`App.vue`](desktop/src/App.vue) |
| 只有店長能備份還原 | 用框架的 Session 驗證登入；備份還原前向後端確認店長角色；登入每分鐘限 5 次；請求帶 CSRF 權杖（防止別的網站冒用你的登入狀態） | [`pos_sessions.rs`](backend/src/http/handlers/pos_sessions.rs)、[`web.rs`](backend/src/routes/web.rs)、[`session.ts`](desktop/src/session.ts) |
| API 文件和實際程式可能對不上 | 測試會把 OpenAPI 規格（描述 API 的標準格式）和框架實際路由雙向比對 | [`openapi.json`](docs/api/openapi.json)、[`api_contract.rs`](backend/tests/api_contract.rs) |
| 上線時前後端網址要一致 | Caddy 讓收銀畫面和後端共用同一個網址（同源），不用放寬跨網站存取（CORS）；正式環境關閉 API 文件頁 | `Dockerfile`、[`Caddyfile`](deploy/Caddyfile)、[`compose.yaml`](deploy/compose.yaml) |
| 埠號散落各處難以修改 | 預設埠號集中在一個檔案，啟動腳本、前端代理與測試都從這裡推算 | [`local-ports.json`](scripts/local-ports.json)、[`local-config.mjs`](scripts/local-config.mjs) |

---

## 五、驗證與測試

### 1. 一般開發檢查

| 指令 | 檢查什麼 |
| --- | --- |
| `npm --prefix desktop test` | 結帳金額、備份格式、登入請求、商品資料、埠號設定等前端規則 |
| `npm --prefix desktop run build` | 前端型別檢查與正式建置 |
| `(cd backend && cargo test --offline --locked)` | 後端登入、權限、API 規格比對 |
| `(cd backend && cargo fmt --check)` | 後端程式格式是否一致 |
| `(cd backend && cargo clippy --all-targets --offline --locked -- -D warnings)` | 後端常見錯誤與寫法問題（靜態分析） |
| `node scripts/check-standard.mjs` | 共用工程規範是否為正確版本 |
| `node workspace-packages/engineering-standard/scripts/check.mjs` | 共用工程規範的內容與格式 |

後端檢查需要先完成「一、第一次啟動」的套件下載。
最後兩項只檢查規範文件是否一致，不代表已通過所有架構或安全檢查。

### 2. 瀏覽器自動化測試

這套測試會用真實瀏覽器，在桌機與手機尺寸各跑一次結帳與備份流程。前置條件：

1. 先用 `sh scripts/start-local.sh` 啟動前後端（測試腳本不會自己啟動）。
2. 先建立一個測試用的店長帳號。
3. 用環境變數提供帳號與密碼：`POS_TEST_ACCOUNT`、`POS_TEST_PASSWORD`（不要寫進檔案）。
4. 準備好 Playwright 與 Chromium 瀏覽器。

```sh
npm --prefix desktop run test:local
```

如果找不到 Playwright，可以用 `PLAYWRIGHT_MODULE` 指定位置；瀏覽器存放位置可用 `PLAYWRIGHT_BROWSERS_PATH` 指定。
結果截圖放在 `desktop/test-results/local-checkout`。操作細節見[桌面前端說明](desktop/README.md)。

### 3. 正式環境容器驗證

建置映像、啟動容器、資料庫備份與還原的步驟和前置條件，請看[正式環境容器部署說明](docs/deployment/docker.md)。
那裡的檢查只代表容器可以運作，不等於已經核准上線。

---

## 六、開發方式與詳細紀錄

本專案由 AI Agent 協作開發，每次修改都經過本人檢查程式與測試結果後才合併。

- 先前版本的 README 原文、埠號與人工驗收細節：[開發紀錄](docs/development-log.md)
- 每項任務的交接紀錄：[docs/ai/](docs/ai/)
- 框架選擇與驗證：[框架初始化決策](docs/adr/framework-initialization.md)
