# POS-S036 後端：員工 4 位數 PIN 快速登入

日期：2026-12-23。分支：`feat/POS-S036-pin-login-backend`，疊在 PR #28（POS-S026 三種權限）之上，**須先合併 #28**。狀態：待程式審查與人工驗收；未 commit、push、開 PR、合併或部署。

## 這份紀錄給誰看

給審查者、PM、前端（POS-S037）與接手工程師：說明 PIN 登入怎麼運作、防猜測的規則、誰能管理 PIN，以及需要本人決定的事項。

## 做了什麼

只含後端與 SQLite，沒有前端畫面。

| API | 用途 |
| --- | --- |
| `POST /pos-pin-session` | 以帳號（`email` 欄位）與 4 位數 PIN 登入；查詢與登出沿用 `/pos-session` |
| `PUT /pos-staff/{user}/pin` | 設定或重設 PIN，一併解除鎖定 |
| `DELETE /pos-staff/{user}/pin-lock` | 解除鎖定，不改 PIN |
| `POST`／`DELETE /pos-staff/{user}/deactivation` | 停用／復職 |

### 鎖定規則（設計稿 `POSPinLogin.dc.html`：錯 5 次鎖定 5 分鐘）

- 連續錯 5 次，第 5 次起回應 423 並附 `locked_until` 與 `Retry-After`。鎖定中即使 PIN 正確也不放行，再試不會延長鎖定；到期後重新計 5 次。
- 次數存在資料表 `pin_login_attempts`，重新啟動不歸零。
- 每次嘗試先在資料庫交易內扣掉一次機會，才比對 PIN；並行送出也只比對得到 5 次。PIN 正確後會再確認一次，比對期間若已停用、重設或被其他嘗試鎖定，仍不放行。
- 帳號不存在、未設定 PIN、老闆、未知角色、已停用：回應內容、次數與鎖定都和「PIN 錯誤」相同，並花一次相同成本的雜湊時間。因此不存在的帳號也會有嘗試紀錄，24 小時沒有再嘗試就清除。
- 解除方式：等 5 分鐘、店長或老闆解鎖、重設 PIN。鎖定只影響 PIN，本人仍可用帳號密碼登入。
- 另有同一來源每分鐘 5 次的限制（429），沿用既有密碼登入的數值。

### PIN 保存

使用框架的 bcrypt（`laravel::hash`）存於 `users.pin`；`User` 序列化不含 PIN。輸入型別用框架的 `Password`，除錯輸出會遮蔽；表單驗證失敗時也不會把 PIN 暫存到工作階段。設定時拒絕四碼相同或連續數字。

### 權限與舊工作階段

- 沿用 #28 的「管理員工、重設 PIN」權限。店長只能管理收銀員；老闆可管理店長與收銀員；沒有人能透過 API 管理其他老闆。店長可設定與解鎖自己，任何人都不能停用自己。#28 沒寫「能管理哪些人」，這是本次採用的保守規則。
- PIN 登入後保留原角色，但「後台」分組權限一律拒絕（設計稿：看報表、改價格請用帳號密碼登入後台）。所以重設 PIN、解鎖、停用都要用帳號密碼登入。檢查集中在 `permissions::authorize`，後續功能只要呼叫它就會套用。
- 登入沿用框架的登入流程，會更換工作階段識別碼。
- 重設 PIN：以舊 PIN 登入的工作階段在下一次請求失效；以密碼登入的不受影響。
- 停用：PIN 與密碼都不能登入，既有工作階段立即失效，復職後也不恢復（需 `SESSION_DRIVER=database`，目前本機範例與部署設定皆是）。

### 主要檔案

`backend/src/actions/pin_login.rs`（計次、鎖定、比對）、`backend/src/actions/staff.rs`（管理規則）、`backend/src/http/middleware/pin_session.rs`、`backend/src/models/user.rs`（`ActiveUsers` 只找在職員工）、`backend/src/permissions.rs`、`backend/database/migrations/2026_12_23_000000_add_pin_login.rs`、`backend/tests/pin_login.rs`、`docs/api/openapi.json`。

