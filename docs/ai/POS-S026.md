# POS-S026 後端：收銀員／店長／老闆三種權限

日期：2026-12-22。分支：`feat/POS-S026-roles-backend`（來自最新 origin/develop）。狀態：待程式審查與人工驗收；未 commit、push、開 PR、合併或發布。

## 這份紀錄給誰看

給審查者、PM 與接手工程師：說明這次新增了哪些角色與權限檢查、哪些既有行為刻意沒改，以及還需要本人決定的事項。

## 核對與範圍

已讀 AGENTS.md、docs/engineering.md、backend/AGENTS.md、工單 POS-S026（Portal 工作樹，唯讀）與設計稿 `POSRoles.dc.html`（權限矩陣、角色說明、員工清單）。開工時工作樹乾淨，無 `.codegraph/`。只做後端、契約與測試；未改前端、部署、依賴、Portal。

### 文件與程式落差（開工前核對）

1. 設計稿有「老闆」角色、權限表「只有老闆能改」；程式 `users:create` 只接受 manager／cashier，既有測試還明確斷言 owner 無效。
2. 設計稿收銀員只用 4 位數 PIN、不能用帳密；後端目前所有角色都用帳號密碼登入，沒有 PIN 能力（POS-S037 只有前端）。本工單未處理。
3. 設計稿權限表可由老闆點選切換並儲存、同步到收銀機；工單只寫「角色權限模型與授權檢查」。本次只實作設計稿的**預設值**，固定寫在程式中，不提供修改。
4. 設計稿老闆為「全部權限」；但既有 `/pos-manager` 只放行 manager，班次 API（`/pos-shifts*`）只放行 cashier／manager，`can_access_shift` 測試也斷言 owner 被拒。本次**未改**，列為待決定。
5. 「大額折扣、發票作廢與折讓、開錢櫃」收銀員為「需店長授權」，目前後端沒有店長授權流程，也沒有這些功能的 API。
6. 同一設計稿頁面的「小額折扣門檻」（POS-15）不在本工單範圍。
7. `docs/deployment/docker.md`、`desktop/vite.config.ts`、`deploy/Caddyfile` 的後端代理清單只有 `/pos-session`、`/pos-manager`、`/pos-protected`；既有 `/pos-shifts` 與本次 `/pos-permissions` 都不在代理清單中，前端經代理呼叫會失敗。屬部署／前端範圍，未修改。
8. `docs/development-log.md` 第 31、137 行仍寫只有 manager／cashier，屬歷史紀錄，未改；README 已更新。

## 實作

- `backend/src/permissions.rs`（新檔）：`Role`（cashier／manager／owner，只接受完全相符的小寫字串）、`Permission`（17 項，代碼、分組、名稱照設計稿順序）、`Access`（allowed／manager_approval／denied）、`access()` 查表、`authorize(user, permission)`（只有 allowed 才通過，其餘回 403；需店長授權的操作要由各功能自行實作授權流程）、`summary()` 輸出清單。後續功能（例如 POS-S024 刪除商品限老闆）可直接呼叫 `authorize(&user, Permission::DeleteProductsAndCategories)`。
- `backend/src/http/handlers/pos_permissions.rs`（新檔）：`GET /pos-permissions`，回傳登入者角色與 17 項權限；未登入 401；資料庫角色不是三種之一回 403。
- `users:create`：可建立 `owner`；提示與錯誤訊息改為「owner、manager 或 cashier」。
- 單行接線：`src/lib.rs`、`src/http/handlers/mod.rs`、`src/routes/web.rs`（以完整路徑引用，避免改 import 行，減少與 PR #25／#26／#27 衝突）。
- `docs/api/openapi.json`：新增 `/pos-permissions` 與 `Role`、`PermissionEntry`、`RolePermissions` schema；更新 `User.role` 說明。
- README 帳號建立步驟補上 owner。

### 權限表（設計稿預設值；A 允許、R 需店長授權、X 不可）

