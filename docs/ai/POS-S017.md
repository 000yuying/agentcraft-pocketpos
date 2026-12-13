# POS-S017：前端高保真改版（規格與實作）

日期：2026-12-13。狀態：規格完成，實作進行中。分支 `feat/POS-S017-frontend-redesign`，從 origin/develop（deaf297）建立獨立 worktree。

## 目的

依本人核准的高保真畫板改版收銀台：B 方案 Logo、淺色冷調中性／深色近黑新配色（預設淺色）、放大的連線狀態、付款方式分頁（現金／信用卡／行動支付，只做介面與狀態）、數字鍵盤、快速金額與收據預覽。保留既有現金結帳、找零不足、保存與離線結帳流程。

## 文件

- 規格：[docs/design/POS-S017-frontend-redesign.md](../design/POS-S017-frontend-redesign.md)
- 畫板參考：`docs/design/hifi/`（PocketPOSHiFi、Light、Dark 包裝檔與 Logos）
- `docs/design/brand.md` 已註明配色由本規格取代

## 進度

- [x] 規格與對比度實算（Python，WCAG 公式）
- [ ] 前端實作
- [ ] 測試、建置與驗收紀錄
