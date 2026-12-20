# POS-S055 基礎元件與配色交接

日期：2026-12-15。分支：`feat/POS-S055-ui-foundation`；起點 HEAD：`7b415f8`。未切換分支，未執行 commit、push、merge 或發布。狀態：待程式審查與畫面驗收。

## 範圍與檔案

依 `docs/design/foundation.md` 重寫 Vue 3／TypeScript 元件，沒有搬運設計稿 HTML、行內樣式或範本。規格是任務開始前即存在的未追蹤檔案，原樣保留；補查 PIN 設計稿的鍵帽尺寸、字級及 hover 數值，設計稿只讀。

| 檔案 | 修改內容 |
| --- | --- |
| `desktop/src/styles/tokens.css` | 補齊淺深色、字級、行高、圓角；修正錯誤色與深色分隔線 |
| `desktop/src/styles/ui.css` | 新元件樣式與展示狀態；所有配色均引用 `--ac-*` |
| `desktop/src/main.ts` | 開發模式 `/ui-kit` 動態入口；載入元件樣式 |
| `desktop/src/components/ui/UiButton.vue` | 主要、次要、44px 圖示、數字鍵、收款陰影、PIN 放大版、停用及載入 |
| `desktop/src/components/ui/UiInput.vue` | v-model、標籤、錯誤關聯、停用 |
| `desktop/src/components/ui/UiBadge.vue` | 一般、成功、警告、錯誤膠囊 |
| `desktop/src/components/ui/UiPanel.vue` | 面板 |
| `desktop/src/components/ui/UiNavigation.vue` | 付款分頁、84px 側欄、手機底部導覽；選取、停用、載入 |
| `desktop/src/components/ui/UiTopbar.vue` | 電腦 60px／手機 56px 頂列 |
| `desktop/src/components/ui/UiAlert.vue` | 警告、錯誤、資訊提示（圖示與文字並存） |
| `desktop/src/components/ui/UiState.vue` | 空狀態、骨架載入、離線、404、500；操作插槽 |
| `desktop/src/components/ui/UiDialog.vue` | 原生 dialog，720px、手機滿寬上限、Esc、原生模態焦點限制、關閉後回復焦點 |
| `desktop/src/components/ui/UiKit.vue` | 淺深並排展示、固定 hover／focus 樣本及實際互動 |
| `desktop/tests/ui.test.mjs` | 6 項 Node 內建測試，編譯真實 SFC 後由 Vue SSR 渲染；tokens 對比計算 |
| `docs/progress.md`、本文件 | 進度與交接 |

既有業務頁面沒有替換或重排，後端、交易規則、套件與鎖檔沒有修改。原有本機字型清單保留，沒有載入外部字型或圖片。基礎元件目前由展示頁使用；後續頁面工單再逐步導入。

## Tokens 逐項變更（淺色／深色）

既有同義變數優先保留，沒有改名。其餘配色已逐項與規格表比對，保持原值。

| 變數 | 最終值／設計稿依據 |
| --- | --- |
| `--ac-danger`（修改） | 淺色由 `#C42B2B` 改為規格主流 `#B42323`；深色維持 `#FF7B72` |
| `--ac-border`（修改） | 深色由 `#26292D` 改為 `rgba(255,255,255,.08)`；淺色維持 `#DFE3E8` |
| `--ac-brand-soft`（新增） | `#FFF1E8`／`#2A2018`，對應 brandSoft |
| `--ac-brand-text`（新增） | `#9A3412`／`#FFC08F`，對應 brandText |
| `--ac-info-bg`（新增） | `#E6F0FB`／`#10233D`，對應 infoBg |
| `--ac-pop`（新增） | `0 30px 70px -24px rgba(20,23,26,.38)`／`0 30px 70px -24px rgba(0,0,0,.8)` |
| `--ac-danger-bg`（新增） | `#FCEAEA`／`#391B1C`；規格未列錯誤淡底，為錯誤提示補值，搭配 danger 通過 4.5:1 |
| `--ac-mono`（新增） | `ui-monospace,SFMono-Regular,Consolas,monospace`；取代設計稿 JetBrains Mono，不下載字型 |
| `--ac-text-11/13/15/17/18/22/26/amount`（新增） | 分別 11／13／15／17／18／22／26／44px，取自規格；已有 12／14／16／20／24px 使用既有命名 |
| `--ac-leading-body/description`（新增） | 1.6／1.7，取自規格 |
| `--ac-radius-6/10/14/pill/pill-large/dialog`（新增） | 6／10／14／20／22／24px，取自規格；既有 8／12／16／18px 不改名 |

深色選擇器延伸為既有 `:root[data-theme="dark"]` 加 `[data-theme="dark"]`，讓展示頁能在同一文件並排兩種主題；沿用相同 tokens，不另建主題系統。淺色仍為預設。

## 刻意差異與待本人決定事項

