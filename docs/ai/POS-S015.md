---
task: POS-S015
branch: feat/POS-S015-readme
status: review
updated: 2026-12-13
completed:
  - README 開頭、「三、目前狀態與限制」與容器說明改為與公開示範站現況一致
  - 原本沒有編號的「公開示範模式」整理為「四、公開示範站」，分訪客試用與維運兩段；後續章節順延為五～七
  - 技術組成表「自動檢查」補上 release.yml 建置映像與手動部署
remaining:
  - README 截圖拍攝於 POS-S014 介面改版之前，本任務不重拍
verification:
  passed:
    - node scripts/check-standard.mjs
    - git diff --check
    - gitleaks（origin/develop..HEAD）
    - README 相對連結逐一確認檔案存在
  not_run:
    - 產品測試（本任務只改文件，未修改程式）
    - 實際連線示範站（網址不寫入文件）
blockers: []
next_action: 本人審查 PR 後決定是否合併
---

# POS-S015：README 與公開示範站現況對齊

## 問題

README 開頭與「三、目前狀態與限制」寫「只在本機示範、尚未部署」，但同一份 README 的「公開示範模式」段落、`.github/workflows/release.yml` 與 `backend/src/console/demo_reset.rs` 都顯示公開示範站已存在。該段落夾在第三與第四章之間沒有編號，技術組成表也沒有列出 release workflow。

## 修改

- 開頭說明本機執行與公開示範站兩種用法，並指向「四、公開示範站」。
- 「三、目前狀態與限制」：改寫上線狀態，容器說明改為「示範站使用這套容器部署、prod 尚未部署」，並註明截圖早於 POS-S014。
- 「四、公開示範站」：訪客試用步驟與注意事項（共用帳號、每小時重置、交易只存瀏覽器、登入限流）；維運說明（示範模式開關、`demo:reset`、可信代理、workflow_dispatch 選 dev 且限 develop）。主機設定指向 Infrastructure 的部署文件，不列私人路徑、網域或 Secret 值。
- 技術組成表補上 `release.yml`。
- 對照依據：`desktop/src/App.vue`（示範提示與角色按鈕文字）、`backend/src/config/demo.rs`（預設 60 分鐘、密碼 12 字元）、`backend/src/console/demo_reset.rs`、`.github/workflows/release.yml`。

## 限制

- 截圖未重拍，顏色與部分版面可能和 POS-S014 後的畫面不同。
- 示範站上線狀態依派工者提供的事實與程式碼判斷，本任務未實際連線確認。
