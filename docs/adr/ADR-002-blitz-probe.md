# ADR-002: Kết quả thử Dioxus native (Blitz) cho cửa sổ chính (P0-02)

- **Trạng thái:** Accepted về chức năng (Blitz vẽ và xử lý được lưới, bài báo). Bộ nhớ: chờ chủ dự án chốt (xem mục "Số đo bộ nhớ")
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

## Số đo bộ nhớ (Windows 11, laptop 2 GPU: AMD tích hợp + NVIDIA rời, mở lưới mẫu)

Đo bằng `Get-Process` và bộ đếm `GPU Process Memory` sau 8 giây chạy, bản release:

| Cấu hình | Working set | Private | GPU dedicated | GPU shared |
| --- | --- | --- | --- | --- |
| Mặc định (wgpu tự chọn) | 156 MB | 366 MB | 228 MB | 28 MB |
| `WGPU_BACKEND=dx12`, `WGPU_POWER_PREF=high` (NVIDIA) | 127 MB | 331 MB | 243 MB | 37 MB |
| `WGPU_BACKEND=dx12`, `WGPU_POWER_PREF=low` (AMD) | 287 MB | 463 MB | 180 MB | 123 MB |
| `WGPU_BACKEND=vulkan`, `WGPU_POWER_PREF=low` | 414 MB | 426 MB | 23 MB | 336 MB |
| `WGPU_BACKEND=gl` | app thoát ngay (vello cần compute shader) | | | |

So sánh: `player` (Slint, femtovg/OpenGL, bản debug) working set 65 MB, private 75 MB, GPU ~12 MB.

**Nguyên nhân RAM cao:** không phải code của app mà là bộ vẽ GPU vello trên wgpu:

1. **Bộ nhớ GPU của vello:** 180–340 MB tuỳ GPU. Trên GPU tích hợp, bộ nhớ "dedicated" và "shared" đều lấy từ RAM hệ thống.
2. **Driver đồ hoạ nạp vào tiến trình:** wgpu dò mọi GPU nên nạp driver của cả AMD và NVIDIA (`amdvlk64.dll` 92 MB, `nvwgf2umx.dll` 84 MB, `amdxc64.dll` 68 MB…), tổng ảnh DLL 240–450 MB. Phần này phần lớn là bộ nhớ ánh xạ dùng chung, nhưng làm tăng private và working set.
3. Mặc định wgpu chọn GPU rời NVIDIA (hiệu năng cao): tốn pin hơn trên laptop.

**Không có bộ vẽ CPU trên desktop:** dioxus-native 0.7.10 chỉ dùng `anyrender_vello_cpu` khi build cho iOS simulator; trên Windows/Linux luôn là vello GPU.

**Rủi ro với mục tiêu "ít RAM hơn tab trình duyệt":** cửa sổ chính dùng 300–450 MB tổng (RAM + bộ nhớ GPU) dù màn hình còn rất đơn giản. Chưa đo một tab trình duyệt cùng nội dung để so (`PENDING_CONFIRMATION`). Giảm nhẹ: cửa sổ chính chỉ chạy khi đang mở; đóng lại thì chỉ còn `player`.

**Lựa chọn (cần chủ dự án chốt):**
- Giữ Blitz, chấp nhận mức này; chờ bộ vẽ CPU cho desktop ở Dioxus 0.8 (đang alpha, chưa kiểm).
- Chuyển cửa sổ chính sang Slint (cùng bộ vẽ với `player`, đo được ~65 MB bản debug) bằng ADR mới; mất lợi thế vẽ HTML của bài báo, phải tự hiển thị nội dung bài dạng văn bản có định dạng.
