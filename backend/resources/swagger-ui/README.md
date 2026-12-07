# Swagger UI 本機資源

`/docs` API 文件頁使用的 Swagger UI 靜態檔，編譯時內嵌進後端執行檔，不從 CDN 載入。

- 來源：npm 套件 `swagger-ui-dist@5.36.0`，完整性 `sha512-Lt6/Kb0gXmLdiabLhvso4VdJP9V7qJWB0zh0gzeXUV3+CMOTzMmvpJRSXN7EAjfwixwmoi9ezDbLHiexC7lA9A==`。
- 原樣保留：`swagger-ui-bundle.js`、`swagger-ui.css`、`LICENSE`（Apache-2.0）、`NOTICE` 及 `swagger-ui-bundle.js.LICENSE.txt`（打包內第三方授權）。
- 本專案自寫：`index.html`、`swagger-initializer.js`。

升級時由維護者準備核對過的本機套件資產，替換上述原樣檔並重跑 `cargo test --offline --locked --test api_docs`。
