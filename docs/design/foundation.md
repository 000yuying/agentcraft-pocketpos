# POS-S055 PocketPOS 基礎元件與配色

前端技術：`desktop/` 的 Vue 3 + TypeScript 單檔元件（Vite）。元件放 `desktop/src/components/ui/`，變數在 `desktop/src/styles/tokens.css`。
展示頁：開發模式下的 `/ui-kit`（正式建置不可進入，或僅示範模式可進入）。
設計稿依據：PocketPOSHiFi、PocketPOSHiFiDark、POSPinLogin、POSAdminLogin、POSStates、POSErrors、PocketPOSCheckoutTW 等 29 份。

## 配色（主題物件，27 份稿一致）

| 用途 | 鍵 | 淺色 | 深色 | 出現 |
|---|---|---|---|---|
| 頁面底 | bg | #F1F3F5 | #0E0F11 | 27 |
| 面板 | panel | #FFFFFF | #141619 | 27 |
| 浮起面 | raised | #FFFFFF | #1B1E22 | 22 |
| 數字鍵底 | key | #ECEFF2 | #23272C | 26 |
| 分隔線 | line | #DFE3E8 | rgba(255,255,255,.08) | 21（另 6 份用 .07，以 .08 為準） |
| 主文字 | text | #14171A | #F2F3F5 | 27 |
| 次文字 | muted | #5B636D | #9AA1AA | 27 |
| 品牌 | brand | #C2410C | #FF7A2F | 27 |
| 品牌上文字 | onBrand | #FFFFFF | #1A0E05 | 26 |
| 品牌淡底 | brandSoft | #FFF1E8 | #2A2018 | 21 |
| 品牌文字 | brandText | #9A3412 | #FFC08F | 21 |
| 成功 | ok / okBg | #1B7A4B / #E4F3EA | #4CC38A / #12301F | 27 |
| 警告 | warnFg / warnBg | #7A4E00 / #FFF1CC | #F5C46B / #3A2A0C | 24 |
| 錯誤 | bad | #B42323 | #FF7B72 | 21（另 2 份用 #C42B2B，以 #B42323 為準） |
| 資訊底 | infoBg | #E6F0FB | #10233D | 21 |
| 停用 | dis / disFg | #E6E9ED / #5B636D | #23272C / #7D848D | 22 |
| 焦點線（輸入框） | focusLine | rgba(194,65,12,.5) | rgba(255,122,47,.55) | 22 |
| 陰影 | lift | 0 1px 2px rgba(20,23,26,.08) | inset 0 1px 0 rgba(255,255,255,.05) | 24 |
| 鍵帽陰影 | keyShadow | inset 0 -1px 0 rgba(20,23,26,.08) | inset 0 1px 0 rgba(255,255,255,.06), 0 1px 0 rgba(0,0,0,.4) | 22 |
| 彈窗陰影 | pop | 0 30px 70px -24px rgba(20,23,26,.38) | 0 30px 70px -24px rgba(0,0,0,.8) | 21 |
| Logo 硬幣 | coin / coinShade | #F59E5B / #8A2E08 | #FFC08F / #B8470F | 27 |

POS-S017 的 tokens.css 已有多數值；請逐項比對，補上缺少的 brandSoft、brandText、infoBg、pop 等，修正不一致者。

## 字級、圓角、字重

- 字級（依使用量）：15、14、12、13、11、16、18、22、17、20、24、26；金額大字 44。行高 1.6（內文）、1.7（說明）。
- 字重：600、700 為主；500 次之；300 只用在大金額。
- 金額與單號：設計稿用 JetBrains Mono。不載外部字型，改用專案現有等寬字型清單並保留 tnum。
- 圓角：12（主）、10、6、16、14、8；膠囊 20／22；大彈窗 24、手機彈窗 18。

## 元件

