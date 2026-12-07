# POS-S002：需求、架構與技術試作
日期：2026-12-05；狀態：試作驗證，待人工選型。

本紀錄讓 PM、初級工程師與 Agent 知道已驗證什麼，以及下一個可執行步驟。保留既有初始化紀錄，不將概念或單元試作算成產品完成。

## 需求與 MVP 範圍
先驗證本機商品、結帳與失敗回復；再處理退款、日結與連線恢復。
驗收須含正常路徑、非法輸入、重送及失敗時不破壞既有資料。付款、正式資料與發布不在本次範圍。

## 暫定架構
本機交易先落地，再由同步佇列重送；以唯一交易識別避免重複入帳。
這是待審的架構方向，不是已落實的服務。下一步依序為：界定使用者操作與資料契約、確認技術試作、記錄架構決策、拆分實作工單及驗收。後續任務編號須另登記，不預占未執行成果。

## 實際試作與工具鏈
Rust／Cargo 未安裝，Tauri 尚未驗證；Python SQLite 試作 2 項測試通過，僅證明離線資料規則。
操作：執行 python3 spikes/test_offline.py；Rust 工具鏈建立後另驗證 Tauri。
試作位於 spikes，不屬於正式產品來源；僅使用合成資料。

## 選型決策
尚未核准框架。不得把 Laravel Go／Rust 名稱當成已確認的框架；需要可追溯的官方來源、授權、版本、相容性與實作比較後再決定。Rust／Kotlin 工具鏈不足時不宣稱其生態系驗收通過。

## 主要框架指定後接續
依使用者最新指示採 Laravel 官方 Laravel Rust，Beta 允許；套件為 laravel-rust，改啟用 database-sqlite，不替換為其他 Rust Web 框架。
官方 CLI 0.5.1 產生 backend 骨架；cargo test 的 2 項 feature 測試通過，SQLite 3 項 Migration 與 /up HTTP 200 通過；/api/version 回傳 0.2.0。
Tauri 桌面與後端整合、安裝檔及容器建置待驗證；原始後端 React／TypeScript 頁面尚非產品前端決策。
版本、官方來源與初始化限制見 ../adr/framework-initialization.md。

Tauri Vue／TypeScript 官方桌面骨架已建立，鎖定 Tauri CLI／API 2.13.0 與 Vue 3.5.47，npm run build 型別檢查與前端建置通過；原生桌面封裝、安裝檔與後端整合尚未驗證。

遠端框架 CI 首次失敗於安裝步驟：dtolnay/rust-toolchain@1.100.1 沒有對應 Action ref。改使用 stable Action 並透過 toolchain 參數固定 1.100.1；不變更已驗證的框架或 Rust 版本。重跑結果另核對實際 SHA，不將設定修正本身視為成功。
