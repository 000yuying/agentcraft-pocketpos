# POS-S003：離線交易與同步邊界驗證

目的：建立可持續的跨專案工程流程；人工負責產品、技術及合併決策。

修改範圍：只修改本任務必要檔案，保留既有測試、框架、歷史；不部署或合併。
優先級：P1；角色：Architect。
前置任務：ERP-S003。

驗收條件：實作及反向案例有可重跑證據；來源與 SHA 可追溯；文件與交接同步；人工核准另記錄。
測試案例：正常、非法輸入、失敗回復、授權及來源缺少；依產品風險補充併發／離線案例。

執行、Commit、PR 與人工核准尚未產生者保持空白，不把角色分工當成多位真人審查。

狀態與依賴的規劃來源為 Portal workspace-management/portfolio.json；工程事實以本 Repo Commit、測試與 PR 為準。

## 2026-12-06 本機結帳實作與交接

依本輪使用者授權先做不依賴 ERP 受阻項目的獨立本機流程；原 ERP-S003 的正式整合及驗收前置保留，不將本次結果標為整體任務完成。

分支：feat/POS-S003-local-checkout；獨立 worktree。修改 desktop/src 的 Vue 頁面、純交易規則與 IndexedDB 保存，沿用既有工具鏈，不改 HTTP API、Migration 或共用工程規範。商品為清楚標示的示範資料，不冒充後端；整數新臺幣、數量 1～99、足額實收、交易快照、唯一識別與儲存後清空購物車均已實作。

實際驗證：npm test 四項核心測試通過；npm run build 的 Vue 型別及正式產物通過。真實 Chromium 桌面 1440×1000／手機 390×844 各一條流程通過，包含不足實收保留購物車、結帳與找零、重新整理保留、已載入頁面斷網結帳及重複交易識別不覆寫。截圖與 receipt.json 保留於 desktop/test-results/local-checkout，不提交合成交易或本機路徑。

預覽使用 localhost 1423，啟動方式見 desktop/README.md。第一次 Vite build 因 node_modules 暫存寫入遭 Sandbox EPERM，經授權在 Sandbox 外重跑成功。沒有重設權限、安裝新套件或刪除使用者資料。

未完成：Tauri 原生封裝／SQLite 整合、同步／衝突、退款／日結、備份、離線冷啟動、真實後端、人工驗收、合併及發布。本機儲存不是正式後端替代品。下一步先人工操作本流程，依 ERP-S003 前置及原 Roadmap 接續原生儲存與同步邊界。
