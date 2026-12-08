# POS-S005：觸控收銀台與商品插圖

日期：2026-12-07。狀態：介面實作完成，待瀏覽器及人工驗收；未提交、未推送、未合併、未發布。沿用已指定的唯一任務編號與 feat/POS-S005-ui-redesign 獨立工作目錄，開始修改前 Git 無未提交內容。

## 目的與修改

依已確認設計草稿實作三欄觸控收銀台、四類各五項商品與本地 SVG 插圖。新增單一 tokens.css 淺深色基準值、跟隨系統與本機保存的手動切換、搜尋分類、連線文字、快速現金與找零預覽。數量操作至少 48px，鍵盤焦點 2px。

登入改為置中卡片；保留登入、帳密標籤、撤銷後端登入與登出並鎖定。交易紀錄及店長備份還原移至獨立頁面，收銀員沒有備份入口。開發限制放入「關於此示範」。桌機帳單黏附右側，平板接在商品區後方，手機改底部導覽與接續帳單。

新增 catalog.ts、illustrations.ts、styles/tokens.css、styles/app.css、tests/catalog.test.mjs；修改 App.vue、checkout.ts 的商品目錄匯出、index.html、vite.config.ts、acceptance/local-checkout.mjs、desktop/README.md，新增 docs/design/brand.md 並更新 docs/progress.md。

checkout.ts 的 makeReceipt、totalOf、validateReceipt 原文保留；receipts.ts、backups.ts、session.ts 未修改。保留儲存後清空、數量上限、足額整數、唯一識別、5 MiB／10,000 筆、相同略過與衝突回滾，以及每次 authorizeManager 連線授權。沒有修改 backend 或 API 契約，沒有新依賴、外部字型或網路圖片。

## 實際執行與結果

| 指令 | 實際結果 |
| --- | --- |
| `npm --prefix desktop test` | 最終 14 項通過，原有 12 項保留；新增目錄與插圖 2 項 |
| `npm --prefix desktop run build` | Vue 型別檢查與 Vite 正式建置通過 |
| `npm --prefix desktop run test:local` | 啟動失敗：找不到 playwright；未執行瀏覽器旅程，未安裝套件 |
| `node --check desktop/acceptance/local-checkout.mjs` | 通過（僅語法） |
| `node scripts/check-standard.mjs` | 0.2.1 引用一致 |
| `node workspace-packages/engineering-standard/scripts/check.mjs` | 內容與格式檢查通過 |
| `git diff --check` | 通過 |

首次單元測試因 checkout.ts 匯出 catalog 時缺少 .ts 副檔名失敗，修正後全部重跑通過。正式建置沒有遇到沙箱寫入失敗，沒有繞過權限。規範檢查不等同全部架構或靜態分析。

瀏覽器腳本新增頁面切換及 POS_BASE_URL，保留實收不足、找零 65、重新整理、離線、重複識別、下載、相同略過、衝突整批回滾、新瀏覽器復原與水平溢出斷言；本輪未宣稱這些瀏覽器斷言通過。

## 草稿差異

完整列出甜點分類，補上搜尋與現金可見標籤、使用者與角色、系統連線文字、找零預覽及剛好鍵。所有控制項加大至 48px，帳單寬度與草稿的縮圖不同；沒有預填假交易。手機採商品後完整帳單，沒有抽屜。

## 未完成與交接

- 未執行：390／768／1280px 淺深六張瀏覽器截圖、手動鍵盤操作、axe-core 自動無障礙檢查（本環境未備妥）、瀏覽器回歸及人工驗收。
- 下一步由具有既有 Playwright／Chromium 的驗收環境啟動前後端，提供自選測試店長，執行 test:local 並補上截圖、鍵盤及角色／離線驗證；不得把型別檢查當成畫面驗收。
- Portal workspace-management 全域進度未更新：本次僅授權修改 desktop 與文件，Portal 不在可寫工作目錄內。交由派工者同步本文件的實際結果與驗收缺口，未寫入其他專案。
- 原生封裝、離線冷啟動、正式同步與退款仍非本次範圍；人工確認後才可合併與發布。

## 第二輪技術驗收修正（2026-12-07）

