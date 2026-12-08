# POS-S006 本機埠號設定

起點 caf37b0；分支 feat/POS-S006-local-port。目的：依已核准 STD-S008 統一 APP_PORT／API_PORT，保留本機來源限制。驗證與限制於交付前補齊。

## 修改

- 根 `.env.example` 提供 APP_PORT=8130／API_PORT=8131；執行預設集中於 scripts/local-ports.json，Node 與 Rust 共用。實際 `.env` 受既有忽略規則保護。
- scripts/local-config.mjs 使用 Node parseEnv，優先序為程序環境變數 > 根 .env > 預設；拒絕非法及相同埠號。後端密鑰與資料庫仍由框架讀 backend/.env。
- scripts/local-run.mjs／start-local.sh 明確傳入 Rust serve --host／--port 與 APP_URL；同時傳入 APP_PORT 給後端，讓登入導向及 CORS 一致。前後端任一退出即停止另一程序群組。
- Vite 開發、preview 與 HMR 埠依 APP_PORT，保持 strictPort；三條登入代理依 API_PORT。舊 POS_BACKEND_ORIGIN／POS_BASE_URL 移除，不再允許獨立網址偏離埠設定。
- Tauri 設定移除固定 devUrl，npm tauri 入口對 dev 命令傳入 JSON --config；beforeDevCommand 繼承相同 APP_PORT。官方支援此覆寫方式：[Tauri CLI](https://v2.tauri.app/reference/cli/)、[設定合併](https://v2.tauri.app/develop/configuration-files/)。無需產生本機設定檔。直接繞過 npm 腳本呼叫 tauri dev 不適用。
- Rust 設定讀 Env／Section，CORS 限 localhost／127.0.0.1 與 APP_PORT，保留原 credentials=false 與 API 路徑範圍。新增預設導向、自訂導向及 CORS 測試；未宣稱 Rust 測試通過。
- CI 前端補上 npm test；README／桌面及後端操作說明、CHANGELOG 同步。

## 實際驗證（2026-12-08）

| 命令 | 結果 |
| --- | --- |
| npm --prefix desktop test | 16 項通過；含缺省、環境檔、程序優先序、非法值、衍生 APP_URL／devUrl 與真實 Vite 自訂設定載入 |
| npm --prefix desktop run build | Vue 型別及 Vite 正式建置通過 |
| node scripts/check-standard.mjs | 0.2.1 引用一致 |
| node workspace-packages/engineering-standard/scripts/check.mjs | 內容與格式通過；不代表全部架構／靜態分析 |
| node --check scripts/local-run.mjs | 通過 |
| git diff --check | 通過 |
| npm --prefix desktop run test:local | 失敗：ERR_MODULE_NOT_FOUND，缺少 playwright，未進入瀏覽器流程 |
| cargo test --offline --locked | 未執行：command not found: cargo |
| cargo build --offline --locked | 未執行：command not found: cargo |
| cargo fmt --check | 未執行：command not found: cargo |
| cargo clippy --all-targets --offline --locked -- -D warnings | 未執行：command not found: cargo |

埠號掃描實際命令：

```sh
grep -REn '(^|[^0-9])(4173|8000|8035|8015|8024|1423|8014|5178)([^0-9]|$)' scripts desktop/vite.config.ts desktop/src desktop/src-tauri/tauri.conf.json desktop/tests desktop/acceptance backend/src backend/tests backend/.env.example .github
grep -REn '(^|[^0-9])(8130|8131)([^0-9]|$)' scripts desktop/vite.config.ts desktop/src desktop/src-tauri/tauri.conf.json desktop/tests desktop/acceptance backend/src backend/tests backend/.env.example .github
```

舊埠號：無輸出（grep exit 1）。新預設值：只有 scripts/local-ports.json 第 2、3 行。根 .env.example 依要求另列預設值；歷史任務文件、共用快照、第三方套件與建置產物不當作本專案執行設定。

## 限制與接手

- 尚未實際監聽預設／自訂埠、登入操作或啟動 Tauri；派工者須於沙箱外以兩組埠實測，並確認占用入口埠時 Vite 立即失敗、前後端退出時程序清理。
- Cargo／rustc 不在 PATH；官方 docs-path.sh 因此失敗。直接下載鎖版 crate 遭 DNS 限制，提權請求被系統拒絕（approval request failed，未提供其他原因）。改以網頁閱讀官方 v0.2.0 [configuration.md](https://raw.githubusercontent.com/laravel/rust-framework/v0.2.0/docs/configuration.md) 與 [console.md](https://raw.githubusercontent.com/laravel/rust-framework/v0.2.0/docs/console.md)。未取得本機鎖版完整型別原始碼；Rust 型別、格式及新增測試仍須由派工者驗證。
- Portal workspace-management 位於本次可寫範圍外，未修改全域 state.json／portfolio.json；請派工者同步 POS-S006（部分完成／待後續驗收）、本任務文件、實際分支與提交結果，再執行 progress.mjs 及 --check。不宣稱全域索引已同步。
- 未推送、合併、開 PR 或發布；本輪變更尚無人工驗收。

## 提交結果

已嘗試 `git add` 全部 24 個任務檔案；Git 因工作樹的實際 metadata 位於可寫範圍外，建立 index.lock 回應 `Operation not permitted`（exit 128）。未完成暫存或提交，修改完整保留於指定分支。預定提交訊息：`feat(POS-S006): 本機埠號改由環境檔設定`；不加 Co-Authored-By。請派工者檢查後提交，未推送／合併／開 PR。
