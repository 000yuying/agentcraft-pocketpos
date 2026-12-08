# POS-S008 正式環境容器化

日期：2026-12-09。既有分支：feat/POS-S008-docker。使用使用者指定的唯一任務編號 POS-S008，未另配編號。開始時工作目錄乾淨，保留既有分支與獨立 worktree；未暫存、提交、推送、合併或發布。

## 交付與取捨

採 Caddy 同源 SPA／後端代理；Dockerfile 提供 Node 22 前端建置、Rust 1.99 --locked release 建置及兩種非 root 執行映像。補齊 .dockerignore、一次性遷移／SQLite volume 的 Compose、部署環境範例及檢查金鑰的 entrypoint。對外只有 loopback 入口，祕密僅從 deploy/.env 注入，未修改 CI、local-run.mjs、本機埠號與產品程式碼。

核對所有 Vite proxy 路徑，額外代理 /api 與 /up；Caddy 將既有受保護端點的 loopback Location 改為同源相對導向。production 停用 Swagger，文件路徑也在代理拒絕。部署文件說明遷移順序、GHCR 後續銜接、安全線上備份及每日主機備份整合，README 已加入連結。

已讀 backend/AGENTS.md 與 writing-laravel-rust-apps/SKILL.md。環境無 Rust、Cargo 與鎖定版本框架套件，無法使用 docs-path.sh 或核對版本附帶文件；未推測或修改 Rust API。沿用既有 serve 用法，migrate --force 及 Session 環境設定仍須由 Claude 依鎖定版文件／來源與實際 HTTPS 測試確認，具體命令列於部署文件。Rust 1.99 與既有 CI 1.100.1 的鎖檔相容性也列為待驗證。

## 實際檢查

- npm --prefix desktop test：16 項通過。
- node scripts/check-standard.mjs：通過。
- node workspace-packages/engineering-standard/scripts/check.mjs：通過。
- sh -n deploy/entrypoint.sh：通過。
- git diff --check：通過。

Docker／Cargo／容器啟動、遷移、資料持久化、SQLite 備份還原、HTTPS Cookie、瀏覽器流程與每日備份排程皆未執行。不得將靜態檢查視為容器或正式部署驗收。無網路，未下載套件或驗證映像標籤可取得性。

Portal workspace-management 全域進度在本次可寫範圍外，未修改；交由派工者同步此任務索引與上述證據、限制，不記為已部署。建議提交訊息：`feat(POS-S008): 新增正式容器建置與同源部署設定`。