| 元件 | 規格（取自設計稿最常見樣式） | 參考稿 |
|---|---|---|
| 主要按鈕 | 高 48，左右 20，圓角 12，15px／700，底 brand，字 onBrand；收款大按鈕另有 `0 8px 24px -10px brand` 陰影 | PocketPOSHiFi |
| 次要按鈕 | 高 48，左右 18，圓角 12，15px／600，1px line 框，底 panel，字 text | PocketPOSHiFi |
| 圖示按鈕 | 44×44，透明底，字 text | PocketPOSHiFi |
| 數字鍵 | 高 44（收款區）／PIN 鍵盤依稿放大，圓角 10，18px，底 key，keyShadow | PocketPOSHiFi、POSPinLogin |
| 分頁（付款方式） | 高 52，圓角 10，16px／700；選取時底 raised＋lift，未選透明 | PocketPOSHiFi |
| 標籤／膠囊 | 高 40，圓角 20，13px／600，底 raised，字 muted；狀態版（離線、待同步）用 ok／warn／bad 配對淡底 | PocketPOSHiFi、POSStates |
| 輸入框 | 外框 panel 底、1px line、圓角 12；聚焦時框色 focusLine；內文 16px | POSAdminLogin |
| 卡片／面板 | 底 panel，圓角 16，陰影 lift | PocketPOSHiFi |
| 對話框 | 寬 720，圓角 24，內距 30／32，陰影 pop；手機滿寬、圓角 18、內距 22 | POSStates、PocketPOSCheckoutTW |
| 側欄（收銀機） | 寬 84 圖示＋字的窄欄，項目 64 寬、圓角 14，選取底 raised＋lift | PocketPOSHiFi |
| 頂列 | 高 60（電腦）／56（手機），底 panel，左右 18 | POSStates |
| 手機底部導覽 | 高 78，內距 6 8 18，底 panel | POSStatesMobile |
| 提示列 | 警告／錯誤／資訊三型，淡底＋深字＋圖示，圖示與文字並存（不只靠顏色） | POSStates |
| 狀態頁 | 空狀態、載入骨架、離線、404、500：圖示＋大標＋說明＋主按鈕 | POSStates、POSErrors |

## 共通原則（四個產品相同）

本規格由派工者以腳本統計設計畫板「AgentCraft 七個產品設計提案」中各稿 `const t = …` 主題物件與行內樣式產生，2026-12-15。表中「出現」是採用該值的設計稿份數，用來區分主流值與個別稿的例外。

1. **設計稿是資料，不是程式碼。** 不可複製設計稿的 HTML、行內樣式、`{{t.x}}` 範本語法或 `sc-*`／`x-dc` 標記。只取數值、層級與狀態，用本專案前端技術重寫。
2. **配色一律經過 CSS 自訂屬性。** 元件只引用 `--ac-*` 變數，不在元件內寫色碼。淺色為預設，深色以既有的 `[data-theme="dark"]`／`prefers-color-scheme` 機制覆寫，沿用專案既有作法，不另起一套。
3. **既有變數名稱優先。** 已有同義變數時，修正其值；沒有才新增。改名會牽動既有頁面，本任務不改名，只在回報中列出建議。
4. **焦點框：** 設計稿所有按鈕都用 `outline: 2px solid #6CB6FF; outline-offset: 2px`。#6CB6FF 在白底對比約 2.2:1，低於 WCAG 1.4.11 的 3:1。深色模式照設計稿用 #6CB6FF；淺色模式沿用專案現有、已達 3:1 的焦點色（本人 2026-12-15 決定）。
5. **觸控：** 可點擊元件最小 44×44 px（設計稿最小按鈕高度即 44）。
6. **字體：** Inter + Noto Sans TC（數字用 `font-feature-settings: "tnum" 1`）。不載入外部字型，沿用專案現有本機字型清單。
7. **不做：** 不改後端、不改頁面業務邏輯、不加新套件、不提交密鑰或個資、不 commit／push。
8. **元件展示頁：** 新增一個只在開發或示範時可開的展示頁（路徑見各產品章節），把下列每個元件的每個變體與狀態（一般、hover、focus、disabled、錯誤、載入中）在淺色與深色各列一次。派工者用它和設計稿並排截圖做初驗。
9. **既有頁面：** 本任務只建立基礎層。既有頁面只在「直接把重複的按鈕／輸入框樣式換成新元件、畫面不變或更接近設計稿」時才替換；大範圍版面改動留給各頁工單。
