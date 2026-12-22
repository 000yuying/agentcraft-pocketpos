# POS-S047 錯誤頁前端交接

供派工者、審查者與人工驗收使用。狀態：依 2026-12-23 獨立驗收意見修正完成，尚未人工驗收。未 commit、push，未改後端、API、依賴。

## 使用者看得到的行為

| 情境 | 畫面與下一步 |
| --- | --- |
| 開啟不存在的網址 | 404，顯示該網址；「回到首頁」（已登入到收銀台，未登入到登入頁） |
| 登入狀態檢查遇到 5xx | 500；「重新整理」重新檢查，「回到登入頁」 |
| 登入狀態檢查遇到 403 | 403；同上兩個按鈕 |
| 連不上伺服器 | 留在登入頁，說明連不上，提供「重新確認登入狀態」 |
| 401 | 留在登入頁，提示「登入已失效，請重新登入。」 |
| 收銀畫面已開啟 | 不出現錯誤頁，帳單與離線現金結帳不受影響 |

重試中按鈕不停用（保留鍵盤焦點），重複按下不會重複送出；重試成功清除舊錯誤。錯誤頁會更新頁籤標題並把焦點移到標題（供螢幕報讀；標題不可操作，因此不畫焦點框，按鈕的焦點框保留）。`/customer-display` 列為合法網址（POS-S049／PR #33）。

## 主要檔案

- `desktop/src/sessionCheck.ts`：登入檢查結果分類。
- `desktop/src/session.ts`：錯誤帶 HTTP 狀態，連線失敗為狀態 0（與 POS-S048 內容完全相同）。
- `desktop/src/App.vue`、`components/LoginPage.vue`：接上錯誤頁與重試。
- `desktop/src/main.ts`、`errorPages.ts`、`components/ErrorPage.vue`、`ErrorStandalone.vue`：404 與四種版面。
- `desktop/tests/error-pages.test.mjs`、`desktop/acceptance/error-pages.mjs`。

## 實際驗證（2026-12-23）

| 指令 | 結果 |
| --- | --- |
| `npm --prefix desktop test` | 52 項通過 |
| `npm --prefix desktop run build`（含 vue-tsc） | 通過 |
| `acceptance/error-pages.mjs`（開發伺服器與正式建置 preview，127.0.0.1:5495） | 兩者通過；390／1440 × 淺／深 |
| `acceptance/held-orders.mjs` | 通過 |
| `acceptance/local-checkout.mjs` | 通過，但使用暫存的模擬登入端點，且以暫存副本補上「改用帳號密碼登入」步驟 |
| 兩項工程規範檢查、`git diff --check`、gitleaks | 通過／未發現 |

截圖在 `docs/images/POS-S047/`。維護中頁只能在開發預覽 `/__errors/maintenance` 檢視。

## 限制

- 未用真實後端、Tauri 桌面版、螢幕報讀軟體驗證；登入回應由瀏覽器攔截。
- Caddy 後方若後端停止，回應是 502，依「5xx 顯示 500」處理；只有完全收不到回應才算連不上。
- 登入表單送出時的錯誤仍顯示在表單上，不跳錯誤頁（保留已輸入內容）。
- `local-checkout.mjs` 在 develop 上就已過時（桌面版登入預設是 PIN 畫面），本次未改。
- 設計稿的營收報表、搜尋商品、錯誤代碼、請老闆開放權限、維護公告沒有對應功能，不顯示。

## 與 POS-S048、POS-S049 合併

- POS-S048：僅 `App.vue` 的 `onMounted` 衝突，保留本分支的 `await verifySession();`。暫存區試合併後 59 項測試與建置通過。
- POS-S049：`main.ts` 兩邊都加 `else if`，兩段都保留。
- `docs/progress.md` 在檔尾衝突，全部保留。

## 待本人決定

1. 返回目標：建議維持首頁／登入頁（目前作法）；另一案是等營收報表等頁面完成後照設計稿。403 設計稿的「回到上一頁」目前以「回到登入頁」取代。
2. 維護頁觸發訊號：建議由後端提供明確的維護回應（例如 503 加固定代碼）另立工單；另一案是由反向代理提供靜態維護頁。目前不觸發，503 顯示 500。
