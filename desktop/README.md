# PocketPOS 桌面骨架

這是官方 create-tauri-app 的 Vue／TypeScript 初始化範本，先確認前端工具可建置。尚未連接 Laravel Rust 後端，也尚未提供正式收銀功能。

使用 npm ci 安裝 package-lock.json 鎖定依賴，再執行 npm run build 做 Vue 型別檢查與前端建置，本輪已通過。

完整原生桌面開發需先讓 Rust／Cargo 與 macOS 開發工具可供目前程序使用，再執行 npm run tauri dev；npm run tauri build 為安裝檔建置方式，但本輪尚未驗證，不等同前端 build 已通過。不要提交本機金鑰、資料庫或安裝簽章。

本目錄與 ../backend 分離；後續以受限的連線或 sidecar 介面整合，不開放任意 Shell 指令。官方來源：https://tauri.app/start/。