1. 淺色焦點保留 `--ac-focus: #1F6AB0`（白底約 5.60:1）；稿上 `#6CB6FF` 白底約 2.15:1，低於焦點所需 3:1。深色照稿保留 `#6CB6FF`。請本人確認這項規格已允許的差異。
2. 深色停用文字保留既有 `#9AA1AA`，搭配 `#23272C` 約 5.76:1；稿上 `#7D848D` 約 3.97:1，與本任務要求所有文字 4.5:1 衝突。請確認保留較高對比的值。
3. 錯誤淡底為補足規格未列項目所選，待本人視覺確認。沒有其他 tokens 改名建議。
4. 固定 hover 以亮度 1.05 呈現，數值取自 PIN 稿；PIN 鍵 96×72px、18px 圓角、數字 26px／500。圖示以本機文字符號及插槽呈現，未搬運稿上 SVG。
5. 標籤 40px 是不可點擊的純文字；可點擊元件至少 44×44px。面板、提示、骨架等非互動元件無 hover／focus／disabled；互動狀態由內含按鈕提供。載入輸入框以停用與 aria-busy 示範；錯誤用輸入框、提示列與對話框示範。
6. 分頁採具名稱的 nav 與原生 button，使用 Tab、Enter、空白鍵，選取以 aria-current 表示；不實作 ARIA tablist／方向鍵模式，因沒有對應 tabpanel。
7. 展示頁僅開發模式可用；正式建置不載入展示頁，`/ui-kit` 會由既有 App 處理，不會顯示元件展示。展示的錯誤／重試不操作交易資料。

## 未完成與驗收限制

規格表內沒有尚未建立的基礎元件。尚未進行各業務頁面的大範圍導入，也沒有新增實際 PIN 登入或狀態頁路由。

**尚未畫面驗收**：環境根目錄無 Playwright，既有 `/tmp/agentcraft-playwright` 亦不存在；未下載套件或啟動瀏覽器。淺深並排截圖、手機滿寬呈現、實際 Tab 操作與對話框焦點／Esc 行為均待瀏覽器與本人驗收。SSR 測試只能證明渲染屬性與文字，不代表實際焦點操作通過。文字配對以 CSS tokens 計算，沒有宣稱完整 WCAG／axe 通過。

Portal `workspace-management` 不在本工作樹可寫範圍，未修改全域索引；請派工者依本紀錄同步 POS-S055 的待審查狀態與驗證證據，不列為人工驗收完成。

## 實際驗證

指定指令 `npm --prefix desktop test && npm --prefix desktop run build` 最後退出碼 0。共 31 項測試（原有 25＋新增 6），31 通過、0 失敗。Vue 型別檢查與 Vite 正式建置通過。以 rg 搜尋正式 dist 中 UiKit 名稱、展示標題與對話框展示文字，無命中。

中途測試曾有 4 項失敗：測試輔助程式從 data URL 載入 SFC 時，未處理 Vue 的單引號 import；調整後又遇到 `vue/index.mjs` 未匯出。最後改用 `import.meta.resolve('vue')` 解析現有套件，四項渲染測試全數通過。這是測試載入方式修正，沒有加套件或放寬斷言。

兩項規範檢查實際輸出：

```text
工程規範引用 0.2.1：一致。
工程規範 0.2.1：內容與格式檢查通過。
```

`git diff --check` 通過。規範一致性不代表全部架構或靜態分析通過；後端與瀏覽器測試未執行。

### 最後一次測試完整輸出

```text

> desktop@0.1.0 test
> node --experimental-strip-types --test tests/*.test.mjs

✔ 備份可往返並保留本機未同步狀態 (1.774208ms)
✔ 拒絕損毀、偽造同步狀態與重複交易備份 (0.221375ms)
✔ 同識別不同內容拒絕整批，保留來源不變 (0.198458ms)
✔ 商品目錄有二十項唯一商品、四類各五項及正整數價格 (1.278833ms)
✔ 每項商品都有對應的本地 WebP 實拍照片且不超過 100KB (1.780333ms)
✔ 整數金額、找零與不可變交易快照 (0.884709ms)
✔ 拒絕空購物車、重複商品與非法數量 (0.173333ms)
✔ 拒絕不足、非整數與溢位實收 (0.102875ms)
✔ 拒絕損壞或遭修改的既存交易 (0.916583ms)
✔ 示範查詢失敗、404 或格式錯誤均回到一般登入 (33.344041ms)
✔ 示範設定保留角色與密碼未設定狀態，請求禁止快取 (1.009708ms)
✔ 未設定、環境檔及環境變數優先順序與衍生網址 (3.90125ms)
✔ Vite 使用自訂埠、代理及 strictPort (271.979ms)
✔ 鍵盤附加數字、00、去前導零、最多六位與刪除 (0.90275ms)
✔ 找零涵蓋空帳單、未輸入、足額、剛好及不足 (0.886208ms)
✔ 非法與超出安全整數的實收不顯示成功找零 (0.073167ms)
✔ 離線強制現金，非現金停用且標示需連線 (0.118166ms)
✔ 連線可選非現金但僅提示尚未開放，恢復連線不自動選回非現金 (0.088625ms)
✔ 登入傳送同源 Cookie 及每次讀取的新 CSRF，不保存密碼 (1.259625ms)
✔ 驗證錯誤 401 轉為可顯示訊息 (0.438083ms)
✔ 驗證錯誤 419 轉為可顯示訊息 (0.077625ms)
✔ 驗證錯誤 422 轉為可顯示訊息 (0.123459ms)
✔ 驗證錯誤 502 轉為可顯示訊息 (0.08025ms)
✔ 驗證錯誤 403 轉為可顯示訊息 (0.060834ms)
✔ 驗證錯誤 429 轉為可顯示訊息 (0.072666ms)
✔ 按鈕保留原生鍵盤語意、圖示名稱與載入防重複操作 (52.718166ms)
✔ 輸入標籤、錯誤訊息與停用狀態正確連結 (12.827416ms)
✔ 導覽三種變體保留選取、停用與可存取名稱 (25.521458ms)
✔ 提示列及狀態頁具文字、狀態語意與載入提示 (57.002208ms)
✔ 淺深色文字配對均達 4.5:1，焦點線達 3:1 (0.398375ms)
✔ 設計稿主要數值與刻意保留的無障礙值 (0.069458ms)
ℹ tests 31
ℹ suites 0
ℹ pass 31
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 645.066875
```

