# news-music

App desktop đọc tin và nghe nhạc, viết bằng Rust, không WebView (Windows, Linux). Xem `spec.md`, `docs/adr/ADR-001-ui-stack.md`.

## Cấu trúc

- `apps/app` → chương trình `news-music`: cửa sổ chính (Dioxus native / Blitz)
- `apps/player` → chương trình `news-music-player`: phát nhạc, đảo nhạc, khay (Slint)
- `crates/news-core`, `crates/music-core`, `crates/storage`, `crates/ipc`: lõi dùng chung

## Cần cài

- Rust stable (edition 2024)
- **Python 3** trong `PATH`, hoặc biến `PYTHON3` trỏ tới `python.exe`: build script của `stylo` (Blitz) cần nó
- Linux: `pkg-config libfontconfig1-dev libxkbcommon-dev libwayland-dev libgtk-3-dev`

## Lệnh phát triển

```sh
cargo run -p news-music          # cửa sổ chính
cargo run -p news-music-player   # trình phát
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```
