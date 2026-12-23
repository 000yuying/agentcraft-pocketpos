# POS-S019 前端交班日結交接

供派工者與審查者確認前端實作、資料缺口及重跑驗證。由主要導覽「日結」開啟；目前只供清點試算，不可作為正式交班紀錄。狀態為部分實作，待資料銜接決策、手機設計確認及人工畫面驗收。

## 修改前核對（2026-12-21）

工作樹起始乾淨，未切換工作樹或分支。已讀 AGENTS.md、README.md、docs/engineering.md、docs/progress.md、唯讀 Portal 工單及共用架構、TypeScript、品質規範；Repo 無 .codegraph，因此直接查閱程式。

指定設計資料夾中的 PocketPOSClose.dc.html 有 light／dark 分支：電腦版四張摘要、七種面額（1000、500、100、50、10、5、1）、右側對帳與原因、確認日結。另讀 POSCloseGuard.dc.html。搜尋整個設計資料夾的「日結／面額」後，未找到手機日結專用稿；POSSessionMobile 是維護／逾時、POSReportMobile 是報表，不是日結。未在瀏覽器渲染原稿，依 HTML 結構與兩組主題值核對，不能宣稱像素驗收。

文件與程式落差：

- 工單仍標待規劃、依賴 POS-S018；目前後端已有 POST /pos-shifts、GET /pos-shifts/{shift}、交易寫入及日結讀寫路由。前端完全沒有班次編號或開班流程，Vite 也未代理 /pos-shifts。
- 現有收款僅存 IndexedDB，未寫入後端班次交易；不可拿全裝置歷史或日期篩選假裝本班現金收入。後端日結以前述班次交易計算，直接串接會有漏算風險。
- 設計稿的班別、員工、機台、營業額、付款筆數、期初金額及成功文案均無現成前端可靠來源；不照抄範例數字。
- Repo 實際依賴為 Vue、Lucide 與自製基礎元件，沒有 Tailwind／shadcn-vue；依「不加依賴」沿用既有 UiPanel／UiButton 與 tokens。

## 實作與限制

新增 cashCount.ts 純計算與 ShiftClose.vue；App.vue 僅加入入口及頁面，app.css 補日結捲動與手機導覽觸控尺寸。未修改後端、API、依賴或 Portal。

七面額從零開始可直接輸入及加減；拒絕空白、負數、小數、指數表示及不安全整數合計。實點零元是使用者清點初值，不是宣稱後端應有零元。試算僅存在元件記憶體，離開日結頁或登出清除，頁面明示不保存。

未知的本班摘要、零用金、收入、退款顯示「尚未提供」；差額為「—」，原因及確認日結停用且附說明。沒有假日結成功、交易鎖定、列印、退款或信用卡對帳。既有掛單提示仍保留；尚無正式關班阻擋能力。

電腦沿用稿件摘要／清點／對帳結構；窄畫面以 CSS 換行為單欄，屬待人工確認的預覽，未宣稱已有核准手機稿。設計稿 40px 加減及 36px 原因按鈕依工單明文提升到至少 44px。淺深色使用既有 tokens，未另選產品配色。

## 待本人決定（停止相關串接）

1. 班次與本機交易銜接：選項一，另行授權開班及本機交易同步流程，再接日結（建議）；選項二，先獨立提供人工指定班次的後端對帳，但需明確處理本機未同步交易，避免漏算。目前不實作任何一案，確認日結維持停用。
2. 手機日結版面：選項一，審查目前單欄預覽後核准；選項二，補手機專用設計稿後依稿調整。未將目前預覽視為產品核准，不擴充手機專屬流程。

## 驗證

實際環境 Node v25.8.2；建置輸出 Vite v8.4.1，未安裝或更新套件。規範檢查識別版本 0.2.1。

- npm --prefix desktop test：48 項通過（新增兩項清點計算測試），0 失敗。
- npm --prefix desktop exec -- vue-tsc --noEmit -p desktop/tsconfig.json：通過。
- npm --prefix desktop run build：Vue 型別檢查及 Vite 正式建置通過。
- node scripts/check-standard.mjs：引用一致。
- node workspace-packages/engineering-standard/scripts/check.mjs：內容與格式通過。
- git diff --check：通過。
- node desktop/acceptance/shift-close.mjs：未能啟動，ERR_MODULE_NOT_FOUND: playwright；未增依賴，未執行瀏覽器、真實後端整合或人工驗收。
- 未執行專用機密掃描工具；人工檢視本次差異，未加入憑證、個資、環境檔或私人絕對路徑。測試登入是明示的攔截資料，不是產品資料。

### 派工者瀏覽器檢查

前置：環境已有 Playwright 與 Chromium，不需修改本專案依賴。先在根目錄啟動前端：

```sh
npm --prefix desktop run dev -- --host 127.0.0.1
```

另一終端機同在根目錄執行：

```sh
node desktop/acceptance/shift-close.mjs
```

若 Playwright 裝在別處，指定其 ESM 模組入口；若瀏覽器裝在共用目錄，同時設定 PLAYWRIGHT_BROWSERS_PATH。兩者都使用執行環境實際路徑。

腳本攔截登入與示範資訊，檢查 390／1440 × 900、淺深主題、有效／錯誤數量、44px 按鈕、無水平溢出、未送出日結請求、離頁清空及無頁面例外；截圖放 /tmp/POS-S019-{寬度}-{主題}.png。這不取代真實後端整合測試。人工仍需檢查鍵盤焦點、長頁捲動、文字對比 4.5:1 及與設計稿的視覺一致性。失敗保留錯誤與截圖，勿記為驗收通過。

未 commit、push、合併或發布。依本次指示未改 Portal，全域進度由派工者同步。

## 實機回報對齊修正（2026-12-21）

保留開工時既有未提交的 App.vue、app.css、清點元件／計算／測試／驗收腳本與文件成果。本輪只調整清點元件樣式及驗收腳本，未加依賴、commit 或 push。

根因是全域 input 的上下 margin 被數量輸入框繼承；flex 預設 stretch 又讓按鈕跟著含 margin 的高度伸展。不是停用按鈕的 transform 或 margin 規則。清點區域改為 align-items:center，輸入框 margin:0、height:44px，搭配既有 44px 圖示按鈕，使淺深色、手機與桌面共用相同對齊規則。每列上下 padding 由 8px 收到 6px，另收緊清點標題／說明間距；不縮小觸控目標。

驗收腳本新增每列三個控制項上緣差小於 1px、全部高 44px 的檢查，涵蓋初始零數量（減號停用）及非零數量（減號啟用）；1440×900 另檢查第七列底緣不超過畫面。既有 390／1440、淺深色組合與無水平溢出檢查保留。

本輪實際驗證：

- desktop 內 npm test：48 項全部通過。
- desktop 內 npm run build：Vue 型別檢查與 Vite 正式建置通過。
- 兩項工程規範檢查及 git diff --check：通過。
- node desktop/acceptance/shift-close.mjs：因 ERR_MODULE_NOT_FOUND: playwright 未啟動。未安裝套件；新增幾何斷言尚未執行，390／1440 淺深色截圖及七面額可見性仍需派工者於既有瀏覽器環境補驗，不能將樣式修正或單元測試視為畫面驗收。

Portal 全域進度在本輪可寫範圍外，交派工者同步本次修正、通過檢查與待補瀏覽器驗證；不更動既有資料銜接／手機版面待決策狀態。

## 派工者驗收（2026-12-21）

48 項測試、建置與瀏覽器流程通過。未驗證：打包後的 Tauri 應用程式。