本節取代前文「平板接續帳單／手機無抽屜」的目前行為描述；前文測試結果保留為歷史。本輪開始已存在第一輪未提交變更，全部保留，仍在 feat/POS-S005-ui-redesign，未提交或推送。

- 桌機與平板改為 100dvh 外殼；頂列、分類、導覽與帳單付款區固定，商品區與帳單品項各自捲動。平板用 token 指定 64px 導覽及 280px 帳單，商品兩欄。
- 手機底部導覽上方新增件數／總額摘要與「查看帳單」。同一份帳單 DOM 在手機作模態面板，保留品項、實收及所有付款操作；開啟移入焦點、Tab 圈限、Esc／關閉按鈕／背景關閉，關閉還原焦點；背景 inert。儲存成功才關閉並顯示原成功訊息。頂列整理成標題／連線／圖示切換與搜尋兩列。
- PocketPOS 品牌改主色圓角 P 標誌，登入一致。快速金額與找零間距採 token，找零依待輸入／足額加上文字與狀態色。
- 拿鐵新增奶泡拉花、濃縮改小杯與碟子、檸檬茶改玻璃杯檸檬冰塊；三明治加入肉片生菜／蛋餡，手搖杯加入珍珠／茶葉。
- local-checkout.mjs 手機兩次交易都先開帳單，所有原斷言保留。本輪未抽出純函式，未新增鏡像實作的單元測試；交易、登入、備份規則模組未再修改。

本輪修改檔案：desktop/src/App.vue、desktop/src/styles/app.css、desktop/src/styles/tokens.css、desktop/src/illustrations.ts、desktop/acceptance/local-checkout.mjs、docs/ai/POS-S005.md、docs/progress.md。

| 檢查 | 本輪實際結果 |
| --- | --- |
| npm --prefix desktop test | 14 項通過 |
| npm --prefix desktop run build | Vue 型別與 Vite 建置通過 |
| node --check desktop/acceptance/local-checkout.mjs | 通過 |
| 兩項工程規範引用檢查 | 通過，僅代表規範一致性 |
| git diff --check | 通過 |
| npm --prefix desktop run test:local | 啟動失敗，專案無 playwright；旅程未執行 |
| 借用本機既有 Playwright 的隔離畫面檢查 | 對應瀏覽器版本未安裝；改指定既有 Chrome 仍 SIGABRT，未執行任何畫面斷言 |
| 第二輪截圖、手動鍵盤、axe、真實後端回歸 | 未執行；不得視為技術／人工驗收通過 |

沒有下載、安裝、連外或修改 backend／OpenAPI。既有 Vite 已在 1424 執行，本輪沒有另啟成功或停止該程序。Portal 全域進度仍因可寫範圍限制未更新，交由派工者同步本節實際結果。下一步須在可啟動瀏覽器的驗收環境重跑 390px 真實回歸，以及 390／768／1280px 淺深截圖、捲動與鍵盤驗收。


## 第三輪最後視覺修正（2026-12-07）

派工者於本輪指示確認：前兩輪桌機／手機瀏覽器回歸已由派工者實測通過；此為外部提供的驗收結果，不代表本輪修改後已重跑瀏覽器。開始時在 feat/POS-S005-ui-redesign，保留所有既有未提交內容。

- 平板 640–1023px 導覽寬度 token 由 64px 調為 80px，導覽標籤不換行；品牌只顯示 P 方塊，保留 PocketPOS aria-label。無帳單頁也使用相同平板欄寬。
- 共用頂列的連線狀態以 margin-inline-start:auto 推向右側，後接使用者與模式切換；各頁共用同一標記，切換按鈕最小寬高 48px。
- 手機摘要的合計及金額使用粗體 text-lg token；查看帳單使用 primary 樣式，空購物車時停用。
- 登入品牌方塊與品牌文字水平對齊；撤銷後端登入改文字型次要按鈕，保留名稱與至少 48px 高度，以 aria-describedby 關聯「離線登出後恢復連線時使用」。深色切換移至卡片右上角 48px 圖示按鈕，保留指定 aria-label。
- 有資料的交易卡片標記保留合計／時間、品項、實收／找零、info 色及文字狀態、text-muted 小字編號；補上標頭間距、合計 text-lg、時間小字及 datetime，品項與編號可換行，手機標頭垂直排列。未新增假交易資料。

