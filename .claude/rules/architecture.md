---
paths:
  - "crates/**"
  - "apps/**"
---

# Architecture boundaries (tóm tắt — nguồn: spec.md "Kiến trúc và dữ liệu", docs/adr/ADR-001-ui-stack.md)

2 tiến trình, không WebView. Bố cục đề xuất, chốt sau giai đoạn 0 (cập nhật bảng này khi có ADR):

| Thành phần | Trách nhiệm | Không được |
|---|---|---|
| `crates/news-core` | Tải feed/trang (reqwest), phân tích RSS/Atom (feed-rs), sitemap (quick-xml), quét HTML (scraper), tìm feed (T2), lọc HTML (ammonia), quy tắc quét lịch sự | Phụ thuộc UI; vượt lớp chặn bot; trả HTML chưa lọc |
| `crates/music-core` | Thư viện nhạc, giải mã (Symphonia), kiểm tra file phát được, quy trình tải N15, gọi ffmpeg | Phụ thuộc UI; xuất tiếng; tải từ nguồn không cho tải |
| `crates/storage` | SQLite (rusqlite, WAL), migration, truy vấn | Chứa logic quét/tải; sửa migration đã phát hành |
| `crates/ipc` | Kiểu tin nhắn `app` ↔ `player` (serde, JSON lines), kết nối local socket (interprocess) | Chứa logic phát nhạc hay UI |
| `apps/app` | Dioxus native (Blitz): lưới tin, nguồn, thư viện, playlist, nhãn, thống kê, hàng đợi N15, cài đặt; khởi động `player` nếu chưa chạy | Phát tiếng; chạy JavaScript ngoài; render HTML chưa lọc |
| `apps/player` | Slint: đảo nhạc; khay; xuất tiếng (cpal) từ bộ giải mã của `music-core`; nguồn sự thật về trạng thái phát | Ghi dữ liệu ngoài `plays` và cài đặt phát nhạc; phát file ngoài thư viện |

- Phụ thuộc: `app` → `news-core`, `music-core`, `storage`, `ipc`; `player` → `music-core`, `storage`, `ipc`. Các crate trong `crates/` không phụ thuộc nhau, trừ khi có ADR. Không có vòng lặp.
- Logic phân tích (parser, nhận diện link bài, resolver nguồn N15) là hàm thuần, nhận bytes/chuỗi và trả kết quả, để test bằng fixture ghi sẵn không cần mạng.
- `app` không gọi API phát nhạc trực tiếp; mọi điều khiển đi qua `ipc`. `app` hỏi lại trạng thái khi kết nối.
- Đóng cửa sổ chính: `app` thoát, `player` tiếp tục. Thoát từ khay: đóng cả hai.
- Schema đổi bằng migration mới trong `storage`.
- Quyết định kiến trúc mới → ADR mới trong `docs/adr/`; không tự sửa ADR đã chốt.