### 示範重置

`demo:reset` 會清除 `pin_login_attempts`，並重建帳號，PIN 與停用狀態一併清空。示範帳號**不預設 PIN**；`users:create` 建立的帳號也沒有 PIN。

## 測試

在 `backend` 目錄執行，編譯目標與中間產物都放在獨立暫存資料夾，已確認框架套件重新編譯，用完已刪除。

| 指令 | 結果 |
| --- | --- |
| `cargo test --offline --locked --jobs 3 -- --test-threads 3` | 77 項通過、0 失敗（新增 PIN 15 項、示範重置 1 項） |
| `cargo clippy --offline --locked --all-targets -- -D warnings` | 通過 |
| `cargo fmt --check` | 通過 |
| `node scripts/check-standard.mjs`、`node workspace-packages/engineering-standard/scripts/check.mjs` | 通過 |

- 併發測試使用真正的 SQLite 檔案：24 個請求同時送出，只有 4 個回報剩餘次數、20 個被鎖定，另以新的應用程式驗證重啟後仍鎖定；連跑 8 次皆通過。暫時拿掉交易保護時，24 個全部通過比對、測試失敗，證明測得到問題；之後已還原。
- 回應時間以 bcrypt 12 粗測（除錯版、每種 24 次）：有 PIN、未設定、不存在的中位數為 931、902、912 毫秒，範圍互相重疊。樣本少，只能說沒有看到明顯差異，不是統計證明。
- 未執行：瀏覽器、前端串接、經 Caddy 代理的實測、遠端 CI、人工驗收。

## 限制與疑慮

1. **設計稿的鎖定強度有限**：5 次／5 分鐘等於每個帳號一天最多約 1,440 次；一萬種組合持續猜，約 7 天可試完，平均約 3.5 天。見待決定 1。
2. **惡意鎖定**：知道帳號的人可以反覆觸發 5 分鐘鎖定。不會永久鎖死，也擋不住密碼登入，但 PIN 會持續不便。
3. **還沒有員工清單 API**：前端登入頁要列員工、後台要取得員工編號，都需要它。見待決定 2。
4. **代理清單**：`deploy/Caddyfile` 與 Vite 代理尚無 `/pos-pin-session`、`/pos-staff`（既有 `/pos-shifts`、`/pos-permissions` 也沒有），前端串接前要補。
5. **公開示範站**：任何人都能用示範店長停用示範收銀員，要等下次重置才恢復。
6. `/pos-manager` 與班次 API 是收銀機上的操作，店長以 PIN 登入仍可使用。其他未合併分支若自行比對角色、沒有呼叫 `permissions::authorize`，不會套用 PIN 限制，合併時要檢查。
7. 設定、解鎖與停用沒有稽核紀錄。

## 待本人決定

1. **是否加強鎖定**。目前照設計稿。建議：多次鎖定後逐次延長，仍保留店長解鎖。
2. **登入頁的員工清單給誰看**。公開列出會洩漏姓名與帳號。建議：只給已配對的收銀機；配對完成前先由員工輸入帳號。
3. **重設方式**。設計稿 `POSRolesMobile` 是系統產生臨時 PIN、畫面顯示一次、本人首次登入必改；這與「回應不可出現 PIN」衝突。目前由店長輸入新 PIN。建議：保留店長輸入，另開工單做首次登入必改。
4. **店長能否管理其他店長**。目前不行，由老闆處理。建議維持。
5. **示範站是否提供 PIN**。目前不提供。建議前端完成後，只在示範模式由 `demo:reset` 設定。

## 交接

前端 `desktop/src/pinLogin.ts` 可對應：422 的 `remaining_attempts`、423 的 `locked_until`；PIN 要以字串傳送，保留開頭的 0。與 #25、#26、#29 等分支合併時，`demo_reset.rs`、`routes/web.rs`、`handlers/mod.rs`、`openapi.json` 可能衝突，兩邊新增的內容都要保留。Portal 全域進度交派工者同步。
