# ADR-003: Cửa sổ chính chuyển sang Slint, bỏ Dioxus native (Blitz)

- **Trạng thái:** Accepted (chủ dự án chốt 2026-12-15: "thay cửa sổ thành slint, sau đó đo nếu blitz của dioxus quá nặng thì migrate loại bỏ")
- **Thay thế một phần:** ADR-001 (phần cửa sổ chính dùng Dioxus native). Phần còn lại của ADR-001 giữ nguyên: không WebView, 2 tiến trình, Slint cho `player`, Symphonia + cpal.
- **Dựa trên số đo:** ADR-002

## Bối cảnh

ADR-002 cho thấy Blitz vẽ được lưới tin và bài báo, nhưng bộ vẽ GPU (vello trên wgpu) tốn nhiều bộ nhớ, và dioxus-native 0.7.10 không có bộ vẽ CPU trên desktop. Spec đặt mục tiêu phụ "tốn ít RAM hơn mở tab trình duyệt".

## Đã thử

Dựng lại cửa sổ chính bằng Slint 1.19.1 theo mockup Newsic: thanh trên (tìm kiếm, sáng/tối, cài đặt), thanh bên (tin tức, âm nhạc, playlist), tin nổi bật + 3 thẻ bài, cột "Đang phát" + "Tiếp theo", thanh phát nhạc (lặp N11, trộn bài, tua, âm lượng). Dữ liệu mẫu, chưa nối dữ liệu thật.

Đo trên cùng máy, cùng cách đo như ADR-002 (Windows 11, laptop AMD tích hợp + NVIDIA rời, bản release, sau 8 giây chạy, wgpu/Slint tự chọn GPU):

| Cửa sổ chính | Working set | Private | GPU dedicated | GPU shared | File exe |
| --- | --- | --- | --- | --- | --- |
| Dioxus native 0.7.10 (Blitz, màn hình lưới mẫu) | 156 MB | 366 MB | 228 MB | 28 MB | 25,6 MB |
| Slint 1.19.1 (bộ vẽ mặc định, màn hình Newsic đầy đủ hơn) | 82 MB | 138 MB | 47 MB | 22 MB | 14,3 MB |

Slint dùng khoảng một nửa working set, khoảng 1/3 private và khoảng 1/4 bộ nhớ GPU, dù màn hình nhiều thành phần hơn. Build nhanh hơn, không cần Python 3 (build script `stylo`), và chỉ còn một bản `fontique` nên hết xung đột fontconfig trên Linux (PR #1 không còn cần).

## Quyết định

1. Cửa sổ chính (`apps/app`) viết bằng Slint: giao diện trong `apps/app/ui/*.slint`, biên dịch bằng `slint-build`, logic trong Rust.
2. Bỏ hẳn `dioxus` khỏi workspace. `slint` nâng lên 1.19.1 (không còn bị Blitz ghim `image`).
3. Giao diện có 2 chế độ màu và 3 kiểu bề mặt, chọn trong hộp cài đặt:
   - Tối: Charcoal / Slate Dark `#12151C`–`#181A20`. Sáng: Warm Off-White / Paper Cream `#F8F6F1`–`#FAF9F6`.
   - Phẳng nổi nhẹ (Flat Solid with Subtle Elevation), Kính mờ trong suốt (Frosted / Translucent Layer), Gradient lưới mềm (Soft Mesh / Ambient Gradient).
4. Linker: `rust-lld` (đi kèm toolchain). Windows khai báo trong `.cargo/config.toml`; Linux x86_64 đã dùng `rust-lld` mặc định từ Rust 1.90.

## Hệ quả

- Slint không vẽ HTML. T6 chỉ cần tiêu đề, ảnh, tóm tắt và mở bài gốc bằng trình duyệt, nên tóm tắt hiển thị dạng văn bản thuần: lọc bằng ammonia rồi lấy chữ (làm ở P1-04). `sanitize_html` trong `news-core` vẫn giữ.
- Slint chưa có làm mờ nền phía sau (backdrop blur). Kiểu "kính mờ" là lớp bán trong suốt + viền sáng trên nền gradient, không mờ thật nội dung phía sau.
- Lưới tin kéo/đổi cỡ (P3-02) viết bằng `TouchArea` của Slint; Slint đo được kích thước phần tử nên không cần lớp phủ ô như bản Blitz.
- Lựa chọn màu/kiểu bề mặt chưa được lưu; lưu vào bảng `settings` ở P1-01 cùng trạng thái cửa sổ.
- Linux chưa chạy thử giao diện (`PENDING_CONFIRMATION`).
- Giấy phép Slint: vẫn theo quyết định ở spec (bản royalty-free, ghi công).
