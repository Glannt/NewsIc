# ADR-002: Kết quả thử Dioxus native (Blitz) cho cửa sổ chính (P0-02)

- **Trạng thái:** Accepted — giữ Dioxus native cho cửa sổ chính
- **Ngày thử:** 2026-12-15
- **Phiên bản:** `dioxus` 0.7.10 (feature `native`), `dioxus-native` 0.7.10, `blitz-dom` 0.2.4
- **Nền tảng đã thử:** Windows 11 (bản debug). Linux: **chưa thử** (`PENDING_CONFIRMATION`, chạy lại trên Linux X11 và Wayland trước P3-02).

## Đã thử gì

Mã thử ở `apps/app/src/main.rs`, `grid.rs`, `app.css`, `sample_article.html`: lưới 12 cột với 4 khu tin, kéo tiêu đề để dời, kéo góc để đổi cỡ, nút giao diện sáng/tối, trang đọc bài từ HTML mẫu đã lọc bằng `news_core::sanitize_html` (ammonia). Thao tác chuột giả lập bằng `SetCursorPos`/`mouse_event` và chụp màn hình cửa sổ.

## Kết quả

| Hạng mục | Kết quả |
| --- | --- |
| CSS Grid (`grid-template-columns: repeat(12, 1fr)`, `grid-column: x / span w`, `gap`) | Chạy |
| Flexbox, `position: absolute/relative`, `overflow: hidden`, `overflow-y: auto` (cuộn trong khu tin bằng con lăn) | Chạy |
| Biến CSS (`var()`), đổi giao diện sáng/tối bằng class | Chạy |
| `border-radius`, `box-shadow`, `linear-gradient`, `opacity`, `:hover` | Chạy |
| `<style>` trong rsx | Chạy. `document::Style` cũng chạy nhưng in cảnh báo "Changing the props of `Style {}` is not supported" mỗi lần vẽ lại → dùng `style { }` thường |
| `document::Title` đổi tiêu đề cửa sổ | Chạy |
| `onclick`, `onmousedown`, `onmousemove`, `onmouseup` | Chạy; chỉ có `client_coordinates()` |
| Kéo dời và đổi cỡ khu tin | Chạy, bằng cách phủ lưới ô trong suốt khi kéo (xem dưới) |
| `dangerous_inner_html` với HTML đã lọc: h2, p, b/i/u, a, blockquote, ul/ol, table, code | Chạy |
| Ảnh ngoài mạng trong bài: SVG, JPG, JPG qua chuyển hướng 301 | Chạy (ảnh tải không đồng bộ, hiện sau vài giây) |
| Lọc HTML: `<script>`, `<style>`, `on*`, `href="javascript:"` | Bị bỏ đúng (có unit test trong `news-core`) |
| Cuộn cả trang bằng con lăn | Chạy |

## Thiếu hoặc hạn chế (dioxus-native 0.7.10)

- **Không đo được kích thước phần tử:** `onmounted`/`get_client_rect`, `onresize`, `onscroll` gọi `unimplemented!()` (app sẽ panic nếu dùng). `element_coordinates()`, `page_coordinates()`, `screen_coordinates()` cũng `unimplemented!()`.
- **Không có** sự kiện kéo thả HTML (`ondragstart`…), pointer, clipboard, IME (gõ tiếng Việt bằng bộ gõ: chưa thử, cần kiểm ở ô nhập liệu).
- Khoảng trắng đầu phần tử inline bị gộp mất (`span { " 4×3" }` hiện dính chữ) → dùng `margin-left` thay vì khoảng trắng (đã áp dụng).
- Hàng đợi chuột: Blitz dùng vị trí chuột cuối cùng nhận được để xác định phần tử bị nhấn; nhấn mà không có sự kiện di chuột trước đó có thể trúng sai chỗ (chỉ gặp với chuột giả lập).

## Quyết định

1. Giữ Dioxus native cho cửa sổ chính.
2. Lưới kéo thả (T4) dùng cách **phủ lưới ô khi kéo**: khi bấm vào tiêu đề hoặc góc đổi cỡ, vẽ một lớp 12 cột × N hàng ô trong suốt; `onmousemove` của từng ô cho biết chuột đang ở ô nào; độ lệch tính theo số ô (`grid::apply`). Không cần đo pixel.
3. Không dùng `onmounted`, `onresize`, `onscroll`, sự kiện drag/pointer/clipboard cho tới khi dioxus-native hỗ trợ (mỗi lần nâng phiên bản thì kiểm lại).
4. Việc còn lại cho P3-02: xử lý chồng khu tin (hiện các khu có thể đè lên nhau), lưu bố cục vào SQLite.

## Số đo bộ nhớ (Windows, mở lưới mẫu)

- Bản debug: working set ~174 MB, private ~367 MB.
- Bản release: working set ~232 MB, private ~458 MB; file exe 26 MB. Phần lớn có thể là bộ nhớ GPU/driver của bộ vẽ (wgpu/vello) — **chưa xác minh**.
- **Rủi ro với mục tiêu "ít RAM hơn tab trình duyệt":** mức này ngang một tab trình duyệt dù màn hình còn rất đơn giản. Việc cần làm (thêm vào P0-10 / trước P3): đo tách bộ nhớ GPU và bộ nhớ heap, thử bộ vẽ CPU nếu Blitz hỗ trợ, so với một tab trình duyệt mở cùng nội dung. Nếu không giảm được, cân nhắc chuyển cửa sổ chính sang Slint bằng ADR mới. Lưu ý: cửa sổ chính chỉ chạy khi đang mở; đóng lại thì chỉ còn `player`.
