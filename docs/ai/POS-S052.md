# POS-S052 前端掛單

日期：2026-12-21。分支：`feat/POS-S052-held-orders-frontend`。待程式審查與人工驗收；未 commit、push、合併或發布。

## 核對與範圍

已讀 AGENTS、README、progress、相關前端與 IndexedDB、API 契約、UI 現況與工程架構／TypeScript／portfolio 規範。開工 Git 工作目錄乾淨，無 `.codegraph/`。未修改 backend、API、後端資料模型、部署、依賴與既有測試判定。

唯讀核對指定三份設計稿：PocketPOSCheckoutTW.dc.html:68「掛單」160×60px；POSCloseGuard.dc.html:74「掛單已處理／去結帳或取消」；POSRoles.dc.html:78 所有收銀角色可掛單與取消。本次兩種既有角色均可操作。設計稿未提供掛單清單詳細版型，僅呈現實際保存欄位，不填入設計稿範例客名、外帶編號、假金額或假員工。

## 實作

- `desktop/src/heldOrders.ts` 負責前端格式驗證、IndexedDB 寫入／讀取／取回刪除、空帳單防呆及可供交班使用的 `pendingHeldNotice(count)`。獨立本機 DB `pocketpos-held-orders`，沿用既有 IndexedDB 方式，避免變更交易資料庫版本與備份格式。僅保存掛單識別、日期及品項，不保存實收或登入資訊。
- `desktop/src/App.vue` 寫入完成才清空帳單；失敗保留輸入。清單開啟時重新讀取，讀取失敗不當成空清單。取回前阻擋非空帳單，資料驗證及刪除成功才放入帳單；再次取回已移除資料會失敗，不產生第二份帳單。取回重設實收、付款方式與舊收據。取消需確認，交易失敗保留掛單。清單與操作皆有 busy 防重複送出。
- 共用 `UiDialog`、原有淺深 tokens、44px 控制項及 160×60px 掛單按鈕；不另做手機版與交班畫面。未結掛單顯示真實筆數與「去結帳或取消」。
- 掛單不含在交易備份中；目前帳單沿用既有記憶體生命週期，取回後若未再掛單就關閉，帳單不保留。提示只代表此裝置讀取時的掛單數，未新增跨分頁即時同步。

## 文件落差

- README.md 原第 124–137 行只有結帳，未說明掛單；原程式亦無掛單。已補齊掛單操作、本機限制、價格與取回帳單生命週期。
- docs/design/ui-inventory.md 原盤點沒有掛單；已追加 POS-S052 增量，保留原歷史盤點。
- docs/api/openapi.json:9 起 paths 沒有掛單或交班契約，App.vue 原先亦無交班頁。屬已確認的工單邊界，未修改 API 或自行補交班。
- AGENTS.md 宣告 Tailwind＋shadcn-vue；desktop/package.json:17 起實際相依為 Vue／Lucide／Tauri，現有共用元件仍為自刻原生控制項。本次沿用既有元件；套件遷移屬範圍外，未修改。

## 待人決定

價格來源：選項 1 掛單時品項價格（與現有帳單／makeReceipt 一致）；選項 2 取回時依商品最新價格（需再定義下架、缺商品及價格變動提醒）。建議 1，尚未核准；依工單明示暫沿用既有帳單價格來源，不實作重新定價。交班整合留 POS-S019 使用提示函式與清單入口，不建立虛構交班規則。

## 實際驗證

- `npm --prefix desktop test`：43 項通過、0 失敗。新增 6 項涵蓋品項複製與價格保留、無效資料、非空帳單防呆、提醒、資料庫開啟失敗及寫入中止。失敗事件用最小替身測試，不能視為真實 IndexedDB 驗證。
- `npm --prefix desktop run build`：vue-tsc 與 Vite 成功。
- `node scripts/check-standard.mjs`：引用 0.2.1 一致。
- `node workspace-packages/engineering-standard/scripts/check.mjs`：內容與格式通過。僅規範一致性，不代表完整架構／靜態分析。
- `git diff --check`：通過。
- `node desktop/acceptance/held-orders.mjs`：未啟動，`ERR_MODULE_NOT_FOUND: playwright`；未連網安裝。腳本已準備淺深桌機、真實 IndexedDB 儲存失敗保留、重開頁面掛單保留、取回防呆／繼續收款、取消確認及取消後重開。派工者需提供既有 Playwright（可設 PLAYWRIGHT_MODULE）與 Chromium，啟動前端後補跑；登入攔截不代表真實後端驗證。實際瀏覽器重開保存、截圖設計比對、鍵盤焦點與觸控位置仍待驗。
- 既有 UI 對比測試檢查淺深 text／surface、warning／warning-bg 等至少 4.5:1；不代表本輪截圖已驗收。

## 交接

README、UI 盤點及 docs/progress.md 已同步。Portal workspace-management 位於本工單可寫範圍外，本輪未修改其他專案，請派工者依本紀錄同步全域索引。人工審查、價格來源確認及瀏覽器驗收尚待處理。

## 實機回報修正（2026-12-21）

保留本工作樹原有未提交成果，沿用 `feat/POS-S052-held-orders-frontend`，未新增依賴、commit 或 push。

- 原因：`loadHeld()` 每次將 `heldReady` 設為 false，使讀取中誤走主畫面的錯誤樣式／重試按鈕，並讓已知筆數與未結提醒短暫消失。
- 修正：以 `heldLoading` 與 `heldLoadError` 分開管理讀取狀態，不再於重新讀取時清掉就緒狀態或既有資料。初次讀取使用中性色及 `role="status"`，只有讀取失敗才顯示錯誤與「重試讀取掛單」。清單載入狀態保留固定文字列高度；既有清單、主畫面筆數與提醒保留，成功才替換資料。讀取中禁止重複讀取與掛單寫入／取回，避免舊讀取覆蓋操作結果。
- 顯示：依工單指定的無詳細設計稿備案，清單只顯示掛單時間、品項摘要及必要操作，移除整串 UUID 與金額列；UUID 仍用於內部 key、取回與取消，資料格式未變。本工作樹可見的 CheckoutTW 設計稿僅定義掛單按鈕；未找到 POSCloseGuard.dc.html，本輪未宣稱重新核對該檔。
- 新增 `desktop/tests/held-loading.test.mjs` 共 3 項：執行實際 `loadHeld` 函式驗證初讀失敗／成功重試、防重複、重新讀取成功與失敗保留資料；編譯實際清單模板做 SSR，驗證中性載入、失敗重試、時間／品項摘要與 UUID 不顯示。這些測試不代表瀏覽器版面或真實 IndexedDB 驗收。
- 實際執行：`desktop/` 下 `npm test` 46 項通過、0 失敗；`npm run build` 的 Vue 型別檢查與 Vite 正式建置成功；兩項規範檢查與 `git diff --check` 通過。本輪未執行瀏覽器／截圖驗收，請派工者補驗淺深主題重新開啟與慢速讀取畫面。

本專案進度已追加修正紀錄。Portal workspace-management 仍在本工單可寫範圍外，全域進度請派工者依本段同步；未修改其他專案。

## 派工者驗收（2026-12-21）

46 項測試與建置通過；瀏覽器掛單流程通過，淺色與深色截圖如下。未驗證：未在打包後的 Tauri 應用程式操作。
