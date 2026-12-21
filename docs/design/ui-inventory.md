# PocketPOS UI 現況盤點（POS-S056）

日期：2026-12-15。只盤點文件，不修改程式、不安裝套件、不連外。

## 基準與範圍

本輪 HEAD 與本機 develop 同為 `2cd434bbadf342fa5170961cf22b7d5d4f5a402c`，分支為 `feat/POS-S056-ui-guidelines`。已含前端改版及 POS-S055 基礎元件。未 fetch，不推定遠端狀態。行號均相對此版原始碼；本文件依目前程式重新盤點，取代舊版內容。

`desktop/package.json:15` 仍只有 Vue、Tauri API／opener；未安裝 Tailwind、shadcn-vue、Reka UI、Lucide。`desktop/src/components/ui/` 已有自製共用元件，不能再記為沒有共用元件，也不能視為已採用成熟元件庫。業務 App 尚未匯入這批元件。本人指定方向為 Rust 後端、Vue 3／TypeScript／Vite／Tauri 前端、Tailwind CSS＋shadcn-vue（Reka UI）、Lucide（`@lucide/vue`）、自帶 Inter／JetBrains Mono；這是目標，非安裝完成證據。候選元件與 Lucide 名稱均待核准版本確認匯出、相容性、維護狀態、授權及大小，本次未線上查核。

以下為靜態評估，未啟動瀏覽器、量測觸控區或完成鍵盤、螢幕閱讀器及人工視覺驗收。設計畫板僅為視覺參考，未搬用 HTML。

## 頁面、流程與品質（規範第 10 條）

| 頁面與位置 | 用途、主要流程與目前呈現 | 評估與改善方向 |
| --- | --- | --- |
| 登入／驗證中，`desktop/src/App.vue:190` | 驗 Session → 帳密登入；示範角色帶入、複製密碼；details 補撤銷登入。置中表單卡片 | 表單導向合理；桌機 16px 圓角與第二層陰影可減弱，手機已滿版無陰影（app.css:494）；不能沿用舊版「12px」敘述 |
| 收銀，`desktop/src/App.vue:238`、`:269` | 搜尋／分類 → 商品照片格 → 帳單數量 → 付款方式 → 快速金額／數字鍵 → 找零 → 保存 → 收據預覽／下一筆 | 分割檢視與商品卡符合觸控選品；18px 商品圓角、逐卡陰影及 hover 位移（app.css:408）可降低裝飾。非現金僅提示未開放，離線只收現金；不得改成真實金流 |
| 手機帳單／收據，`desktop/src/App.vue:267` | 固定底部摘要開啟自製模態，關閉回摘要；收款後可查看上一筆收據 | 資訊優先序合理，需成熟 Dialog／Sheet 的焦點與狀態能力；商品、帳單各自捲動與鍵盤遮擋須實測 |
| 交易紀錄，`desktop/src/App.vue:247` | 查閱本機金額、時間、品項、實收找零及編號；panel 中逐筆 article 清單 | 沒有逐筆卡片陰影，但多行留白不利大量資料掃讀；後台可採 Table／分割明細，手機保留清單；保留「僅本機保存」 |
| 店長備份還原，`desktop/src/App.vue:257` | 每次連線驗權 → 下載 JSON／選檔還原 → 顯示結果；單一 panel 與檔案表單 | 符合表單流程，可減面板裝飾；必須保留限制、衝突整批取消與未同步說明 |
| 外殼，`desktop/src/App.vue:189`、`:218` | 示範 banner、導覽、頂列搜尋、狀態、主題、登出、關於 details | 分區清晰，無漸層；自繪圖示與文字符號混用。banner 高度以固定 44px 扣除（app.css:515），換行需實測 |
| 開發模式 `/ui-kit`，`desktop/src/main.ts:4`、`components/ui/UiKit.vue:21`（均在 desktop/src 下） | 淺深並排、固定 hover／focus／disabled／loading、PIN 鍵、三種導覽、提示、對話框與五種狀態 | 多層 Panel 是元件展示用途，不宜直接當業務版型；16px panel、24px dialog 與 pop 陰影須依工作流程節制使用。全部自刻元件及文字符號也在遷移範圍；正式建置不開展示入口 |
| 框架 Welcome，`backend/resources/js/pages/Welcome.tsx:11` | React／Inertia 地景展示、Logo 與文件連結 | 非 Vue 管理頁，不作後台樣板；先決定骨架去留 |
| 框架 Error，`backend/resources/js/pages/Error.tsx:8` | 置中狀態碼與錯誤文字 | 簡潔但未接產品 tokens／深淺主題；先確認實際回應情境 |
| 非 production API 文件，`backend/resources/swagger-ui/index.html:1` | 內嵌 Swagger UI | 第三方工具介面，獨立評估官方客製能力，不直接修改壓縮 bundle |

