---
paths:
  - "crates/**"
  - "apps/**"
  - "tests/**"
---

# Coding standards (tóm tắt — chi tiết ở AGENTS.md)

## Rust (toàn bộ repo)
- Edition 2024, `unsafe_code = "deny"`, clippy pedantic. Phải qua `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace` (hoặc `-p <crate>` cho phần bị đổi).
- Lỗi: enum lỗi rõ ràng; không `unwrap()`/`expect()` trên dữ liệu từ mạng, file hay tin nhắn IPC; không nuốt lỗi.
- Dữ liệu thiếu biểu diễn bằng `Option`, không mặc định về ""/0 (ví dụ bài không có ảnh, không có ngày).
- Mạng: timeout cho mọi request; User-Agent của app; giới hạn kích thước phản hồi.
- Test parser/resolver bằng fixture trong `tests/fixtures/` (XML, HTML, JSON API ghi sẵn), không gọi mạng thật trong unit test.
- Không làm việc nặng (mạng, giải mã, SQLite) trên luồng UI của Slint; chạy nền rồi đẩy kết quả về UI.

## UI
- **Co giãn (spec "Giao diện co giãn"):** không gán cứng `px` trong component. Rộng/cao lấy từ layout (`*-stretch`, tỉ lệ theo cha, `min-*`/`max-*`). Khoảng cách, bo góc, cỡ chữ, cỡ biểu tượng lấy từ token trong global; số `px` chỉ được ghi ở nơi khai báo token, viền 1px, cỡ tối thiểu cửa sổ. Không dùng `phx`. Chữ dài thì `wrap` hoặc `overflow: elide`.
- Mỗi màn hình mới hoặc sửa: chạy thử ở cỡ tối thiểu, 1280×760, phóng to 1920×1080 và tỉ lệ 150%; không tràn, đè hay cuộn ngang.
- `apps/app` và `apps/player` (Slint): giao diện trong file `.slint` (`ui/`), logic trong Rust. Màu và kiểu bề mặt lấy từ global `Theme` (`apps/app/ui/theme.slint`), không hardcode màu trong component.
- Chuỗi hiển thị tiếng Việt.

## Chung
- Identifier tiếng Anh; chuỗi hiển thị và tài liệu tiếng Việt.
- Thay đổi nhỏ, đúng phạm vi task; test đi cùng code trong cùng change.
- Không thêm dependency khi chưa nêu lý do, license, tình trạng bảo trì, tác động bảo mật, dung lượng.
- Commit message dạng `feat(scope): ... (T2, N15)`.
