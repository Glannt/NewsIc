# ADR-001: Giao diện bằng Dioxus native (Blitz) + Slint, phát nhạc bằng Symphonia, không dùng WebView

- **Trạng thái:** Accepted (chủ dự án chốt 2026-12-15). Phần cửa sổ chính Dioxus native bị thay bởi ADR-003 (Slint).
- **Thay thế:** Tauri 2 + React + WebView (spec bản 2)

## Bối cảnh

Spec bản 2 dùng Tauri + React. Các rủi ro lớn nhất đều đến từ WebView: codec và tua nhạc trên WebKitGTK (Linux), tên tiến trình WebView2 trong bộ trộn âm, trình phát phải sống trong cửa sổ không được huỷ. Mục tiêu của app là tốn ít RAM hơn mở tab trình duyệt.

## Quyết định

1. **Không dùng WebView.** Toàn bộ app viết bằng Rust.
2. **2 tiến trình:**
   - `app`: cửa sổ chính bằng Dioxus native, bộ vẽ Blitz (HTML/CSS vẽ native, không chạy JavaScript). Đóng cửa sổ thì tiến trình thoát.
   - `player`: Slint cho đảo nhạc; biểu tượng khay; giải mã bằng Symphonia, xuất tiếng bằng cpal. Chạy nền.
   - Lý do tách: Dioxus native và Slint đều cần vòng lặp sự kiện riêng trên luồng chính, không chạy chung một tiến trình được. Tách ra còn giúp đóng cửa sổ chính là trả lại RAM, trong khi nhạc vẫn phát.
3. **IPC:** local socket (crate interprocess), mỗi dòng một tin nhắn JSON. `player` là nguồn sự thật về trạng thái phát.
4. **SQLite qua rusqlite** (chế độ WAL), cả 2 tiến trình mở chung; `player` chỉ ghi `plays` và cài đặt phát nhạc.

## Hệ quả

- N10 tốt hơn: `player` tự phát tiếng nên hiện dòng riêng trong bộ trộn âm.
- Không còn rủi ro codec của WebView; thay bằng giới hạn của Symphonia (không Opus, không HE-AAC).
- N6 SoundCloud không nhúng được: lưu link, mở bằng trình duyệt ngoài, bài cho tải thì tải theo N15.
- T10 không mở trang trong app được: chỉ báo lý do và mở bằng trình duyệt ngoài.
- Không có react-grid-layout: lưới kéo thả phải tự viết.
- Không có bộ đóng gói của Tauri: dùng công cụ đóng gói riêng (đề xuất cargo-packager), phải đóng gói 2 chương trình và ffmpeg.
- Blitz còn mới: có thể thiếu CSS hoặc lỗi. Phải thử ở giai đoạn 0; nếu không đạt thì chuyển cửa sổ chính sang Slint bằng một ADR mới.
- Giấy phép Slint (GPLv3 hoặc miễn phí có ghi công) cần chốt trước khi phát hành rộng.

## Cần kiểm ở giai đoạn 0 (`PENDING_CONFIRMATION`)

- Phiên bản Dioxus native/Blitz dùng được, và nó vẽ đúng lưới tin cùng nội dung bài.
- Slint: cửa sổ không viền, trong suốt, luôn trên cùng trên Windows, Linux X11, Wayland.
- Khay hệ thống chạy cùng vòng lặp sự kiện của Slint trên Linux.
- Symphonia + cpal phát và tua đúng các định dạng ở N1.
- IPC local socket trên cả hai hệ điều hành.