收銀 CSS 全域按鈕最小寬 44px（app.css:382）、基礎高度 48px；步進鍵 44px、數字鍵 46px、收款 60px。共用圖示鍵為 44px（ui.css:10）、一般鍵 48px、PIN 96×72px（:49）。這些宣告不等於所有實際觸控區已驗收；仍須驗證窄螢幕、縮放、長文字與焦點。Badge 40px 為不可點擊文字，非觸控按鈕。

## 自製基礎元件及替換候選

以下完整列入新共用元件；保留共用入口、逐步替換內部實作，避免業務頁再複製一套。標準元件名稱是候選，並非本輪已導入。

| 位置（Repo 相對路徑） | 現況 → shadcn-vue／Reka UI 候選 | 難度與風險 |
| --- | --- | --- |
| `desktop/src/components/ui/UiButton.vue:4` | 原生 button、自刻變體／載入／PIN → Button＋Lucide LoaderCircle；數字鍵保留產品組合 | 中；目前固定 type=button，導入登入／收款須明確支援 submit、防重複及停用 |
| `desktop/src/components/ui/UiInput.vue:5` | label、v-model、error → Input、Label、Form／Field | 中；保留 id、錯誤關聯、autocomplete、密碼／搜尋／file 類型，不假設目前包裝已支援全部屬性 |
| `desktop/src/components/ui/UiBadge.vue:2` | 自刻狀態膠囊 → Badge | 低；文字、色彩與本機／同步語意不可混淆 |
| `desktop/src/components/ui/UiPanel.vue:2` | 自刻陰影 panel → Card 或平面 section | 低；依頁面用途選容器，不強制全部卡片化 |
| `desktop/src/components/ui/UiNavigation.vue:5` | 原生 nav/button、字串 icon、tabs/sidebar/bottom → Button 組合、Toggle Group；有真正 tabpanel 才用 Tabs | 中高；保留單選／停用／loading／名稱，釐清 aria-current 與 aria-pressed，避免只換標籤失去鍵盤模式 |
| `desktop/src/components/ui/UiTopbar.vue:2` | 插槽 header → 保留產品版面並組合標準控制項 | 低；頂列本身無需另裝套件，驗證手機高度及溢位 |
| `desktop/src/components/ui/UiAlert.vue:2` | 自製提示及符號 → Alert＋Lucide | 中；保留 alert/status，關鍵失敗不可只變短暫通知 |
| `desktop/src/components/ui/UiState.vue:6` | 空、載入、離線、404、500、骨架 → Skeleton／Alert／Button 組合＋Lucide | 中；狀態頁保留產品文字與操作插槽；示範重試不應被誤接交易操作 |
| `desktop/src/components/ui/UiDialog.vue:8`、`:11` | 原生 dialog、watch/showModal、Esc 與焦點還原 → Dialog／Sheet | 高；保留受控 open/close，測卸載、取消、背景鎖定與焦點往返；不能把 SSR 當瀏覽器焦點驗收 |
| `desktop/src/components/ui/UiKit.vue:21` | 全部自刻元件與固定狀態展示 → 更新為遷移後元件展示 | 中；同步淺深／觸控／無障礙基準；仍只限開發模式，不新增 PIN 登入功能 |
| `desktop/src/App.vue:205`、`:232`、`:294`；`styles/app.css:14`（在 desktop/src 下） | 原生登入、搜尋、現金輸入與全域 button/input → 共用 Button／Input／Label／Form | 中高；保留登入事件、整數字串驗證、找零與忙碌狀態 |
| `desktop/src/App.vue:239`、`:290` | 分類篩選、付款單選 → Toggle Group／Button 組合 | 中高；分類不是頁籤；非現金未開放、離線強制現金不可失效 |
| `desktop/src/App.vue:56`、`:267`、`:269` | 自製手機遮罩、Tab 圈限、inert → Dialog／Sheet | 高；桌機持續帳單與手機模態切換不得清掉輸入或購物車 |
| `desktop/src/App.vue:283`、`:295`、`:296` | 數量、快速金額、鍵盤 → Button／Lucide 組合 | 高；減到 0 移除、99 上限、六位輸入／00／刪除與防重複收款 |
| `desktop/src/App.vue:195`、`:236`、`:288`、`:210`、`:265` | alert/status、details → Alert／Collapsible | 中；錯誤在模態內可讀，撤銷登入入口須保留 |
| `desktop/src/App.vue:247`、`:253`、`:262` | 清單、local badge、file input → Table／Badge／Input type=file | 高；大量交易完整性、同檔重選、店長驗權與原子還原須回歸 |

