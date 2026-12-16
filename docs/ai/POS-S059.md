---
ticket: POS-S059
branch: feat/POS-S059-lucide-fonts
status: 待審（未 commit）
scope: 圖示改 Lucide、自帶 Inter／JetBrains Mono 字型；移到新 develop 後重新驗收
based_on: POS-S055 第三輪未提交修改（見 POS-S055.md「圖示與字型修正」）
tests: npm test 34 項通過；build（vue-tsc＋vite）通過；兩項規範檢查通過
open_items: POS-S037 PIN 登入頁尚未合併進 develop；中文字型待套件核准；Portal 全域進度待同步
---

# POS-S059 Lucide 圖示與自帶字型收尾

## 做了什麼
- 沿用 POS-S055 第三輪修改（Lucide 具名匯入、1.8 筆畫、aria-hidden；Inter、JetBrains Mono 本機字型與授權；Fraunces 已移除），確認在目前 develop 之上仍完整。
- 新增：金額、數字鍵、交易編號改用 JetBrains Mono（設計畫板的 PocketPOSCheckoutTW、PocketPOSHistory 以等寬字呈現編號與金額）。
- 修正：手機帳單以 Esc 關閉後焦點沒有回到「查看帳單」（主內容仍為 inert 時呼叫 focus）；`closeBill` 改為等下一個 tick 再歸還焦點。
- 目前 develop 沒有 POS-S037 的 PIN 登入頁（該分支尚未合併），因此未處理；現有登入頁只有 Sun／Moon 圖示，已是 Lucide。

## 驗證
- `npm --prefix desktop ci`、`npm --prefix desktop test`（34 項通過）、`npm --prefix desktop run build`（含 vue-tsc）通過；`node scripts/check-standard.mjs` 與工程規範 check 通過。
- Playwright（1440×1000、390×900，淺色與深色）：登入頁、收銀台（含手機帳單面板）、交易紀錄、備份還原、ui-kit；後端 API 以路由攔截模擬。
- 字型：Inter、JetBrains Mono 皆 loaded，無 404；中文使用系統字正常顯示。
- 載入 spinner 動畫為 ac-spin 1s；ui-kit 對話框 Esc 關閉且焦點回到觸發鈕；手機帳單 Esc 修正後焦點回到「查看帳單」。
- 觸控目標：收銀頁、帳單、交易紀錄、備份頁（手機）按鈕與輸入框均不小於 44px（檔案選取控制項除外）；桌面收銀頁亦無不足項。
- 原始碼掃描無文字符號圖示或 Emoji；僅品牌 Logo 保留自繪 SVG。

## 未完成
- 備份頁原生檔案選取控制項外觀未改。
- 中文字型待核准；POS-S037 合併後需再掃描新頁面。
