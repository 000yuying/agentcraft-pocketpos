# POS-S007 面試作品 README

日期：2026-12-08。分支：feat/POS-S007-readme。範圍：僅文件，保留私人 Repository，未修改程式碼、測試或設定，未新增套件。

## 交付

- 根 README 改為面試作品說明，依需求列出用途、功能、技術棧、附實作路徑的亮點、截圖預留、本機啟動、測試及限制。
- 原 README 全文保留於 docs/development-log.md，與本輪開始時 HEAD:README.md 逐位元組核對一致，未刪除資訊。
- 功能與啟動資訊依 desktop/src、backend/src、環境範例、本機啟動器及 CI 核對。明列離線冷啟動、同步、原生封裝與正式部署尚未完成。
- 截圖僅預留 docs/images/ 圖片連結，未產生圖片。

## 驗證

- `node scripts/check-standard.mjs`：通過，0.2.1 引用一致。
- `node workspace-packages/engineering-standard/scripts/check.mjs`：通過，內容與格式一致。
- `git diff --check`：通過。
- README 相對連結存在性檢查通過，依需求預留的截圖除外；新增作品說明未含帳密或本機絕對路徑。
- 本輪為文件修改，未執行產品測試、啟動服務或重新驗證既有產品驗收結果。

## 交接

待本人審查文件；未嘗試 Git commit，未推送、合併或發布。建議 commit：`docs(POS-S007): 重寫面試作品說明並保留開發紀錄`。

Portal workspace-management 全域進度位於本次可寫範圍外，本輪未修改；請派工者同步 POS-S007 文件交付、規範檢查通過與待人工審查的索引，不將此任務視為產品功能或部署完成。