目前無實際下拉選單、日期選擇器或分頁控制；有需求才引入 Select／Dropdown Menu、Calendar／Date Picker、Pagination，不建立無用途元件。商品格、收據與帳單仍為產品組合。

## 圖示位置與 Lucide 對應

產品自有圖示如下；未發現另以 Emoji 圖片作操作圖示，但下列 Unicode 符號（部分可能以 Emoji 字形顯示）均列為遷移對象。

| 位置 | 現況 | 建議 Lucide |
| --- | --- | --- |
| `desktop/src/App.vue:215`、`:234` | ☀／☾ | Sun／Moon |
| `desktop/src/App.vue:221` | 自繪四格 SVG | LayoutGrid |
| `desktop/src/App.vue:222` | 自繪收據 SVG | ReceiptText |
| `desktop/src/App.vue:223` | 自繪備份箱 SVG | Archive／DatabaseBackup |
| `desktop/src/App.vue:225` | 自繪登出 SVG | LogOut |
| `desktop/src/App.vue:230` | 自繪連線與斜線 SVG | Wifi／WifiOff，保留狀態文字 |
| `desktop/src/App.vue:232` | 自繪放大鏡 SVG | Search |
| `desktop/src/App.vue:283`、`:284` | −／＋ | Minus／Plus |
| `desktop/src/App.vue:79`、`:296` | ⌫ 鍵盤資料及渲染 | Delete；內部 keypadInput 的既有鍵值可保留，僅換顯示 |
| `desktop/src/App.vue:299` | 自繪卡片／手機 SVG | CreditCard／Smartphone |
| `desktop/src/components/ui/UiAlert.vue:2` | ⓘ／⚠ | Info／TriangleAlert |
| `desktop/src/components/ui/UiInput.vue:5` | ⚠ 錯誤 | TriangleAlert |
| `desktop/src/components/ui/UiButton.vue:4` | ◌ 載入 | LoaderCircle |
| `desktop/src/components/ui/UiDialog.vue:11` | × 關閉 | X |
| `desktop/src/components/ui/UiNavigation.vue:2`、`:5` | icon 字串介面／輸出 | 改接統一 Lucide 元件或受控插槽，呼叫端對應如下 |
| `desktop/src/components/ui/UiState.vue:6` | □／◌／☁／?／⚠ | Inbox／LoaderCircle／WifiOff／FileQuestion／TriangleAlert |
| `desktop/src/components/ui/UiKit.vue:15` | ＄／▣／▯ | Banknote／CreditCard／Smartphone |
| `desktop/src/components/ui/UiKit.vue:24`、`:26` | ● 連線、＋ 新增 | Wifi／Plus |
| `desktop/src/components/ui/UiKit.vue:30`、`:34` | ✓／◷／⚠（含額外錯誤樣本符號） | Check／Clock／TriangleAlert；避免與 Alert 內圖示重複 |

品牌例外：App.vue:193、:220 的 PocketPOS SVG、:273 wordmark，以及 `desktop/public/pocketpos.svg:1`、`tauri.svg:1`、`vite.svg:1`、`desktop/src/assets/vue.svg:1`、`backend/resources/images/laravel.svg:1`。數字鍵 0–9／00、金額 $、品項乘號 ×、分隔 ·、錯誤狀態碼及一般文字不是模擬圖示，不需替換。

`backend/resources/swagger-ui/swagger-ui-bundle.js:1` 與 `swagger-ui.css:1` 含第三方 SVG／樣式，不是產品自繪；未逐一執行所有動態圖示，另案評估 ChevronDown、Lock、Copy 等官方擴充點，不宣稱獲准豁免或已全部替換。框架地景 canvas／shader 為背景而非 Icon。

## 字型、設計變數與硬編缺口

