> 本文件保留不同工作階段的歷史。正式技術方向已由人工指定；較早「尚未選型」或工具缺少敘述不代表目前狀態。最新證據以對應 ADR、鎖檔及 Portal 工程盤點的時間／SHA 為準。

# 專案進度

任務：POS-S001；日期：2026-12-05。

本階段建立獨立 Git 與私人遠端，分支使用 main、develop、feat/*、fix/*、hotfix/*。框架、產品功能、部署尚未驗收。

## Repository 初始化驗收
POS-S001：本機與私人遠端、main／develop 已建立並核對一致。分支保護受帳號方案限制；產品功能、框架與部署不列為完成。詳細 SHA 與待辦見 docs/ai/POS-S001.md。

## 第二階段：POS-S002
Rust／Cargo 未安裝，Tauri 尚未驗證；Python SQLite 試作 2 項測試通過，僅證明離線資料規則。
需求與暫定架構、重跑方式見 [任務紀錄](ai/POS-S002.md)。尚未完成正式產品或框架核准。

## POS-S002 主要框架指定後的實作
Laravel Rust v0.2.0、Rust 1.100.1、SQLite。官方 CLI 0.5.1 產生 backend 骨架；cargo test 的 2 項 feature 測試通過，SQLite 3 項 Migration 與 /up HTTP 200 通過；/api/version 回傳 0.2.0。
Tauri 桌面與後端整合、安裝檔及容器建置待驗證；原始後端 React／TypeScript 頁面尚非產品前端決策。
詳細決策與限制見 [框架初始化 ADR](adr/framework-initialization.md)。先前待選型內容保留作歷史，本次指定已生效。

Tauri Vue／TypeScript 官方桌面骨架已建立，鎖定 Tauri CLI／API 2.13.0 與 Vue 3.5.47，npm run build 型別檢查與前端建置通過；原生桌面封裝、安裝檔與後端整合尚未驗證。

## STD-S004：共用品質規範引用
新增 0.2.0 待審快照、版本鎖、Agent 閱讀入口與規範一致性 CI。保留原有試作及 Git 歷史，不把引用文件等同產品架構完成；本專案尚未導入的架構／靜態／覆蓋率檢查仍標為未執行。

## STD-S005 跨專案管理盤點
共用規範採 0.2.1 待審快照，Office 顯示版本化目標、M0～M6 與任務依賴。正式後續任務已登記於本 Repo docs/ai；本輪未展開產品業務功能，未合併或部署。實際 Git／版本／此 HEAD 的 CI 以 Portal workspace-management/repository-audit.json 的盤點時間與 SHA 為準，快照不是即時連線。

## STD-S005 工程能力分配
離線交易與復原：L1 規格；尚無完整離線交易及同步證據。能力評估、工程來源與擁有者練習統一於 Portal portfolio.json，由 Office 唯讀呈現；本 Repo 只同步 0.2.1 待審規範，不實作新產品功能。獨立 Debug、模擬面試及人工驗收尚未開始。

## POS-S003 本機結帳（2026-12-06）

獨立本機流程已實作：示範商品、數量、現金實收、找零、IndexedDB 保存及重新整理復原。四項核心測試、Vue 型別／正式建置與桌面手機真實瀏覽器各一條流程通過。正式 Tauri／Laravel Rust／同步、離線冷啟動及人工驗收仍未完成；原 ERP-S003 整合前置保留。見 docs/ai/POS-S003.md 與 desktop/README.md，不列為完整 MVP。


## POS-S003 交易備份與復原增量（2026-12-06）

本輪新增下載 JSON 備份及從檔案還原交易。完成結帳後按「下載交易備份」，在相同或另一個瀏覽器選擇「還原交易備份」；相同內容略過，編號相同而內容不同則整批回滾，不覆寫原紀錄。還原完成後重新整理仍保留新增交易。限制 5 MiB、10,000 筆，檢查格式、金額、重複識別及本機狀態；匯出不標記已同步。

實際結果：7 項核心測試、Vue 型別及正式建置通過；真實 Chromium 桌面／手機各一條流程通過，新增備份下載、相同備份重匯、衝突整批回滾、新瀏覽器還原及重新整理復原。首次建置受 Vite 暫存寫入權限限制，沙箱外重跑通過。尚缺真實後端收件與正式同步、Tauri SQLite、離線冷啟動及人工驗收；不是完整 MVP。下一步串接經審查的後端同步契約與收件確認。

## POS-S004 本機收銀員登入（2026-12-07，自動化檢查與後端 HTTP 實測通過，待審查與瀏覽器人工驗收）

已新增自選帳密 CLI（隱藏密碼、確認、stdin、bcrypt）、框架 session 登入／登出、CSRF、每 IP 登入限流、店長／收銀員角色及 Vue 登入畫面。店長備份／還原每次連線驗權；已開啟且登入的收銀畫面仍可離線結帳，重新整理須向本機後端驗證。沒有修改 POS-S003 交易、IndexedDB 或備份規則模組。

本輪收尾補上 OpenAPI 3.1.0 與框架實際路由的雙向契約測試，修正未使用 import、調整路由 use 至檔案頂端並完成 Rust 格式化。實際 cargo fmt --check、Clippy --all-targets（-D warnings）、cargo test（15 項，含 12 項登入及 1 項契約）、前端 12 項測試、型別及正式建置、兩項規範一致檢查與 git diff --check 通過；Cargo 編譯與測試均離線並鎖定相依。派工者另行執行 cargo build 通過。舊的離線來源／rustfmt 阻礙已不再影響本輪檢查。引用校驗器 0.2.1 尚無 STD-S006 API 宣告檢查，規格版本與實際路由由 Rust 測試驗證，未宣稱完整 OpenAPI 語意驗證。

派工者已以獨立 SQLite 暫存檔啟動真實後端，實測 CLI stdin 建帳號、登入成功／失敗通用錯誤、CSRF 419、Session ID 輪替與 HttpOnly、店長 200／收銀員 403、登出後舊 Cookie 401 及限流 429 與恢復。瀏覽器畫面操作、真實瀏覽器回歸（缺 playwright）及 Tauri 原生封裝尚待人工驗收，不宣稱完整 MVP。逐項證據見 [POS-S004 任務文件](ai/POS-S004.md) 及 README。本輪未合併、發布。