本輪修改檔案：desktop/src/App.vue、desktop/src/styles/app.css、desktop/src/styles/tokens.css、docs/ai/POS-S005.md、docs/progress.md。

| 檢查 | 本輪實際結果 |
| --- | --- |
| npm --prefix desktop test | 14 項通過 |
| npm --prefix desktop run build | Vue 型別檢查與 Vite 正式建置通過 |
| node scripts/check-standard.mjs | 0.2.1 引用一致 |
| node workspace-packages/engineering-standard/scripts/check.mjs | 內容與格式檢查通過；僅代表規範一致性 |
| git diff --check | 通過 |
| 本輪瀏覽器、截圖及有資料卡片視覺驗收 | 未執行；本輪以標記與樣式檢查確認結構，仍需派工者核對畫面 |

僅修改表示層與交接文件，未修改交易、備份、登入、權限邏輯或 acceptance 腳本既有斷言，未修改 backend／OpenAPI。未連網、下載、提交、推送、合併或發布。Portal workspace-management 不在可寫範圍，本輪全域進度交由派工者依本節同步。

## 派工者技術驗收（2026-12-07，Claude）

由派工者在本 worktree 親自執行，取代前文「瀏覽器未執行」的狀態。後端以獨立暫存 SQLite（不進 Repo）在 127.0.0.1:8016 啟動，前端以 `POS_BACKEND_ORIGIN=http://127.0.0.1:8016 npm run dev -- --host 127.0.0.1 --port 1424` 啟動；測試店長與收銀員以 `users:create --password-stdin` 建立，密碼由環境變數傳入，未寫入 Repo。

| 檢查 | 實際結果 |
| --- | --- |
| `cargo fmt --check`、`cargo clippy --all-targets --offline --locked -- -D warnings` | 通過（backend 未修改） |
| `cargo test --offline --locked` | 15 項通過 |
| `npm --prefix desktop test` | 14 項通過 |
| `npm --prefix desktop run build` | 型別檢查與正式建置通過 |
| `npm --prefix desktop run test:local`（`POS_BASE_URL` 指向 1424，`PLAYWRIGHT_MODULE` 指向本機既有 Playwright） | 第二輪與第三輪修改後各跑一次，桌機與手機兩條旅程皆通過，所有原斷言保留 |
| 390／768／1280px 淺色與深色截圖 | 已拍攝並與草稿比對，存於 Repo 外本機路徑，不提交 |
| 實際結帳 | 1280px 加入 4 件（合計 280），按 $500 快速鍵，找零預覽 220，收款後顯示「交易已儲存在此裝置，找零 $220。」，交易紀錄頁出現 1 筆 |
| 收銀員登入 | 導覽列無「備份還原」入口 |
| 整頁橫向捲軸 | 六種尺寸 scrollWidth 等於視窗寬度 |
| 鍵盤 | Tab 可依序聚焦導覽按鈕（抽查）；完整手動鍵盤與 axe-core 自動檢查未執行（axe-core 未安裝） |

仍待：人工實機驗收、axe-core 無障礙檢查、Tauri 原生封裝與離線冷啟動。未合併、未發布。

## 追加：Rust 後端 Swagger 文件頁（2026-12-07）

沿用 `feat/POS-S005-ui-redesign`，開始時只有 `backend/resources/swagger-ui/` 為既有未追蹤內容。已核對其中 Swagger UI 5.36.0 的 CSS、bundle、LICENSE、NOTICE 與第三方授權檔，均與派工者提供的本機資產一致，沿用原檔；沒有複製 source map、使用 CDN、新增 crate 或下載套件。

新增 `backend/src/http/handlers/api_docs.rs`，由 `backend/src/app.rs` 使用框架路由設定傳入的組態判斷環境：僅非 production 註冊 `/docs`、`/docs/openapi.json`、CSS、bundle 與 initializer 五條 GET 路由。所有內容編譯時內嵌，規格回傳 `docs/api/openapi.json` 原文；production 不註冊並回應 404。README 補上 http://127.0.0.1:8014/docs。規格原有 `servers: /` 保留，同源「Try it out」沿用既有登入與 CSRF 規則；停用外部 validator。

