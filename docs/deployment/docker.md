# POS-S008：正式環境容器化

已於 2026-12-09 本機實測（Docker，arm64）：backend 映像 158MB、web 映像 62.9MB；migrate 結束碼 0 後 app 健康、web 啟動；以正式 Host 經 Caddy 存取 `/`、`/login`、`/api/version`、`/pos-session`、`/up` 回 200，`/docs` 回 404；Cookie 帶 `Secure; HttpOnly; SameSite=Lax`（XSRF-TOKEN 可由前端讀取）；CSRF 通過、錯誤密碼 422、正確密碼登入 200；容器 uid 10001；SQLite `.backup` 後 integrity_check 為 ok。實測發現後端只接受 APP_URL 主機名稱，健康檢查已改帶對應 Host。部署主機為 x86，CI 需指定 `--platform linux/amd64`。既有本機啟動、APP_PORT／API_PORT 與 CI 保持原樣。

## 同源入口與映像

採方案 (b)：Caddy 提供 Node 22 建置的 desktop/dist，Rust 僅提供既有後端。相較於在後端加入 SPA 靜態路由，此方案不需變更框架路由及 Inertia fallback，代價是多一個小型代理容器與一份路徑設定。

Vite proxy 的完整清單是 `/pos-session`、`/pos-manager`、`/pos-protected`；Caddy 全數代理並加入 `/api`、`/api/*` 與既有 `/up`。`/login`、`/` 及其他 SPA 網址由前端處理。`/docs` 及其子路徑明確回應 404，避免落入 SPA；後端原有 production 判斷也不註冊 Swagger 路由。

Caddy 保留 Host、Origin、Cookie 與 CSRF 標頭，不改寫路徑；上游協定標頭固定為 https，僅供此 HTTPS Tunnel 拓樸。既有後端 `/pos-protected` 的本機絕對 Location，由代理精確比對 loopback 網址後改為相對路徑，因此導向公開同源首頁。無須放寬 CORS。瀏覽器沿用 same-origin credentials 與 X-XSRF-TOKEN，Session Cookie 應為 Secure、HttpOnly、SameSite=Lax，XSRF-TOKEN 則必須可由前端讀取。正式 Cookie 行為仍須以 HTTPS 實測。

Dockerfile 有兩個執行目標：`backend` 使用 rust:1.99-bookworm、Cargo.lock 及 `cargo build --release --locked`；`web` 使用 caddy:2-alpine。Node 22 與 Rust 建置工具不進入執行映像。Debian slim 後端保留動態函式庫、CA、curl 健康檢查及 sqlite3 備份工具；兩個容器皆為 UID/GID 10001，內部 HTTP 固定 8080。前端建置另複製 Vite 使用的 scripts；後端編譯另複製 include_str! 所需的 OpenAPI 與預設埠號。Migration/schema 由既有 Rust 巨集編入執行檔。

只有 web 發布 `127.0.0.1:${APP_PORT:-8130}:8080`；app 不發布埠。主機上的 cloudflared origin 指向 `http://127.0.0.1:8130`，公開端使用 HTTPS 並保留公開 Host，主機不開 80/443。如果 cloudflared 本身在容器內，需另接相同 Docker 網路並指向 `http://web:8080`，容器的 localhost 不是主機。此任務不管理 Tunnel 憑證。

## 環境與啟動

需 Docker Compose 2.24.0 以上（env_file.required 與完成條件）。從 Repo 根目錄執行：

```sh
cp deploy/.env.example deploy/.env
chmod 600 deploy/.env
openssl rand -base64 32
```

將輸出加上 `base64:` 前綴填入 deploy/.env 的 APP_KEY，並設定實際 HTTPS APP_URL；沒有預設帳密或 Token。APP_KEY 必須固定並另行安全備份，不能每次啟動重建。deploy/.env 已忽略，不會複製到映像；後端透過 env_file 讀取祕密，entrypoint 拒絕空白 APP_KEY／非 HTTPS APP_URL。不要公開 Compose 展開設定或容器環境。

Compose 固定 production、APP_DEBUG=false、SESSION_DRIVER=database、CACHE_STORE=database、SESSION_SECURE_COOKIE=true、SESSION_SAME_SITE=lax。資料庫固定 `sqlite:///data/database.sqlite?mode=rwc`，掛載具名 sqlite-data volume；新 volume 由映像內 /data 的 UID/GID 初始化。若改掛既有 volume 或 bind mount，須由管理者先確保 UID 10001 可寫，包含 SQLite journal／WAL／SHM 所需的目錄權限。勿同時啟動多份 app 或 migrate 寫入遷移。

APP_PORT 只控制主機入口，後端容器不沿用本機埠號設定。Compose 插值僅用 APP_PORT，shell 同名變數會優先，執行前請清除以免誤用；祕密不透過 Compose 插值取得。

```sh
docker compose --env-file deploy/.env -f deploy/compose.yaml build
docker compose --env-file deploy/.env -f deploy/compose.yaml up -d
docker compose --env-file deploy/.env -f deploy/compose.yaml ps -a
docker compose --env-file deploy/.env -f deploy/compose.yaml logs migrate app web
docker compose --env-file deploy/.env -f deploy/compose.yaml run --rm --no-deps app users:create
```

