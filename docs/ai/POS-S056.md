# POS-S056：UI 規範與現況盤點

日期：2026-12-15。狀態：文件完成，待本人審閱。僅修改文件；未安裝套件、未連外網、未切分支、未 commit／push、未寫 Portal。

## 異動檔案

- `AGENTS.md`：新增精簡版「UI 元件與圖示規範」（引用共用規範 docs/design/ui-components.md 0.9.0 起；技術組合表；過渡規則；四條重點摘要）。取代上一輪貼全文的版本。
- `docs/design/ui-inventory.md`：依目前程式（HEAD 2cd434b，已含 POS-S055 基礎元件與 `/ui-kit`）核對頁面、自製元件、圖示、字型與設計變數、Tailwind 衝突、分批遷移；抽查 App.vue 與 components/ui 行號相符。
- `docs/progress.md`：檔尾新增本工單一段，未改既有段落。

## 重點

- 目前未安裝 Tailwind、shadcn-vue、Reka UI、Lucide；Inter／JetBrains Mono 字型檔未自帶。技術組合為方向，非現況。
- 最先處理：核准套件版本並規劃 Tailwind layers；字型自帶；遷移 components/ui 自製元件；以 Lucide 取代 App.vue 與 UiAlert／UiState 等符號與自繪 SVG；手機帳單自製遮罩改 Dialog／Sheet。
- 遷移共六批，批次 3–5（登入外殼、收銀付款、交易與備份）影響業務功能，需特別回歸。

## 驗證

- `npm --prefix desktop test`：31 項通過、0 失敗。
- `npm --prefix desktop run build`（vue-tsc＋vite build）：通過。
- `node scripts/check-standard.mjs`：工程規範引用 0.2.1 一致。
- `node workspace-packages/engineering-standard/scripts/check.mjs`：0.2.1 內容與格式檢查通過。
- 本地快照為 0.2.1，尚無 docs/design/ui-components.md；AGENTS.md 已註明同步前以共用規範 Repo 為準。
- 未做瀏覽器、無障礙或 Tauri 原生封裝驗收。

## 待本人決定

核准套件版本；backend 骨架（React／Inertia、外連字型、Swagger UI）去留；快照何時同步至 0.9.0。

## 追加修正

- 本人 2026-12-15 追加決定：規範本文只放共用規範，專案不重複。AGENTS.md 段落縮為一句引用加本專案技術選擇，移除重點摘要、技術組合表與過渡規則重述。