| 代碼 | 名稱 | 收銀員 | 店長 | 老闆 |
| --- | --- | --- | --- | --- |
| checkout | 結帳收款 | A | A | A |
| hold_orders | 掛單、取消掛單 | A | A | A |
| small_discount | 小額折扣（門檻內） | A | A | A |
| large_discount | 大額折扣（超過門檻） | R | A | A |
| invoice_void_allowance | 發票作廢與折讓 | R | A | A |
| open_cash_drawer | 開錢櫃（不交易） | R | A | A |
| close_own_shift | 日結本班 | A | A | A |
| force_close_shift | 強制關班 | X | A | A |
| approve_clock_correction | 核准打卡更正 | X | A | A |
| backoffice_login | 登入後台（帳號密碼） | X | A | A |
| view_store_revenue | 看本店今日營收 | X | A | A |
| cross_store_reports | 跨店報表與匯出 | X | X | A |
| edit_prices_and_listing | 改價格、上下架 | X | A | A |
| delete_products_and_categories | 刪除商品與分類 | X | X | A |
| manage_invoice_tracks | 發票字軌管理 | X | A | A |
| manage_staff | 管理員工、重設 PIN | X | A | A |
| adjust_permissions | 調整權限與折扣門檻 | X | X | A |

## 既有 API／行為影響

| 項目 | 影響 |
| --- | --- |
| `users:create`（CLI） | **有變更**：新增接受 `owner`；互動提示文字改為「角色（owner 老闆／manager 店長／cashier 收銀員）」；錯誤訊息改為「角色必須是 owner、manager 或 cashier。」 |
| `tests/local_login.rs` | **改了既有斷言**：提示文字同步；原「owner 為無效角色」改為 admin／OWNER／空字串無效、owner 有效。因工單本身要求新增 owner，原斷言必然不再成立。 |
| `GET /pos-session`、`POST /pos-session` | 程式未改；owner 帳號可登入，回傳 `role: "owner"`（原本就不檢查角色）。 |
| `GET /pos-manager` | 未改：owner 仍回 403（有測試鎖住）。 |
| `/pos-shifts*` 六個端點 | 未改：owner 仍回 403（有測試鎖住 `POST /pos-shifts`）。 |
| `GET /api/demo`、`demo:reset` | 未改：示範帳號仍只有店長、收銀員。 |
| 資料庫 | 無 migration；沿用 `users.role` 字串欄位。 |

## 測試

新增 `backend/tests/permissions.rs` 共 9 項：權限表逐格對照設計稿、角色字串嚴格比對、`authorize` 對三種角色與未知角色的結果、三種角色呼叫 `/pos-permissions`、未登入 401、未知角色 403、回應符合 OpenAPI 列舉與必填欄位、CLI 建立 owner 並登入（以及無效角色被拒）、既有端點仍拒絕 owner。

### 實際驗證（backend 目錄，`PATH=~/.cargo/bin`、`CARGO_BUILD_BUILD_DIR=target/build`、`DB_CONNECTION=sqlite`）

| 指令 | 結果 |
| --- | --- |
| `cargo test --offline --locked` | 通過，共 60 項、0 失敗（新增 permissions 9 項） |
| `cargo clippy --offline --locked --all-targets -- -D warnings` | 通過，退出碼 0 |
| `cargo fmt --check` | 通過，退出碼 0（先以 `cargo fmt` 排版，只影響本次修改的檔案） |
| `node scripts/check-standard.mjs` | 通過：工程規範引用 0.2.1 一致 |
| `node workspace-packages/engineering-standard/scripts/check.mjs` | 通過：內容與格式檢查通過 |

未啟動任何常駐程序；未執行瀏覽器、前端或人工驗收。

## 待人決定（附建議）

1. **老闆能否使用既有店長授權與班次 API**（`/pos-manager`、`/pos-shifts*`）。建議：開放，老闆權限包含店長；可改為呼叫 `permissions::authorize`。需改既有 `can_access_shift` 測試斷言，應等 PR #25（會改同區域）合併後另開小工單處理。
2. **誰能查看完整權限表**（三個角色並列）。設計稿只寫「只有老闆能改」，沒寫誰能看。建議：店長與老闆可看、只有老闆可改；本次未新增此端點。
3. **老闆調整權限表與儲存、同步**。建議另開工單，加資料表存覆寫值，並沿用設計稿的固定格（登入後台對收銀員固定不可、結帳收款固定允許、調整權限固定只限老闆）。
4. **「需店長授權」的流程**（店長 PIN 當場授權）。建議與 POSDiscountAuth 設計稿一起另開工單；在那之前 `authorize` 對 R 一律回 403。
5. **示範站是否加老闆帳號**。會改 `/api/demo` 回應與 demo 重置；建議等前端後台頁面完成再加。
6. **代理清單補 `/pos-permissions`（及既有 `/pos-shifts`）**。建議由前端／部署工單一併處理。

## 交接

Portal 全域索引與工單留言不在本工作樹可寫範圍，交派工者同步。下一步：本人審查待決定事項後，再由後續工單處理老闆存取既有 API 與權限調整功能。
