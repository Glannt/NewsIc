# tasks.md — Phân rã công việc

Nguồn: `spec.md` mục "Kế hoạch". Trạng thái: `TODO` | `IN_PROGRESS` | `IN_REVIEW` | `DONE` | `BLOCKED`.
Mỗi task xong khi đạt "Đạt khi" của các mã chức năng trong `spec.md` và qua kiểm tra ở `.claude/rules/coding-standards.md`.

## Giai đoạn 0 — Thử rủi ro (4–5 ngày)

Mỗi việc thử ghi kết quả thành một ADR trong `docs/adr/`.

| ID | Việc | Phụ thuộc | Trạng thái |
| --- | --- | --- | --- |
| P0-01 | Dựng khung: Cargo workspace (`crates/news-core`, `music-core`, `storage`, `ipc`, `apps/app` và `apps/player` Slint), CI chạy fmt/clippy/test trên Windows và Linux | — | IN_REVIEW (CI chưa chạy trên GitHub) |
| P0-02 | Blitz: vẽ thử lưới tin 12 cột có kéo/đổi cỡ và trang đọc bài (HTML đã lọc); ghi CSS/sự kiện thiếu | P0-01 | IN_REVIEW (Blitz chạy được nhưng quá nặng bộ nhớ; ADR-002, thay bằng ADR-003) |
| P0-03 | Phát và tua MP3/M4A/MP4/WAV/OGG bằng Symphonia + cpal trên Windows và Linux; ghi định dạng không giải mã được | P0-01 | TODO |
| P0-04 | Tên `player` trong bộ trộn âm Windows/Linux | P0-03 | TODO |
| P0-05 | Đảo nhạc Slint: không viền, trong suốt, luôn trên cùng (Windows, Linux X11, Wayland) | P0-01 | TODO |
| P0-06 | Khay hệ thống chạy cùng vòng lặp sự kiện Slint (tray-icon, thử ksni trên Linux) | P0-05 | TODO |
| P0-07 | IPC local socket `app` ↔ `player`; `app` khởi động `player`; đóng `app` nhạc vẫn phát; thoát từ khay đóng cả hai | P0-03 | TODO |
| P0-08 | Lấy `client_id` SoundCloud và Jamendo; kiểm SoundCloud còn cho đăng ký ứng dụng không | — | TODO |
| P0-09 | Đóng gói 2 chương trình + ffmpeg (đề xuất cargo-packager): .msi/.exe, .AppImage/.deb | P0-01 | TODO |
| P0-10 | Chốt các điểm còn mở trong `spec.md` (WebM/Opus, giấy phép Slint…) | — | TODO |
| P0-11 | Cửa sổ chính bằng Slint theo mockup Newsic: sáng/tối, 3 kiểu bề mặt; đo RAM so với Blitz; bỏ Dioxus; linker `rust-lld` | P0-02 | IN_REVIEW (Windows xong, Linux chưa thử; ADR-003) |
| P0-12 | Khung giao diện: trang cài đặt (mỗi mục một hàng), trang Chuyên mục nhiều trang có chevron và kéo thả, tab "Chỉnh màn hình" (sửa tiêu đề, đổi chủ đề khu), bộ phân loại chủ đề (T11) với dữ liệu mẫu | P0-11 | IN_REVIEW (Windows xong, chưa lưu bố cục: P1-01) |

## Giai đoạn 1 — Lấy tin (4–5 ngày)

| ID | Việc | Chức năng | Phụ thuộc | Trạng thái |
| --- | --- | --- | --- | --- |
| P1-01 | Schema SQLite + migration (`crates/storage`): `sources`, `articles`, `panels`, `settings`; lưu trạng thái cửa sổ chính; bảng `pages`; lưu bố cục, nguồn, giao diện; lịch dọn tin cũ trong Cài đặt; thanh tiêu đề tự vẽ | — | P0-01 | IN_REVIEW (Windows xong, Linux chưa thử; ADR-004) |
| P1-02 | Tải + phân tích RSS/Atom, lọc HTML, báo lỗi theo nguồn | T1 | P1-01 | IN_REVIEW (tải nền khi mở app và khi thêm nguồn; ETag, làm mới theo chu kỳ ở P1-03) |
| P1-03 | Làm mới bằng tay và theo chu kỳ, ETag/If-Modified-Since | T5 | P1-02 | IN_REVIEW (nút làm mới ở "Tin mới" và Cài đặt; chu kỳ 15 / 30 / 60 phút; VnExpress không gửi ETag/Last-Modified nên vẫn tải lại cả feed, trùng link bị bỏ) |
| P1-04 | Xem bài: tiêu đề, ảnh, tóm tắt, mở trình duyệt | T6 | P1-02 | IN_REVIEW (ảnh dùng ảnh thu nhỏ 360×225; bài trong bảng chuyên mục chưa mở được, làm ở P3) |
| P1-05 | Rà giao diện đã làm cho co giãn: token kích thước trong global, bỏ `px` gán cứng trong component (hiện khoảng 330 chỗ trong `apps/app/ui`), thanh bên thu gọn khi hẹp, chạy thử 4 cỡ theo spec "Giao diện co giãn" | — | P1-03 | IN_REVIEW (token ở `ui/metrics.slint`, test `apps/app/tests/ui_tokens.rs` chặn px; thanh bên chỉ còn biểu tượng dưới 1200px — mốc chờ chốt) |