### 最後一次建置完整輸出

```text

> desktop@0.1.0 build
> vue-tsc --noEmit && vite build

vite v8.4.1 building client environment for production...
transforming...
✓ 22 modules transformed.
rendering chunks...
computing gzip size...
dist/index.html                  0.48 kB │ gzip:  0.33 kB
dist/assets/index-DIKRhU2q.css   4.56 kB │ gzip:  1.30 kB
dist/assets/App-CacsRyVS.css    20.82 kB │ gzip:  4.95 kB
dist/assets/App-DgNczJmu.js     28.61 kB │ gzip: 10.56 kB
dist/assets/index-DgmRV55l.js   68.76 kB │ gzip: 27.10 kB

✓ built in 121ms
```

## 圖示與字型修正

日期：2026-12-15。依本人最新共通規則補正，取代上述文字符號及不自帶字型的舊決策；保留派工者已修改的套件與鎖檔，使用既有 `@lucide/vue` 1.92.0，沒有安裝其他套件或連外。

- 只讀「設計畫板 AgentCraft 七個產品設計提案」的 PocketPOSHiFi、POSStates、POSStatesMobile、POSErrors、POSPinLogin 圖示輪廓；自行修改 Vue 元件，未搬運 HTML。現金／信用卡／行動支付採 Banknote／CreditCard／Smartphone，導覽採 LayoutGrid／ReceiptText／Archive，頂列使用 Wifi／WifiOff／Search／Sun／Moon；空狀態／404／500 採 Package／Search／Wrench，其餘提示與操作使用 Info／TriangleAlert／Check／Clock／Plus／Minus／Delete／X／LogOut。
- 全部採具名匯入、1.8 筆畫、currentColor、圓端點與圓接角、aria-hidden；移除業務頁自繪圖示，僅保留品牌 Logo。付款與主導覽分別展示對應圖示。
- LoaderCircle 採真正 CSS 旋轉；減少動態效果時停止。按鈕內容保留佔位及可存取文字，轉圈置中且不擠動尺寸。對話框錯誤只留一個 TriangleAlert；手機滿寬、數字鍵取消邊框、狀態圖示放大至 52px，深色區域明確覆寫品牌收款陰影，避免並排時繼承淺色陰影。
- `desktop/public/fonts/` 隨附 Inter 5.3.2、JetBrains Mono 5.3.1 Latin WOFF2 與原始授權，另保留 Lucide ISC 授權。`styles/fonts.css` 宣告 swap、100～900 與各 fontsource Latin unicode-range；`--ac-font` 以 Inter 開頭，新增 `--ac-font-mono` 以 JetBrains Mono 開頭並保留 `--ac-mono` 別名。詳見 [第三方授權](../third-party-licenses.md)。
- 新增三項測試：Lucide SSR 屬性及載入動態設定、掃描舊符號與自繪 SVG、字型檔標頭／授權／宣告路徑。找零原本內嵌符號改由 Vue 圖示呈現，金額與狀態測試保留。

驗證：`npm --prefix desktop test && npm --prefix desktop run build` 通過，34 項測試全過，Vue 型別及 Vite 正式建置通過。兩項工程規範檢查通過，僅代表引用與內容一致。中途測試抓到原找零文字預期及 unicode-range 選取錯誤，建置抓到展示導覽 disabled 型別不明，均已修正後重跑通過。未執行瀏覽器／人工畫面驗收或後端測試；後端與 API 未修改。

未切分支、commit、push、合併或發布。Portal workspace-management 位於本工作樹可寫範圍外，本輪全域索引交派工者依本段同步，不宣稱已同步或人工驗收完成。

派工者補記（2026-12-15）：移除未使用的 Fraunces 字型檔與授權（POS 不使用襯線字），測試同步調整。
