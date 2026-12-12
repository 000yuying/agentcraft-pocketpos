---
task: POS-S012
branch: feat/POS-S012-public-demo
status: review
updated: 2026-12-12
completed:
  - 前端：啟動時查詢 /api/demo，示範帳號角色卡與一鍵帶入（Codex）
  - 後端：POCKETPOS_DEMO_* 設定、GET /api/demo、demo:reset 指令（規劃 AI）
  - TRUSTED_PROXIES（後端）與 CADDY_TRUSTED_PROXIES（Caddy），登入限流依真實訪客 IP
  - OpenAPI 補 /api/demo；release.yml 加入手動部署（與 FlowERP 相同的 Secret 與流程）
remaining:
  - Infrastructure 主機設定檔、部署腳本允許 pocketpos、重置排程（INFRA-S010）
  - 主機實際部署與 Cloudflare 路由（本人操作）
verification:
  passed:
    - cargo test 27 項（Docker rust:1.99-bookworm，依 CI 步驟先 key:generate 與 migrate）
    - 前端 18 項測試、vue-tsc 與 vite build
    - Docker backend／web 映像建置；模擬主機網路實測 /api/demo、示範帳號登入、每訪客限流
  not_run:
    - 瀏覽器測試（併入本機預覽人工驗收）
    - GitHub CI 與實際 Cloudflare Tunnel 流量
blockers: []
next_action: 本人看過本機預覽後推送開 PR；INFRA-S010 完成後部署
---

# POS-S012：公開示範模式與部署流程

## 規劃 AI 補完後端與部署（2026-12-12）

Codex 沙箱沒有 Rust 工具，只完成前端；後端由規劃 AI 在 Docker（`rust:1.99-bookworm`）中實作並測試：

- `backend/src/config/demo.rs`：`POCKETPOS_DEMO_MODE`、`POCKETPOS_DEMO_PASSWORD`（至少 12 字元，否則視為關閉）、`POCKETPOS_DEMO_RESET_MINUTES`（只用於顯示）、`TRUSTED_PROXIES`。
- `GET /api/demo`：非示範模式回 404；回應 `Cache-Control: no-store`。
- `pocketpos demo:reset`：同一個交易內清空 sessions 與 users，重建 `manager@test.com`（店長）與 `cashier@test.com`（收銀員）；未開示範模式時拒絕執行。交易紀錄存在訪客瀏覽器，伺服器沒有交易資料。
- 真實訪客 IP：框架內建 trusted proxies 依 `TRUSTED_PROXIES` 設定；Caddy 以 `CADDY_TRUSTED_PROXIES` 只採信 cloudflared 送來的 X-Forwarded-For，避免 Caddy 把標頭覆寫成 cloudflared 位址、所有訪客共用同一個限流額度。
- 既有登入限流（每分鐘 5 次）不變，改為依真實訪客計算。伺服器端沒有其他寫入 API，未另加寫入限流。
- 實測：容器閒置記憶體 api 約 17 MiB、web 約 18 MiB。

以下為 Codex 的原始交接，其中「阻礙」已由上述處理解除。

交接：2026-12-12；狀態：部分實作，環境阻礙待解除，尚未完成驗收。供負責人及後續實作者使用；請先處理下列阻礙再繼續後端與部署。未 commit、push、合併或發布。

目標：公開示範帳號、每小時伺服器重置、安全代理 IP 與手動部署。

已修改：`desktop/src/App.vue`、`desktop/src/demo.ts`、`desktop/src/styles/app.css`、`desktop/tests/demo.test.mjs`。啟動時獨立查詢 `/api/demo`，五秒逾時、404、網路及格式錯誤均回到一般登入。示範帳密只存於記憶體，密碼遮蔽、可複製，角色說明沿用現有權限。上次已確認登入的狀態以分頁 sessionStorage 布林標記保存，成功登出即移除；清除操作收進展開區。

設計限制：後端尚未提供 `/api/demo`，目前一般站行為維持可用，新增示範畫面待後端完成後才能驗收。尚未實作後端設定、重置、代理信任、寫入限流、OpenAPI、部署流程與 README 的完整操作說明。沒有宣稱完成公開示範站。

阻礙：`cargo`、`rustc` 無法執行，官方技能定位文件腳本也因此失敗；未取得鎖定版本框架原始碼，不能查證 X-Forwarded-For 或猜測交易 API。指定 FlowERP 目錄存在，但 `docs/ai/ERP-S011.md` 及 `.github/workflows/release.yml` 不存在，無法核對 Secret 名稱與 deploy job。已請負責人提供位置。

現況：後端只有 users／sessions 等框架資料，商品來源在前端；現有 seed 只建立測試使用者。新增商品資料表是否需要由需求進一步釐清，不能宣稱已有伺服器商品可重建。

實際驗證：

- `npm ci --prefix desktop --offline`：成功，55 個套件由本機快取安裝。
- `npm test --prefix desktop`：18 項通過，含新增兩項示範查詢測試。首次缺少 vite 的失敗在安裝後解除。
- `npm run build --prefix desktop`：Vue 型別檢查及 Vite 建置通過。首次缺少 vue-tsc 的失敗在安裝後解除。
- `node scripts/check-standard.mjs`、`node workspace-packages/engineering-standard/scripts/check.mjs`：通過，僅代表引用及格式一致。
- `cargo test --manifest-path backend/Cargo.toml`、`cargo clippy --manifest-path backend/Cargo.toml --all-targets -- -D warnings`：未啟動，command not found。
- `git diff --check`：通過。

未跑：依指定分工未執行 Playwright、Docker 建置、GitHub CI。後端指定案例全部待實作與驗證；代理 IP 結論尚未查證。Portal 全域進度在可寫範圍外，交規劃 AI 同步，未冒稱已更新。

下一步：提供工具鏈／框架原始碼與 FlowERP 參考文件；完成後端及部署，再由規劃 AI 執行外部驗證。正式網域、Secret 值與實際部署仍由負責人管理。

建議完成全部工作後的 Commit：`feat(POS-S012): 加入公開示範模式與手動部署流程`。

原因：提供可安全試用且定期清理的公開示範環境。

修改：公開角色選擇、重置閘門、可信代理限流及手動部署流程（待全部完成後才可採用本段）。

測試：填入完成後的實際後端與部署驗證結果；目前僅前端及規範檢查通過。