| 位置 | 實際現況與後續處理 |
| --- | --- |
| `desktop/src/styles/tokens.css:3`、`:21`、`:32`、`:42` | 已有淺深色、spacing、字級、圓角、陰影、mono 與行高 tokens；定義內原始色值合法。POS-S055 已補品牌淡底、錯誤淡底、pop 等，不重建平行色票 |
| `desktop/src/styles/tokens.css:13`、`:35` | Inter 僅列名稱，mono 仍系統字型；Repo 未找到 woff／woff2／ttf／otf。Inter／JetBrains Mono 尚未自帶，需字型檔、OFL、@font-face 與繁中 fallback；desktop index 未載入外部字型 |
| `desktop/src/styles/app.css:386`、`:393`、`:396`、`:400`、`:412`、`:415`、`:417`、`:420`、`:422`、`:423`、`:425`、`:430`、`:431`、`:433`、`:434`、`:438`、`:439`、`:440`、`:444`、`:445`、`:446`、`:447`、`:449`、`:453`、`:454`、`:455`、`:456`、`:457`、`:459` | 字級仍硬編 12／13／14／15／18／19／20／24／28／36px；字重與行高也硬編。優先對應現有 text tokens，缺少的語意尺寸再集中定義，不能聲稱已全面 token 化 |
| `desktop/src/styles/app.css:390`、`:393`、`:396`、`:401`、`:404`、`:408`、`:411`、`:415`、`:419`、`:426`、`:432`、`:437`、`:442`、`:444`、`:449`、`:451`、`:455`、`:458` | 硬編圓角 10／12／14／16／18／99px／50%；spacing 亦大量出現在 :389 起及 :486、:494、:495、:496、:505。既有相同 token 優先重用；pill 與圓形依語意定義，不機械改成某個像素值 |
| `desktop/src/styles/app.css:410` | added 陰影結構 `0 0 0 1px` 硬編，色彩引用 token；其他 key/pay/shadow 引用 tokens，none 為合法無陰影狀態 |
| `desktop/src/styles/ui.css:2`、`:4`、`:5`、`:6`、`:9`、`:10`、`:11`、`:15`、`:16`、`:21`、`:26`、`:27`、`:28`、`:29`、`:31`、`:32`、`:33`、`:34`、`:35`、`:37`、`:38`、`:40`、`:41`、`:49` | 共用元件／展示仍硬編字級（含 font shorthand）、字重、spacing、尺寸及 10／12／14／16／18／20／24px 圓角；大量已有對應 token 卻未使用。陰影引用 tokens，配色引用 tokens；不能因配色統一就宣稱所有設計變數統一 |
| `desktop/src/styles/app.css:7`、`:32`、`:222`、`:382`、`:405`；`ui.css:12`、`:13`、`:39`、`:46`、`:47` | 行高、disabled opacity、hover brightness、transition、focus outline 寬／offset 仍直接寫值；與新增 leading/focus tokens 對齊，補互動及動態偏好語意 |
| `desktop/src/App.vue:221`、`:230`、`:232`、`:299` | SVG 22／16／18／48px 與 stroke-width 硬編，改 Lucide 後圖示尺寸也須由 --ac-* 控制 |
| `desktop/src/App.vue:57`；`styles/app.css:333`、`:347`、`:461`、`:469`、`:472`、`:477`；`styles/ui.css:41`（後兩者在 desktop/src 下） | 639／640／1024／1280／1400px 與 container 300px 分散；z-index 2／3／4 在 app.css:350、:366、:367。建立共用斷點與層級來源；CSS var 不能直接放 media query |
| `backend/resources/views/app.html:6`、`:7` | 外連 Bunny Instrument Sans／Serif，違反字型自帶方向；只記錄來源，這輪未連線。先確認骨架去留後另案移除外連／自帶 |
| `backend/resources/css/app.css:10`、`:13`；`backend/resources/js/pages/Welcome.tsx:15`、`:28`；`Error.tsx:11`、`:12`、`:13`、`:16`（同 pages 目錄） | --font-sans/serif 非 --ac-*；Welcome 有白底、#706f6c、zinc 與 11px；Error 有白底、#1b1b18、#706f6c 及內建 Tailwind 尺寸；均未接產品 tokens |
| `backend/resources/js/app.tsx:7`；`backend/resources/swagger-ui/swagger-ui.css:1` | Inertia progress #F53003 與 Swagger 上游配色／字級／圓角／陰影獨立；工具頁另案處理官方客製，不改 vendored 壓縮檔 |

