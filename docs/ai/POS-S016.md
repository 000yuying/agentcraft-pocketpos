---
task: POS-S016
branch: feat/POS-S016-screenshots
status: review
updated: 2026-12-13
completed:
  - 依 POS-S014 改版後的介面重拍 README 截圖 docs/images/checkout.png、receipts.png（1440×900、淺色主題，檔名與尺寸不變）
  - README「三、目前狀態與限制」的截圖說明改為已在 POS-S016 重拍
  - 另產出 Portal 用的三張截圖與預覽影片，放在派工者的暫存目錄，交由 Portal 任務處理（本 Repo 不收錄）
remaining:
  - Portal 素材替換需由 Portal 任務另行提交
  - 深色主題沒有截圖
verification:
  passed:
    - 本機實際啟動（前端 8138、後端 8139）並以 Playwright 操作拍攝，頁面錯誤與主控台錯誤為 0
    - 逐張目視檢查：淺色主題、只有示範帳號與示範商品、無錯誤訊息
    - node scripts/check-standard.mjs
    - git diff --check
    - gitleaks（origin/develop..HEAD）
  not_run:
    - 產品測試（本任務只換圖與改文件，未修改程式）
blockers: []
next_action: 本人審查 PR 後決定是否合併
---

# POS-S016：POS-S014 改版後重拍截圖

## 問題

POS-S014 調整了產品介面（例如商品價格改用正文色、品牌色只留給收款等操作），但 README 截圖仍是改版前拍的，POS-S015 已在 README 註明「截圖早於 POS-S014」。

## 拍攝方式

- 從 develop（66775d8）建立的 worktree 啟動：本機 8130／8131 已被其他工作使用，改用 `APP_PORT=8138`、`API_PORT=8139`。
- 本機沒有 Rust 工具鏈，後端改用本 Repo 的 `Dockerfile`（`--target backend`）從 worktree 建置映像，在容器內執行 `migrate --force`、`serve`；前端以 `npm --prefix desktop run dev` 啟動。
- 帳號：本機開啟示範模式並執行 `demo:reset`，只建立 `manager@test.com`／`cashier@test.com` 兩個示範帳號；共用密碼為當次隨機產生，未寫入任何檔案或文件。Vite 開發伺服器不代理 `/api/demo`，畫面不會出現示範站橫幅。
- 交易：只在拍攝用瀏覽器的本機儲存建立三筆示範現金交易（$130、$130、$325），沒有連到任何正式環境或金流。
- 拍攝後已停止本任務啟動的前端、後端容器，並刪除容器資料卷與暫存設定。

## 產出

| 檔案 | 內容 |
| --- | --- |
| `docs/images/checkout.png` | 收銀員登入後的收銀畫面：帳單有拿鐵 ×2、燻雞三明治、草莓蛋糕，合計 $325，實收 $500、找零 $175 |
| `docs/images/receipts.png` | 收款後的交易紀錄：成功訊息與「此裝置交易 ・ 3 筆」 |

## 限制

- 只拍淺色主題。
- Portal 用素材不在本 Repo，交由 Portal 任務處理。
