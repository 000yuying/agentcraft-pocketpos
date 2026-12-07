# pocketpos

本專案用途與 Agent 協作開發紀錄見 docs/ai/POS-S002.md。既有私人 Repository、任務編號與 spikes 試作保留；產品尚未完成。

目前採用方向：Laravel Rust v0.2.0、Rust 1.100.1、SQLite。實際初始化位於 backend/；[決策及驗證](docs/adr/framework-initialization.md)列出成功項目與限制。舊候選說明屬歷史，已由本次人工指定取代。

操作方式見 backend/README.md；開發前先閱讀 AGENTS.md，涉及官方框架 API 時主動讀取附帶的 Agent Skills 與版本文件。

POS-S003 已新增可操作的本機結帳流程，操作及限制見 [桌面前端說明](desktop/README.md)。瀏覽器 IndexedDB 保存與正式後端分離；本輪不是原生封裝或同步驗收完成。