migrate 使用相同後端映像執行一次性 `migrate --force`，結束碼 0 才啟動 app；app 的 `/api/version` 健康後才啟動 web。遷移失敗不啟動新服務；更新時先停止 app/web 並備份，再用 `up -d --force-recreate` 重新建立服務，確保新版本遷移重跑。此單機程序有停機時間，不宣稱零停機。帳號透過互動 CLI 自選，勿將密碼放進命令列。`down` 保留 volume；勿對正式資料執行 `down --volumes`。

將來 CI 推送私人 GHCR 後，把 compose 兩種映像換成已審查的固定版本／digest，移除 build，使用 `pull` 與 `up -d --no-build --force-recreate`；migrate 和 app 必須使用相同後端版本。私有 registry 登入由主機另行管理。本任務未修改 CI 或推送映像。

## SQLite 與每日備份

後端僅保存帳號、Session 等資料；交易仍在每個瀏覽器 IndexedDB。更換公開來源網址不會搬移瀏覽器交易，部署前須由店長匯出交易備份。伺服器 SQLite 備份不能取代這項操作。

SQLite 執行中不可直接複製 database.sqlite：journal/WAL 可能尚有資料。主機每日備份工作應先執行以下線上備份，再複製完成的獨立快照；此指令由 app 使用同一 SQLite volume 執行，備份目錄不對 HTTP 開放：

```sh
mkdir -p deploy/backups
chmod 700 deploy/backups
docker compose --env-file deploy/.env -f deploy/compose.yaml exec -T app sh -eu -c '
  umask 077
  mkdir -p /data/backups
  sqlite3 /data/database.sqlite ".timeout 10000" ".backup /data/backups/daily.sqlite"
  test "$(sqlite3 /data/backups/daily.sqlite "PRAGMA integrity_check;")" = ok
'
docker compose --env-file deploy/.env -f deploy/compose.yaml cp app:/data/backups/daily.sqlite deploy/backups/daily.sqlite
chmod 600 deploy/backups/daily.sqlite
```

排程必須檢查每步結束碼，只封存本次成功快照，以時間命名並納入主機每日加密異地備份及保留政策；固定 daily.sqlite 是工作檔，不是歷史保存。APP_KEY 與部署設定另行安全備份。定期在隔離 volume 演練還原：停止 app/web、備份現況，以一致快照取代資料庫並清除舊 WAL/SHM，確認擁有者 10001，再執行遷移與驗證登入。不要在執行中的資料庫上覆寫還原。

## Claude 沙箱外驗證清單

本輪無網路、Rust 工具鏈或 Docker，以下皆未執行，不能視為正式部署核准。特別是 Repo 既有 CI 使用 Rust 1.100.1；此任務依要求用 1.99，必須確認鎖檔所有相依的 MSRV，失敗時回報並討論版本，不可自行更新 Cargo.lock。

先取得鎖定版本文件，核對 session.md、configuration.md、console.md、migrations.md 與相關設定原始碼，確認 SESSION_SECURE_COOKIE／SESSION_SAME_SITE、APP_KEY 格式、serve 及 migrate --force 的支援：

```sh
(cd backend && cargo fetch --locked)
(cd backend && sh .agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh)
(cd backend && cargo test --locked)
(cd backend && cargo fmt --check)
(cd backend && cargo clippy --all-targets --locked -- -D warnings)
docker compose --env-file deploy/.env -f deploy/compose.yaml config --quiet
docker compose --env-file deploy/.env -f deploy/compose.yaml build --pull
docker compose --env-file deploy/.env -f deploy/compose.yaml run --rm --no-deps --entrypoint caddy web validate --config /etc/caddy/Caddyfile --adapter caddyfile
docker compose --env-file deploy/.env -f deploy/compose.yaml up -d
docker compose --env-file deploy/.env -f deploy/compose.yaml ps -a
docker compose --env-file deploy/.env -f deploy/compose.yaml exec -T app id
docker compose --env-file deploy/.env -f deploy/compose.yaml exec -T web id
curl --fail http://127.0.0.1:8130/api/version
curl --fail http://127.0.0.1:8130/login
curl -i http://127.0.0.1:8130/docs
curl -i http://127.0.0.1:8130/docs/openapi.json
```

逐項核對：migrate 為 Exited(0)、app/web healthy、兩者 UID 10001、僅 web 的 loopback 埠發布、首頁與實際 JS/CSS/商品照片成功載入、文件端點 404。健康檢查只證明 HTTP 及版本路由可用，不能證明資料庫、登入或靜態檔完整。

透過真實 HTTPS Tunnel 用瀏覽器驗證登入／登出、錯誤帳密、缺 CSRF 為 419、店長 200／收銀員 403、Session HttpOnly/Secure/SameSite=Lax 與 CSRF Cookie 可讀、受保護頁面不跳 loopback。檢查無詳細錯誤頁及 Swagger 資產。loopback HTTP curl 無法證明正式 Secure Cookie 行為。完成一次建立帳號、重建容器後仍可登入、SQLite 線上備份 integrity_check 與隔離還原演練；備份工作必須實際納入主機每日排程。未經人工確認不得合併或發布。
