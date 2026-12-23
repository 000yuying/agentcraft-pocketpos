# POS-S049 前端：客顯螢幕

這份交接給審查者與下一位接手者。客顯是面向顧客的唯讀副螢幕，跟著收銀台顯示品項、金額與完成狀態。狀態：待審查與人工驗收。

## 怎麼使用
在收銀機的同一個瀏覽器（同一使用者設定檔）另開一個視窗，網址輸入收銀台網址加 `/customer-display`，拖到副螢幕後全螢幕。收銀台照常登入操作即可。客顯本身不需登入，也不呼叫任何後端 API。

## 做了什麼
- 四個畫面：待機、點餐中（品項、單價、數量、小計、應付、剛加入標示）、現金收款（應付、實收、找零或還差）、完成（找零、合計、實收）。
- 以瀏覽器內建 `BroadcastChannel` 同步，未加依賴。客顯每秒詢問一次，所以先開、後開、重新整理都能取得目前狀態。
- 避免殘留上一位顧客資料：清空帳單、掛單、登出、收銀台重新整理或關閉時回待機；收銀台失聯超過 6 秒清空；完成畫面 15 秒後回待機；帳單清空後收銀欄位殘留的舊實收金額不帶給客顯。
- 只傳送品名、單價、數量、金額。不傳員工、角色、交易編號、交易紀錄；接收端逐欄重建，多餘欄位丟棄。
- 多個收銀分頁時，以最近有操作的為準；停在登入頁的分頁不發送。
- 配色跟隨收銀台的淺色／深色設定。

## 檔案
- 新增：`desktop/src/customerDisplay.ts`、`desktop/src/components/CustomerDisplay.vue`、`desktop/src/styles/customer-display.css`、`desktop/tests/customer-display.test.mjs`、`desktop/acceptance/customer-display.mjs`、`docs/images/POS-S049/`。
- 修改：`desktop/src/main.ts`（加路由分支 2 行）、`desktop/src/App.vue`（匯入與呼叫各 1 行）。未改 `styles/app.css`。
- POS-S047、POS-S048 也會改 `main.ts`、`App.vue`，合併時保留上述 4 行即可。

## 實際執行結果（2026-12-22）
| 指令 | 結果 |
| --- | --- |
| `npm ci --prefer-offline --no-audit --no-fund`（desktop） | 安裝完成，鎖定檔未變 |
| `npm test` | 53 項通過、0 失敗（含本任務 7 項） |
| `npm run build` | Vue 型別檢查與 Vite 建置通過 |
| `APP_PORT=5491 npm run dev -- --host 127.0.0.1` 後，`APP_PORT=5491 PLAYWRIGHT_MODULE=<本機既有 Playwright 1.65.2 的 index.mjs> node acceptance/customer-display.mjs` | 淺色、深色皆通過 |
| 同上環境執行 `node acceptance/held-orders.mjs` | 通過（結束碼 0） |
| `node scripts/check-standard.mjs`、`node workspace-packages/engineering-standard/scripts/check.mjs`、`git diff --check` | 通過 |

瀏覽器驗收只攔截登入與示範資訊 API，使用真實 BroadcastChannel 與 IndexedDB。未執行 `test:local`（需要後端與測試帳號）、Rust 編譯、Tauri 桌面實測、實體副螢幕與人工驗收。

## 截圖
`docs/images/POS-S049/`：`idle`、`order`、`pay-short`、`pay`、`done`，各有 `-light`／`-dark`（1440×900）與 `-mobile-light`／`-mobile-dark`（390×844）。畫面不含帳號資訊。

## 與設計稿（POSCustomerDisplay）的差異
沒有資料來源的項目一律不做假畫面：

| 設計稿內容 | 目前作法 |
| --- | --- |
| 店名、分店、營業時間 | 標題只顯示 PocketPOS |
| 「收銀員 小陳」 | 不顯示（內部資訊） |
| 優惠卡片、會員 QR、點數、寄杯 | 省略 |
| 可用付款方式（行動支付、卡片、電子票證） | 只顯示「現金」 |
| 小計、優惠折抵、品項備註 | 只顯示應付；品名下方顯示單價 |
| 電子發票、載具、統編 | 省略 |
| 行動支付與付款 QR | 付款畫面改為現金收款；收銀台選信用卡或行動支付時，客顯維持訂單畫面 |
| 取餐號碼、叫號通知 | 號碼區改顯示找零 |

另外新增設計稿沒有的「還差」、「等待收銀台連線」狀態，以及 900px 以下的單欄版面。

## 限制
- 只能同步同一台裝置、同一瀏覽器設定檔的視窗；不支援另一台平板。
- Tauri 桌面版尚未提供第二視窗（需改 `src-tauri` 設定與權限並實機驗證跨視窗同步），本任務只驗證瀏覽器。
- 收銀台分頁若被瀏覽器凍結超過 6 秒，客顯會暫時回待機，恢復後自動同步。
- 只驗證 Chromium；Safari、Firefox 未測。

## 待決定
1. 完成畫面停留幾秒（目前 15 秒，改 `DONE_MS`）。
2. 是否在收銀台加「開啟客顯」按鈕（目前需手動輸入網址）。
3. 店名、分店、營業時間的資料來源。
4. 會員、載具與發票、優惠、付款 QR、取餐號碼是否各自開工單。
5. Tauri 桌面版第二視窗是否另開工單。
