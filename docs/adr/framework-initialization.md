# POS-S002：主要框架初始化決策

用途：讓接手者了解本次採用方向、如何確認版本，以及哪些驗收尚未完成。日期：2026-12-05。

## 人工指定與歷史關係
依使用者最新指示採 Laravel 官方 Laravel Rust，Beta 允許；套件為 laravel-rust，改啟用 database-sqlite，不替換為其他 Rust Web 框架。
本決策取代先前「候選框架排序」；舊試作與待選型紀錄保留為歷史，不再代表目前授權。未因 Beta 改用其他框架。

## 實際版本與來源
Laravel Rust v0.2.0、Rust 1.100.1、SQLite。官方來源：[安裝與發布文件](https://laravel.com/rust/docs/installation)。版本鎖由既有 composer.lock、backend/go.mod／go.sum、Cargo.lock、Gradle 版本目錄或 requirements.lock.txt 追溯，依專案實際檔案為準。

## 本機證據
官方 CLI 0.5.1 產生 backend 骨架；cargo test 的 2 項 feature 測試通過，SQLite 3 項 Migration 與 /up HTTP 200 通過；/api/version 回傳 0.2.0。
只使用合成資料；PostgreSQL 18.3-alpine 驗證容器限本機 loopback 連線，非正式部署。

## 限制與下一步
Tauri 桌面與後端整合、安裝檔及容器建置待驗證；原始後端 React／TypeScript 頁面尚非產品前端決策。
Go／Rust 首次官方初始化在連結或產生 archive 時遭遇 No space left on device；清理本輪暫存快取後重跑成功，未以此作為變更框架的理由。此機磁碟剩餘空間偏低，安裝 Android SDK 或建置其他大型產物前需先確認容量。
不合併待審分支、不發布或公開 Repository；CI Workflow 存在不等於目前 Commit 的遠端執行已通過。

## Tauri 桌面骨架
官方 create-tauri-app npm 套件 4.7.5 產生 desktop/，使用 Vue／TypeScript 範本；npm lock 已鎖定 Vue 3.5.47、Tauri CLI／API 2.13.0、TypeScript 6.0.3、Vite 8.4.1。npm install 與 npm run build 已通過；包含 Vue 型別檢查與正式前端建置。
初次安裝 ENOSPC，清理本輪暫存後重跑成功。產生器因 Rust 未加入系統 PATH 顯示 missing dependencies，但 Rust 已在隔離工具鏈完成後端驗證；這不代表桌面 Rust 已建置。尚未執行 Tauri 原生包裝、安裝檔或後端 sidecar 整合。
Tauri 採 MIT OR Apache-2.0，Vue／Vite 為 MIT，TypeScript 為 Apache-2.0；各依賴版本及授權依 package-lock.json 追溯。

## 授權與依賴追溯
Laravel Rust 框架為 MIT；官方骨架 LICENSE.md 原文保留，Rust 最低需求為 1.99，本輪實際為 1.100.1，啟用 SQLite driver。
