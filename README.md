# ♾️ Charlyne (`@seckoohtv`) — Rust + WebAssembly Landing Page

A fast, zero-CDN creator landing page for **Charlyne | TWITCH STREAMER** ([YouTube `@seckoohtv`](https://youtube.com/@seckoohtv)), built with **Rust + WebAssembly (`wasm-bindgen`)** under [`cyberia-org`](https://github.com/cyberia-org).

- **Live Site**: https://cyberia-org.github.io/seckoohtv/
- **COCOMO II.2000 Web Report**: https://cyberia-org.github.io/seckoohtv/cocomo.html
- **COCOMO II.2000 Markdown Report**: [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md)
- **Repository**: https://github.com/cyberia-org/seckoohtv

## Architecture

- `crates/seckoohtv-core`: Pure-Rust, zero-dependency catalog, search, watchlist duration calculator, channel metadata, and Alt/Raid Challenge generator.
- `crates/seckoohtv-wasm`: Lightweight `wasm-bindgen` bindings compiled to `wasm32-unknown-unknown` via `wasm-pack`.
- `web/`: Self-contained static HTML5 + CSS3 + ES module frontend (`index.html`, `styles.css`, `app.js`, `cocomo.html`).
- `docs/`: Engineering documentation (`COCOMO-2000-REPORT.md`).

## Local Checks & Build

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
wasm-pack build crates/seckoohtv-wasm --release --target web --out-dir ../../web/pkg
```