契約測試及 OpenAPI 的 `x-route-contract-filter` 同步列出五條確切文件路由與排除理由：文件頁、靜態資源及規格本身不屬業務 JSON API；不排除整個 `/docs` 前綴，新增測試確認其他路徑或方法不會被隱藏。`api_docs` HTTP 測試檢查各資源原文及 MIME 類型、未知資源 404、production 五條路由皆 404 且未註冊。

首次測試因預設共用 build-dir 不可寫而失敗，改以 `CARGO_TARGET_DIR` 與 `CARGO_BUILD_BUILD_DIR` 指向 worktree 內的 backend/target 後可離線編譯，未修改 Cargo 設定。首次契約測試暴露註冊階段不能呼叫全域組態，已改用 `with_routing` 傳入的組態。

本輪實際驗證：

| 指令／檢查 | 結果 |
| --- | --- |
| `cargo test --offline --locked` | 18 項全部通過，含 2 項文件 HTTP 測試、2 項契約測試及原有 14 項 |
| `cargo fmt --check` | 通過 |
| `node scripts/check-standard.mjs` | 0.2.1 引用一致 |
| `node workspace-packages/engineering-standard/scripts/check.mjs` | 內容與格式檢查通過，僅代表規範一致性 |

未啟動常駐伺服器；本輪 Swagger 瀏覽器畫面及「Try it out」人工操作未驗證。未新增測試密碼檔案。未執行 git add、commit、push、合併或發布。Portal workspace-management 不在沙箱可寫範圍，全域索引須由派工者依本節同步，未修改其他專案。

最後檢查：`cargo clippy --all-targets --offline --locked -- -D warnings`、`node --check backend/resources/swagger-ui/swagger-initializer.js` 與 `git diff --check` 均通過。Clippy 同樣使用 worktree 內的 target／build-dir。差異已人工檢視，沒有新增憑證、測試密碼、環境檔或資料庫；未執行專用 secret 掃描，不宣稱完整敏感資料掃描。

## 追加：商品插圖改為實拍照片（2026-12-08）

本人已核准「全換」。前文提到的 SVG 插圖、illustrations.ts 與插圖測試為歷史紀錄，目前行為以本節為準。

- 照片來源：Unsplash（Unsplash License），原圖 800×800 由派工者準備；以 cwebp 縮為 480×480、品質 74、移除中繼資料，放在 `desktop/public/products/<商品 id>.webp`，每張 7–23KB，合計約 288KB。授權與攝影者見 [docs/photo-credits.md](../photo-credits.md)。
- 對應方式：catalog.ts 移除 `art` 欄位，新增 `productPhoto(id)` 回傳 `/products/<id>.webp`；20 項商品的 id 與照片檔名一一相符，沒有商品需要保留插圖備援。照片路徑不進入購物車／交易紀錄資料。
- 顯示：目前只有點餐格顯示商品圖（帳單、交易紀錄原本就沒有商品圖，本輪未新增）。`.photo` 統一 4:3（token `--ac-photo-ratio`，取代 `--ac-art`）、`object-fit: cover`，載入前以 tint 底色占位；img alt 為空，名稱以文字呈現。
- 刪除 `desktop/src/illustrations.ts`；插圖測試改為檢查 20 張照片路徑唯一、檔案存在、為 WebP 且不超過 100KB。

| 檢查 | 實際結果 |
| --- | --- |
| `npm --prefix desktop test` | 14 項通過 |
| `npm --prefix desktop run build` | Vue 型別檢查與正式建置通過，dist 內含 20 張照片 |
| 1423 預覽（Vite dev，cwd desktop/；後端 8014） | 未重啟即生效；以 qa@test.com 登入，20 張圖片皆載入成功、顯示尺寸一致（1440px 下 156×117）、object-fit 為 cover |
| 1440px 截圖 | 已拍攝並人工檢視，存於 Repo 外暫存路徑，不提交 |
| Rust 測試 | 未執行：本輪環境找不到 cargo；backend 未修改 |

觀感較不貼切的照片：鮮奶茶（較像冰拿鐵）、摩卡（較像熱可可）、檸檬紅茶（冰檸檬飲，看不出紅茶）。可日後替換，不影響程式。
