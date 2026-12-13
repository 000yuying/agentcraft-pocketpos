# POS-S017：前端高保真改版（規格與實作）

日期：2026-12-13。狀態：前端實作與自動檢查完成，待 Code Review 與人工驗收。分支 `feat/POS-S017-frontend-redesign`，從 origin/develop（deaf297）建立獨立 worktree。

## 目的

依本人核准的高保真畫板改版收銀台：B 方案 Logo、淺色冷調中性／深色近黑新配色（預設淺色）、放大的連線狀態、付款方式分頁（現金／信用卡／行動支付，只做介面與狀態）、數字鍵盤、快速金額與收據預覽。保留既有現金結帳、找零不足、保存與離線結帳流程。

## 文件

- 規格：[docs/design/POS-S017-frontend-redesign.md](../design/POS-S017-frontend-redesign.md)
- 畫板參考：`docs/design/hifi/`（PocketPOSHiFi、Light、Dark 包裝檔與 Logos）
- `docs/design/brand.md` 已註明配色由本規格取代

## 進度

- [x] 規格與對比度實算（Python，WCAG 公式）
- [x] 前端實作
- [x] 單元測試、建置與交接紀錄（瀏覽器及人工驗收未執行）

## 本次實作與驗證

- 新 Logo／favicon、淺深 token、導覽 SVG、連線膠囊、分類數量、商品徽章、帳單縮圖、付款分頁、快速金額、數字鍵盤、找零／還差與收據預覽已實作。
- `payment.ts` 只處理鍵盤與介面狀態；沒有新增金流請求，交易與登入等既有模組未修改。實收不足仍交由既有 `makeReceipt` 拒絕並保留帳單；成功保存後才清空並呈現收據。
- 手機模態保留焦點移入、Tab 圈限、Esc／背景關閉、焦點還原與背景 inert；完成結帳後可從「查看收據」重開。
- `npm --prefix desktop test`：25／25 通過（原有 20 項保留，新增 5 項付款規則測試）。
- `npm --prefix desktop run build`：vue-tsc 與 Vite 通過。
- `node scripts/check-standard.mjs`、`node workspace-packages/engineering-standard/scripts/check.mjs`：通過；只代表規範引用與內容一致。
- `git diff --check`：通過。
- 未執行 `test:local`：本次沒有啟動服務，也沒有提供測試店長帳密；未宣稱瀏覽器尺寸、觸控與實際離線流程已驗收。
- 規格差異：帳單品項採兩列配置，容納放大至 44px 的步進按鈕；其餘依規格實作。深色停用色、淺色焦點色、非現金說明與不足時可收款均以規格優先於畫板。
- Portal 全域進度不由本任務修改，由派工的主代理統一更新。

## Code Review 後修正與瀏覽器檢查（2026-12-13）

- 修正：帳單為空時隱藏現金區（實收欄、快速金額、鍵盤），避免 900px 高的桌機畫面把收據預覽擠到看不到；規格第 7 節同步。
- 瀏覽器煙霧檢查：以 `vite preview` 提供建置產物，Playwright（Chromium）攔截 `/pos-session` 回傳假店長、`/api/demo` 回 404，不連後端。1440／1280／768／390px 淺深色共 8 組：無水平捲軸、無頁面錯誤、可見按鈕與輸入框皆 ≥44px；鍵盤輸入 5、00 得實收 500、找零 $290；離線時信用卡停用；連線選信用卡時收款鈕為「信用卡尚未開放」且帳單內沒有任何輸入欄；實收 1 元時出現含「足額」的錯誤；足額後唯一 status 訊息與收據預覽出現。系統偏好深色、未手動選擇時登入頁為淺色。
- 這只是畫面煙霧檢查，交易保存走的是瀏覽器 IndexedDB；沒有真實後端登入、店長授權與備份還原，`npm run test:local` 未執行（需要測試店長帳密與啟動中的前後端）。