desktop 的 app.css／ui.css 未發現直接十六進位／rgb 配色或漸層；transparent／currentColor 是語意值。問題主要是字級、尺寸、間距、圓角及互動狀態繞過既有 tokens，並非缺少色票。24px 對話框圓角或商品 18px 本身不等同不合格，需依內容密度與用途驗收。

## Tailwind 導入衝突與做法

1. Preflight 會與 app.css:14 的全域 button/input、標題、label、summary 及 file input 互相影響。先建立外觀基準，再依核准版本規劃 reset 與 base layer，不直接全站開啟後逐處補丁。
2. main.ts:2 已全域載入 ui.css，App 又載 app.css；未分層的全域 `.primary`、`.success`、button、strong 等可能覆蓋共用元件，包含 UiButton 的 primary class。新增 Tailwind layer 後未分層舊規則仍可能優先於 utilities。先整理載入順序、作用域與 layers，避免大量 !important。
3. shadcn 語意 background／foreground／primary／border／ring／radius 及 Tailwind 主題全部映射 --ac-*，不新增第二套色票。保留目前 data-theme 深淺切換與 localStorage 行為（App.vue:83），不可逕改成不同 dark class 機制。
4. 保留自訂 639／640、1024、1280、1400 與 container 斷點的版面語意；套件按鈕預設不一定達 44px，統一 touch variants 後驗證手機摘要、帳單捲動、數字鍵與長文字。
5. backend/resources 已有 React／Tailwind 骨架，不代表 desktop 已導入；掃描及建置入口分離，Vue 動態 class 使用可靜態辨識的完整類名。字型與 CSS 必須可離線／Tauri 讀取，不加入 CDN。

## 建議分批工單與先決條件

以下是批次建議，未新配置工單或核准安裝。

| 順序 | 範圍與前置條件 | 驗證／業務影響 |
| --- | --- | --- |
| 1 | 本人核准套件版本；查相容性、維護、授權、大小；決定骨架去留，保留目前畫面基準 | 尚無安裝授權；先確認 Vue／Vite／Tailwind 整合方式與字型資產來源 |
| 2 | 依批次 1 結果處理 Tailwind layers、tokens／自帶字型、Lucide；遷移現有 components/ui 並更新 ui-kit | **全站影響**：44px、淺深、停用、loading、對比、繁中溢位、離線字型與 dialog 真實焦點；不可只靠 SSR |
| 3 | 批次 2 後，導入登入與外殼、表單、Alert／Collapsible，替換自繪圖示 | **業務回歸**：Session／CSRF／限流、角色導覽、示範帶入／複製、離線登出先鎖定及補撤銷、主題持久化 |
| 4 | 批次 2、3 後，收銀控制項、付款、數字鍵、手機 Sheet／Dialog、收據預覽 | **高風險**：整數金額、找零、99 上限、減到 0 移除、六位輸入、00／刪除、防重複、非現金未開放、離線強制現金、存檔失敗保留帳單、成功才清空、收據下一筆及斷點焦點 |
| 5 | 批次 2、3 後，交易 Table／清單、備份表單；需求成立才加分頁 | **高風險**：交易筆數／完整性、IndexedDB 重整復原、店長驗權、5 MiB／10,000 筆、同檔重選、相同略過、衝突整批回滾；匯出不冒稱後端收件 |
| 6 | 先取得骨架與工具頁用途決策，再處理 Welcome／Error 外部字型與 Swagger 官方客製 | 與 Vue 遷移分案；測錯誤頁及 production 不暴露 API 文件，避免引入第二套共用元件 |

每批維持資料格式與既有規則模組，跑前端測試／建置、規範檢查及對應真實瀏覽器流程；測試與 build 不代表人工、無障礙或 Tauri 原生封裝驗收。此工單僅交付盤點，沒有實作上述遷移。


## POS-S052 掛單增量（2026-12-21）

收銀付款區新增設計稿 160×60px「掛單」按鈕；導覽提供掛單清單，共用 `UiDialog` 顯示本機掛單時間、編號、品項、總額與取回／取消確認。使用既有 tokens 與原生至少 44px 操作，交班提示使用 warning／warning-bg；未新增套件或交班頁。真實瀏覽器淺深畫面、鍵盤與焦點驗收尚未執行，見 `docs/ai/POS-S052.md`。
