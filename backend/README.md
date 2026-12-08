# 後端初始化操作

用途：在功能開發前確認 Laravel 官方 Rust 框架可啟動、連線與測試。版本、官方來源及驗收限制見 ../docs/adr/framework-initialization.md。

先準備鎖定的工具鏈，在本目錄執行 `cargo run -- key:generate` 產生不提交的 .env，依 .env.example 設定專用開發資料庫；不要使用正式資料。

Migration：`cargo run -- migrate`。測試：`cargo test --locked`。

啟動：在根目錄複製 `.env.example` 為 `.env`，修改 APP_PORT／API_PORT，再執行 `node scripts/local-run.mjs backend`（預設 API_PORT=8131；環境變數優先）。/up 應回應 HTTP 200；/api/version 為官方骨架的版本端點，已知差異見 ADR。

官方 Agent Skills 位於 .agents/skills，修改前須讀取對應 SKILL.md 與套件附帶文件。以下保留官方骨架原文供追溯，中文操作及狀態以本段與 ADR 為準。

---

<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
