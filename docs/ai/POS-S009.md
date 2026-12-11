# POS-S009 README 新手友善版

日期：2026-12-11。分支：docs/POS-S009-readme（起點為尚未合併的 feat/POS-S008-docker）。範圍：僅文件，未修改程式、設定或測試，未新增套件。

## 交付

- 根 README 改為「使用說明（新手友善版）」：開頭說明用途與「它可以幫你」、重要原則、為什麼做這個、保留原「畫面」截圖，接著依序為第一次啟動、常見情境、目前狀態與限制、技術組成與設計重點、驗證與測試、開發紀錄連結。
- 術語第一次出現就地白話解釋；不寫帳密、Token、個資或本機絕對路徑，不寫死專案數量。
- 涵蓋 POS-S008 正式環境容器設定現況：已在本機實測，尚未正式部署、尚未透過真實 HTTPS 以瀏覽器驗證，細節連結至 docs/deployment/docker.md。
- 改寫前的 README（POS-S007 版）全文附於 docs/development-log.md 末段，標題降兩級、相對連結改以 docs/ 為基準，其餘文字未變更。

## 查證來源

- 成功訊息：`Application key set.`（laravel-rust 0.2.0 foundation/commands.rs）、`4 migrations ran.`／`No pending migrations found.`（db/commands.rs，migrations 目錄共 4 個檔）、``Server running at `http://…`. Press Ctrl+C to stop.``（foundation/console.rs）、`帳號已建立。`（backend/src/console/create_user.rs）、Vite 8 的 `Local:` 行（vite dist/node/chunks/node.js）。
- 埠號 8130／8131 依 scripts/local-ports.json、.env.example 與 scripts/local-config.mjs；路由依 backend/src/routes/web.rs、api.rs。
- 畫面文字、錯誤訊息、角色限制、99 份上限、5 MiB／10,000 筆、登入每分鐘 5 次，依 desktop/src/App.vue、checkout.ts、backups.ts、session.ts 與 web.rs。

## 驗證

- `node scripts/check-standard.mjs`：通過（0.2.1 引用一致）。
- `node workspace-packages/engineering-standard/scripts/check.mjs`：通過。
- `npm --prefix desktop test`：首次因 desktop 未安裝依賴，Vite 埠號測試找不到 vite 而失敗（15/16）；執行 `npm --prefix desktop ci` 後重跑 16 項全數通過。
- `npm --prefix desktop run build`：通過。
- README 與開發紀錄新增段落的相對連結存在性檢查：通過。
- `git diff --check`：通過。
- 本機無 Rust／Cargo（PATH 中找不到），未執行 cargo 檢查，也未實際啟動服務；README 的成功訊息以框架原始碼查證，非實際執行輸出。

## 交接

未 commit、未推送、未合併。待本人審查文件。建議 commit：`docs(POS-S009): README 改為新手友善版使用說明`。Portal 全域進度在可寫範圍外，交由派工者同步。
