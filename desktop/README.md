# PocketPOS 本機收銀流程

供專案擁有者操作與驗收。POS-S003 已能選示範商品、調整數量、輸入現金實收、計算找零及保存交易。交易使用此瀏覽器的 IndexedDB（瀏覽器本機資料庫），無須後端或網路 API。這是獨立本機流程，尚未與 Laravel Rust、Tauri 原生 SQLite、同步、退款、正式金流或發票整合。

## 操作

需要 Node.js 22.18 以上。從本目錄執行：

```sh
npm ci
npm run dev -- --host 127.0.0.1 --port 1423 --strictPort
```

服務顯示 ready 後開啟 http://127.0.0.1:1423/。點選示範紅茶，輸入 100，按確認收款：預期應收 35、找零 65，購物車清空，交易紀錄增加一筆。重新整理應保留紀錄。實收不足、非法輸入或儲存失敗不清空購物車。每筆交易有獨立 UUID，重複識別不得覆寫已保存交易。

交易只在此瀏覽器／此來源網址保存，切換連接埠或瀏覽器不會共用。清除網站資料會刪除紀錄；本輪尚未提供備份或資料移轉。離線可在已載入的頁面繼續結帳；尚未實作 Service Worker，因此不宣稱關閉頁面後可離線重新啟動。不要用此驗證版處理正式收銀資料。

## 驗證

```sh
npm test
npm run build
```

預期四項核心測試通過、Vue 型別檢查及 Vite 正式建置成功。瀏覽器驗收使用既有 Playwright 與 Chromium，不增加正式產品依賴。先在可存取的驗收環境安裝 Playwright 並設定 PLAYWRIGHT_MODULE 指向該套件入口（若可直接解析 playwright 則可省略），依實際瀏覽器快取設定 PLAYWRIGHT_BROWSERS_PATH，再執行 `npm run test:local`。目前腳本對 1423 本機服務測試，不會自行啟動服務或接觸正式後端。

桌面與手機驗收會建立隔離瀏覽器環境，測試實收不足、結帳保存、重新整理、斷網結帳、重複識別拒絕及水平溢出。截圖與紀錄在 test-results/local-checkout，依忽略規則不提交。

原生開發沿用 `npm run tauri dev`；安裝檔沿用 `npm run tauri build`，本輪尚未驗證。`backend/` 的 Laravel Rust 骨架及正式同步契約保留，不以瀏覽器儲存取代後端。
