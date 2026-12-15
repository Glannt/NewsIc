# AGENTS.md
# Agent Operating Rules — App desktop tin tức và nhạc

> **Purpose:** Hợp đồng vận hành bắt buộc cho mọi AI coding agent, reviewer và automation trong repo này.
>
> **Project:** App desktop đọc tin RSS/trang báo và nghe nhạc thư viện riêng (Rust: Slint + Symphonia + SQLite, không WebView, 2 tiến trình `app` và `player`), Windows và Linux
> **Baseline date:** 2026-12-09
> **Primary language:** tiếng Việt cho tài liệu và giao diện; tiếng Anh cho identifier
> **Method:** Specification-Driven Development (SDD)

---

## 1. Nguồn sự thật và thứ tự ưu tiên

1. `AGENTS.md` — cách agent làm việc, an toàn, quy tắc kỹ thuật.
2. `spec.md` — phạm vi, chức năng (T1–T10, N1–N15), tiêu chí "Đạt khi", kiến trúc, dữ liệu, rủi ro.
3. `tasks.md` — task theo giai đoạn, phụ thuộc, trạng thái.
4. `docs/adr/` — quyết định kiến trúc đã chốt.

Khi tài liệu xung đột: không tự chọn. Ghi điểm cần chốt vào mục "Các điểm cần bạn chốt" của `spec.md` (đề xuất, không tự tick) hoặc báo trong kết quả task.

### 1.1 Không bịa dữ kiện

Không bịa: cấu trúc HTML/RSS/sitemap của một trang cụ thể, hành vi API của SoundCloud/Jamendo/Internet Archive, định dạng mà Symphonia giải mã được, khả năng hiện tại của Slint, kết quả test. Chưa kiểm được thì ghi `UNKNOWN` / `PENDING_CONFIRMATION` và đưa vào việc thử ở giai đoạn 0.

---

## 2. Quy trình task (SDD)

### Trước khi code
1. Xác định task ID trong `tasks.md`, mã chức năng (T*, N*) và tiêu chí "Đạt khi" trong `spec.md`.
2. Đọc code, test, schema liên quan và quy ước hiện có.
3. Nêu điểm mơ hồ, file/module sẽ đổi và test plan.
4. Thiếu quyết định của chủ dự án → đánh dấu `BLOCKED`, không code theo phỏng đoán.

### Trong khi code
1. Chỉ làm đúng phạm vi task; thay đổi nhỏ, không refactor lan rộng.
2. Giữ ranh giới trong `.claude/rules/architecture.md`.
3. Test đi cùng code trong cùng một thay đổi.
4. Không thêm dependency khi chưa nêu lý do, license, tình trạng bảo trì, tác động bảo mật và dung lượng bộ cài.
. Giao diện phải co giãn theo `spec.md` mục "Giao diện co giãn": không gán cứng `px` trong component, kích thước lấy từ layout và token chung. Làm tới màn hình nào thì đảm bảo co giãn tới màn hình đó; chạy thử ở 4 cỡ trong tiêu chí "Đạt khi" trước khi báo xong.

### Sau khi code
1. Chạy format, lint, type check và test liên quan (lệnh ở `.claude/rules/coding-standards.md`).
2. Xem lại diff: không có thay đổi lạc đề, secret, dữ liệu cá nhân, file nhạc thật.
3. Báo: task ID, chức năng đã đáp ứng, file đổi, lệnh đã chạy + kết quả, giới hạn còn lại.
4. Chỉ đánh `DONE` khi đạt "Đạt khi"; còn lại dùng `IN_REVIEW` hoặc `BLOCKED`.

---

## 3. Ranh giới pháp lý và an toàn (không thương lượng)

- **Tải nhạc (N15):** chỉ tải khi nguồn cho phép tải (link file trực tiếp, link tải công khai, SoundCloud `downloadable`, Jamendo, Internet Archive). Không viết code tải, tách hoặc giải mã luồng từ YouTube, luồng phát trực tuyến, nội dung DRM. Không tích hợp y2mate hay trang chuyển đổi tương tự.
- **Quét trang (T2, T10):** tôn trọng `robots.txt`, User-Agent ghi rõ tên app, giới hạn tốc độ theo `spec.md`. Không vượt lớp chặn bot: không giả dấu vân tay TLS/trình duyệt, không plugin "stealth", không giải CAPTCHA tự động hay dịch vụ giải chặn.
- **Nội dung ngoài:** mọi HTML từ feed/trang phải qua lọc (ammonia) trước khi hiển thị. Không hiển thị nội dung chưa lọc. Không chạy JavaScript từ nguồn ngoài.
- **IPC giữa `app` và `player`:** kênh local socket chỉ cho người dùng hiện tại; `player` kiểm tra mọi tin nhắn, bỏ tin sai định dạng, chỉ phát file nằm trong thư viện của app.
- **Secret:** `client_id` SoundCloud/Jamendo để trong `.env` (không commit), có `.env.example`.
- **File tải về:** kiểm tra đúng là âm thanh/video trước khi đưa vào thư viện; tải vào file tạm, lỗi/huỷ thì xoá. Không chạy file tải về.
- **Đường dẫn:** không ghép đường dẫn từ tên file/tiêu đề lấy từ mạng mà không làm sạch (chống path traversal).

---

## 4. Đa nền tảng

- Mọi tính năng phải chạy trên Windows và Linux (X11 và Wayland). Tính năng chỉ chạy một nơi phải ghi rõ trong spec/ADR kèm cách thay thế.
- Không hardcode đường dẫn hay dấu phân cách; dùng `std::path` và thư mục cấu hình/dữ liệu chuẩn của từng hệ điều hành (crate `directories`).
- Cửa sổ chính và đảo nhạc nhớ kích thước, vị trí, trạng thái phóng to theo `spec.md` mục "Trạng thái cửa sổ".
- Giao diện co giãn ở mọi cỡ cửa sổ và tỉ lệ hiển thị (DPI) 100–200%, theo `spec.md` mục "Giao diện co giãn".
- Kết quả thử ở giai đoạn 0 ghi vào `docs/adr/` (mỗi rủi ro một ADR ngắn: đã thử gì, chạy được không, chọn cách nào).

---

## 5. Git, nhánh và phát hành

- Remote: `https://github.com/Glannt/NewsIc.git`.
- Mỗi task mới bắt đầu từ `main` mới nhất trên một nhánh riêng, tên theo task: `feat/p0-02-blitz-grid`, `fix/...`, `docs/...`. Không commit thẳng lên `main`.
- Xong task thì merge vào `main` qua pull request sau khi CI xanh.
- **Phát hành (từ MVP, hết giai đoạn 4):** tạo nhánh `release-vX.Y.Z` từ `main`. Workflow `.github/workflows/tag.yml` (viết khi tới MVP) đọc tên nhánh `release-vX.Y.Z` và tạo tag `vX.Y.Z`. Ví dụ `release-v0.0.1` → tag `v0.0.1`.
- `main` luôn bằng bản release mới nhất: sau khi tag, `main` phải trỏ tới cùng commit với nhánh release vừa phát hành.

---

## 6. Báo cáo

Kết quả mỗi task, tiếng Việt, ngắn gọn:

```text
Task / chức năng:
File đã đổi:
Lệnh đã chạy + kết quả:
Giới hạn / việc còn lại:
Trạng thái: DONE | IN_REVIEW | BLOCKED (lý do)
```

Không bao giờ nói test pass nếu chưa chạy.
