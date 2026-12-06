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
