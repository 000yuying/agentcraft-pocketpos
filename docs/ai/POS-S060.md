# POS-S060：後端測試 SQLite 鎖定排除

日期：2026-12-21。分支：`feat/POS-S060-flaky-demo-tests`；起點：`d23ee41`。開始時工作樹乾淨，未提交、推送、合併或部署；待人工審查。Portal 全域進度與工單留言由派工者匯入，本輪只寫入本工作樹。

## 查證與原因

已讀根目錄及 backend 的 AGENTS.md、README、專案進度、後端 `writing-laravel-rust-apps` 與 `testing-laravel-rust-apps` 技能、工程規範的架構／分層／邊界／Rust／品質與交接文件。沒有 `.codegraph/`，故未使用 CodeGraph。框架文件及實作均取自本機 Cargo registry 的鎖定版本，未連網。

查閱來源（相對於 registry 各套件目錄）：

| 套件 | 原始碼／文件 | 確認內容 |
| --- | --- | --- |
| laravel-rust 0.2.0 | `docs/testing.md`、`src/foundation/mod.rs` 的 `for_testing`／`refresh_database` | 測試讀 `.env.testing` 或 `.env`，測試設定的覆寫優先；記憶體 SQLite 每個測試重新遷移 |
| laravel-rust 0.2.0 | `src/db/provider.rs`、`src/testing.rs` | Provider 在測試本體前重整資料庫；每項測試有自己的 Tokio runtime |
| laravel-rust-macros 0.2.0 | `src/testing.rs` | `#[laravel::test]` 建立 Application 並進入 scope；自訂工廠同樣適用 |
| laravel-rust-database 0.2.0 | `src/db/migrations/refresh.rs` | 檔案 slot、fingerprint、重建及記憶體分支 |
| laravel-rust-database 0.2.0 | `src/db/pools.rs`、`src/db/backend.rs`、`src/db.rs` | 測試池單連線、檔案 slot 的外層交易、SQLite 路徑及關閉流程 |
| sqlx-sqlite 0.9.1 | `src/options/parse.rs` | `sqlite::memory:` 解析時產生獨立名稱，並標記 memory 模式 |

原設定沒有覆寫 `DATABASE_URL`，因此讀入 `.env` 的 `sqlite://storage/app/database.sqlite?mode=rwc`。`refresh_database()` **不是讓所有測試直接寫這個主檔案**：它以暫存目錄的檔案鎖租用 `database_1.sqlite` 等編號副本，切換至單連線測試池，開啟外層交易。`claim()` 先 SELECT `refreshed_database`，再 DELETE 符合 fingerprint 的資料列；找不到對應版本才離開該交易重建、遷移並再次認領。

故這個 DELETE 失敗的位置是**框架測試副本的認領階段**，不是示範重置指令或產品 DELETE。slot 的檔案鎖只協調遵守同一租用協定的測試，無法排除其他 SQLite 連線的寫入鎖。實驗在所有現有副本持有 `BEGIN IMMEDIATE`：SELECT 仍可讀，接著交易升級寫入時，DELETE 立即出現相同的 locked 錯誤；不能僅從框架訊息中的「busy timeout passed」推論已等待完整逾時。

**證據邊界：未自然重現 CI 的偶發情況，不能認定 CI 當時是哪個連線持鎖。** 原始碼可見 slot 與非同步連線關閉的生命週期不同，但本輪沒有取得證據證明是關閉競態，也沒有把它寫成已確認根因。已確認的是檔案副本的寫入鎖會使相同啟動路徑與 SQL 失敗；外部鎖實驗不等於還原 CI 排程。未重跑遠端 CI，也未驗證 Linux 專屬行為。

本工作樹 `.github/workflows/framework.yml` 的 backend job 為 key:generate、mkdir、migrate、test、build，Rust 1.100.1；沒有修改 workflow。下列本機設定依題述明確從 `.env.example` 建立。

## 最小修正

僅在 `backend/src/testing.rs` 的共用測試環境增加 `DATABASE_URL=sqlite::memory:` 及原因註解，保留 `refresh_database()`。

框架的 `is_in_memory()` 分支不租用檔案 slot，也不執行 fingerprint SELECT／DELETE；每個 Application 的測試池保留一條連線，從空資料庫執行原有 Migration。資料隔離改由獨立記憶體資料庫與連線生命週期提供，不再依賴檔案 slot 的外層回滾交易。`demo_app`、`weak_password_app`、`proxied_app` 都由共用 `configure()` 衍生，會一併取得隔離設定。既有 production 文件頁測試的獨立工廠未啟用重整、不操作資料庫，維持原設定。

所有 27 項測試與斷言保留；沒有新增依賴、忽略、跳過、刪減、失敗後重試或增加 timeout。量測迴圈每輪都記錄結果，不會用後續成功抵銷失敗。產品啟動仍使用 `app::configure()`；未修改產品環境範例、Migration、資料庫驅動、部署設定或產品執行流程。取捨是每項測試重新跑 Migration，測試不再驗證檔案持久化／slot 認領機制；既有測試本來就沒有針對這些框架行為設斷言，未改測試範圍。

## 本機重現

環境：macOS／Darwin arm64，rustc 1.100.1、Cargo 1.100.1、Python 3.12.8；Python 內建 sqlite3 作外部持鎖者，無新增套件。所有 Cargo 執行使用 `--offline --locked`；編譯目錄固定 `CARGO_BUILD_BUILD_DIR=target/build`，未下載依賴。

以下從 `backend/` 執行。第一次建立測試用 `.env`（本輪原先不存在，未覆蓋既有環境檔）：

```sh
cp .env.example .env
mkdir -p storage/app
export CARGO_BUILD_BUILD_DIR=target/build
cargo run --offline --locked -- key:generate
cargo run --offline --locked -- migrate
cargo test --offline --locked --test demo --no-run
```

