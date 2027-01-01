# 變更紀錄

## 尚未發布

- POS-S054：結帳後自動上傳交易；斷線時標示待上傳，恢復連線後由原收銀員補傳，重送不會重複記帳。
- POS-S006：根目錄環境檔統一 APP_PORT／API_PORT，連動 Vite 代理、Tauri devUrl、登入導向、CORS、APP_URL 與瀏覽器測試網址。

- POS-S005：收銀台 20 項商品的扁平 SVG 插圖改為 Unsplash 實拍照片（本地 WebP），授權見 docs/photo-credits.md。
- POS-S001：建立獨立私人 Repository 與協作入口；產品完成度以進度文件為準。

STD-S005：同步能力證據及人工驗收規範；未增加產品功能或部署。

## POS-S003（待審）

新增可操作的本機現金結帳與 IndexedDB 交易保存；驗證不足實收、找零、重新整理復原、斷網結帳與重複交易拒絕。尚未整合原生封裝、後端或同步，不宣稱完整 MVP。