## Giai đoạn 2 — Quét trang (4–5 ngày)

| ID | Việc | Chức năng | Phụ thuộc | Trạng thái |
| --- | --- | --- | --- | --- |
| P2-01 | Tìm RSS từ trang (thẻ `link`, đường dẫn quen thuộc) | T2 | P1-02 | TODO |
| P2-02 | Đọc sitemap / sitemap tin tức | T2 | P1-02 | TODO |
| P2-03 | Quét HTML: chuyên mục, phân trang, nhận diện link bài, thẻ `og:*` | T2 | P1-02 | TODO |
| P2-04 | Quy tắc lịch sự: `robots.txt`, giới hạn tốc độ, độ sâu, số bài | T2 | P2-03 | TODO |

## Giai đoạn 3 — Bố cục (5–6 ngày)

| ID | Việc | Chức năng | Phụ thuộc | Trạng thái |
| --- | --- | --- | --- | --- |
| P3-01 | Khu vực tin: thêm, xoá, đổi tên, gán nguồn | T3 | P1-04 | TODO |
| P3-02 | Lưới 12 cột tự viết: kéo thả, đổi cỡ, tự lưu; giao diện sáng/tối | T4 | P3-01, P0-02 | TODO |

## Giai đoạn 4 — Nhạc (7–8 ngày)

| ID | Việc | Chức năng | Phụ thuộc | Trạng thái |
| --- | --- | --- | --- | --- |
| P4-01 | Schema: `tracks`, `playlists`, `playlist_items`, `tags`, `track_tags`, `plays` | — | P1-01 | TODO |
| P4-02 | Import file, chép vào thư viện, kiểm tra giải mã được | N1 | P4-01, P0-03 | TODO |
| P4-03 | Thư viện: tìm, sắp xếp, đổi tên, xoá | N2 | P4-02 | TODO (đã có giao diện mẫu: bộ lọc nút bo tròn, danh sách bài có sóng âm) |
| P4-04 | Trình phát (`player`) + điều khiển qua IPC + phát nền + chế độ lặp + trộn bài | N3, N4, N11 | P4-02, P0-07 | TODO (đã có giao diện: hộp hàng chờ, nút trộn, lặp danh sách / lặp một bài có huy hiệu "1") |
| P4-05 | Đảo nhạc nổi | N8 | P4-04, P0-05 | TODO |
| P4-06 | Chạy ngầm ở khay | N9 | P4-04, P0-06, P0-07 | TODO |
| P4-07 | Âm lượng riêng | N10 | P4-04, P0-04 | TODO |
| P4-08 | Yêu thích | N12 | P4-03 | TODO |
| P4-09 | MVP: viết `.github/workflows/tag.yml` (nhánh `release-vX.Y.Z` → tag `vX.Y.Z`), tạo nhánh release đầu tiên (số phiên bản do chủ dự án chốt), đưa `main` về bản release (AGENTS.md §5) | — | P4-01…P4-08 | TODO |

## Giai đoạn 5 — Bổ sung (6–8 ngày)

| ID | Việc | Chức năng | Phụ thuộc | Trạng thái |
| --- | --- | --- | --- | --- |
| P5-01 | Đã đọc, đánh dấu lưu | T7 | P1-04 | TODO |
| P5-02 | Đọc offline | T8 | P1-04 | TODO |
| P5-03 | Trang chặn đọc tự động: báo lý do, mở trình duyệt ngoài | T10 | P2-03 | TODO |
| P5-04 | Playlist kéo đổi thứ tự | N5 | P4-03 | TODO |
| P5-05 | SoundCloud: lưu link, mở trình duyệt ngoài, nút tải nếu cho tải | N6 | P4-03, P0-08 | TODO |
| P5-06 | Nhãn | N13 | P4-03 | TODO |
| P5-07 | Thống kê nghe | N14 | P4-04 | TODO |
| P5-08 | Tải nhạc từ URL: nhận diện nguồn + lấy thông tin | N15 | P4-02, P0-08 | TODO |
| P5-09 | Tải nhạc từ URL: định dạng + hàng đợi + kết quả | N15 | P5-08, P0-09 | TODO |

## Giai đoạn 6 — Phát hành (1–2 ngày)

| ID | Việc | Phụ thuộc | Trạng thái |
| --- | --- | --- | --- |
| P6-01 | Đóng gói .msi/.exe, .AppImage/.deb | Tất cả | TODO |
| P6-02 | Cài và chạy trên máy sạch Windows và Linux | P6-01 | TODO |