實際 key:generate 成功、4 個 Migration 成功。編譯 demo 的 no-run 在建立 `.env` 前已完成。另曾從 Repo 根目錄誤啟動一次帶 `--manifest-path` 的編譯，辨識到會使用不同的相對建置位置後，以 Ctrl-C 中止（130），尚未執行 key:generate；之後全部使用 backend 工作目錄，上述未完成編譯不計入測試次數。

一般併行量測指令，每輪獨立執行並記錄退出碼：

```sh
cargo test --offline --locked --test demo -- --test-threads=32
# 另以 --test-threads=1 量測原版，刻意增加同程序 slot 再利用。
```

持鎖重現方式如下。先用同一份編譯結果完成一次無鎖測試，使副本具有相同 fingerprint，**暖機與持鎖之間不要改來源碼／重新編譯**，否則可能在重建副本而非認領 DELETE 時失敗。原版暖機由無鎖量測完成；修正後由完整測試完成。原版持鎖 7 個副本，修正後完整測試曾建立第 8 個副本，因此持鎖 8 個；演算法與寫入鎖型態相同，修正後保留原本 7 個並多鎖 1 個。原版執行 3 輪；修正後 COUNT 改為 30，之後保持鎖再跑完整測試 3 輪。

```sh
COUNT=3 python3 - <<'PY'
import os
import pathlib
import sqlite3
import subprocess

count = int(os.environ['COUNT'])
env = dict(os.environ, CARGO_BUILD_BUILD_DIR='target/build')
files = sorted(pathlib.Path('storage/app').glob('database_*.sqlite'))
assert files, '原版須先暖機，確保有含 fingerprint 的檔案副本'
locks = []
failures = 0
try:
    for file in files:
        connection = sqlite3.connect(file)
        connection.execute('BEGIN IMMEDIATE')
        locks.append(connection)
    print('持鎖副本數:', len(locks), flush=True)
    for number in range(1, count + 1):
        result = subprocess.run(
            ['cargo', 'test', '--offline', '--locked', '--test', 'demo',
             '--', '--test-threads=32'],
            env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
        )
        failures += result.returncode != 0
        print(number, '退出碼:', result.returncode,
              '認領 DELETE 錯誤數:', result.stdout.count('DELETE FROM refreshed_database'))
        print(result.stdout)
    print('執行次數:', count, '失敗次數:', failures)
finally:
    for connection in locks:
        connection.rollback()
        connection.close()
PY
```

本輪使用同樣 Python `subprocess.run`／`sqlite3` 流程，將每輪 stdout 與 stderr 留在 `/tmp/pos-s060/`：`natural-before-*`、`serial-before-*`、`locked-before-*`、`natural-after-*`、`locked-after-*`、`locked-full-after-*`、`full-before.log`、`full-after.log`、`clippy-after.log`。暫存原始輸出未納入 Git；本文件保留可交接的指令、彙整與錯誤摘錄。

## 實際結果

| 情境 | 輪數 | 失敗輪數 | 每輪測試 |
| --- | ---: | ---: | --- |
| 原版 demo，32 執行緒，無外部鎖 | 30 | 0 | 7 通過 |
| 原版 demo，1 執行緒，無外部鎖 | 100 | 0 | 7 通過 |
| 原版完整測試，無外部鎖 | 1 | 0 | 27 通過 |
| 原版 demo，32 執行緒，持續外部寫入鎖 | 3 | 3 | 0 通過、7 失敗 |
| 修正後完整測試，無外部鎖 | 1 | 0 | 27 通過 |
| 修正後 demo，32 執行緒，相同持鎖方式 | 30 | 0 | 7 通過 |
| 修正後完整測試，持鎖不釋放 | 3 | 0 | 27 通過 |
| 修正後 demo，32 執行緒，無外部鎖 | 30 | 0 | 7 通過 |

原版單執行緒量測最後幾輪與原版完整測試重疊執行，兩者均通過。修正後的持鎖 30 輪及完整 3 輪是在同一持鎖期間連續執行，沒有每輪解除鎖或清除副本。所有通過測試均為 `0 ignored`；完整測試沒有篩選條件，另含 lib／main 與 doc-test targets（均 0 項）。

原版持鎖三輪均為退出碼 101，且每輪 7 次相同 SQL 錯誤，摘錄：

```text
the application failed to boot: booting `laravel::db::provider::DatabaseServiceProvider` failed:
database is locked (Connection: sqlite, Driver: SQLite, SQL: DELETE FROM refreshed_database WHERE fingerprint = ?)
test result: FAILED. 0 passed; 7 failed; 0 ignored; 0 measured; 0 filtered out
```

修正後持鎖 demo 每輪均退出碼 0：

```text
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

其餘品質檢查（Repo 根目錄的兩項規範檢查僅代表規範一致）：

```sh
# backend/
CARGO_BUILD_BUILD_DIR=target/build cargo test --offline --locked
CARGO_BUILD_BUILD_DIR=target/build cargo clippy --offline --locked --all-targets -- -D warnings
CARGO_BUILD_BUILD_DIR=target/build cargo fmt --check
# Repo 根目錄
node scripts/check-standard.mjs
node workspace-packages/engineering-standard/scripts/check.mjs
git diff --check
```

完整測試、Clippy（所有 targets、警告視為錯誤）、fmt、兩項規範檢查與差異空白檢查均通過；Clippy 退出碼 0，輸出以 `Finished dev profile` 結束。最終差異僅含測試設定兩行、本任務文件及專案進度，未變更鎖檔與測試檔。沒有執行前端、瀏覽器、部署或遠端 CI；這些結果不代表人工驗收。
