# Spec và kế hoạch: App desktop tin tức và nhạc (bản 4)

Dec 15, 2026 · @glannt · cập nhật từ bản 3 cùng ngày

**Thay đổi so với bản 3:** cửa sổ chính chuyển từ Dioxus native (Blitz) sang Slint vì Blitz tốn bộ nhớ gấp 2–4 lần (đo ở `docs/adr/ADR-003-slint-main-window.md`). Giao diện có 2 chế độ màu và 3 kiểu bề mặt (mục "Giao diện"). Linker dùng `rust-lld`.

**Thay đổi so với bản 2:** bỏ Tauri + React và WebView. Cửa sổ chính dùng Dioxus native (bộ vẽ Blitz); trình phát, đảo nhạc và khay dùng Slint; giải mã nhạc bằng Symphonia. App chạy thành 2 tiến trình nói chuyện qua IPC. Vì không còn WebView: N6 SoundCloud và T10 chuyển sang mở bằng trình duyệt ngoài. Quyết định ghi ở `docs/adr/ADR-001-ui-stack.md`.

**Thay đổi bản 2 so với bản 1:** bỏ Glance; thêm bộ tự quét trang báo (T2); cách xử lý trang chặn bot; yêu thích, nhãn, thống kê nghe, chế độ lặp, tải nhạc từ URL được phép tải (N15).

## Mục tiêu và phạm vi

Một app desktop cho Windows và Linux, gộp hai việc: đọc tin từ nhiều trang báo trên một màn hình tự sắp xếp, và nghe nhạc từ thư viện riêng. App viết hoàn toàn bằng Rust, không dùng WebView, chạy trên máy người dùng, không cần máy chủ, tài khoản hay Docker. Mục tiêu phụ: tốn ít RAM hơn mở tab trình duyệt.

**Trong phiên bản 1:**

- Đọc feed RSS/Atom lấy trực tiếp từ các web
- Dán link trang báo, app tự tìm bài (qua RSS, sitemap hoặc quét HTML)
- Kéo thả, đổi kích thước các khu vực tin
- Import file nhạc/video có sẵn trên máy, tạo playlist, yêu thích, gắn nhãn
- Thống kê bài nghe nhiều, nghe gần đây
- Lưu link SoundCloud, mở bằng trình duyệt; bài cho tải thì tải về theo N15
- Đảo nhạc nổi, chạy ngầm ở khay hệ thống, âm lượng riêng cho app

**Ngoài phạm vi:**

- Tự host RSSHub hoặc dịch vụ cho người khác dùng. Địa chỉ RSSHub công khai vẫn dán được như một feed thường.
- Vượt lớp chặn bot của trang (giả dấu vân tay trình duyệt, giải CAPTCHA tự động, dịch vụ giải chặn)
- App tải hoặc tách nhạc từ YouTube, hay từ bất kỳ nguồn nào không cho tải (luồng phát trực tuyến, nội dung có DRM). App chỉ tải theo N15. File chuyển từ công cụ ngoài được import như file thường, và người dùng chịu trách nhiệm về quyền sử dụng.
- Chạy JavaScript của trang báo; nhúng trình phát web (SoundCloud, YouTube)
- Đồng bộ nhiều máy, bản mobile, macOS

## Phần tin tức

RSS là một file XML trang báo tự đăng công khai; app tải về qua HTTP, không cần đăng ký. Với trang không có RSS, app tự tìm bài trong trang.

| Mã | Chức năng | Đạt khi | Ưu tiên |
| --- | --- | --- | --- |
| T1 | Thêm nguồn bằng URL feed | Đọc được RSS 2.0, Atom; URL sai thì báo lỗi rõ | Bắt buộc |
| T2 | Tự tìm bài từ link trang báo | Dán trang chủ hoặc trang chuyên mục, app lần lượt thử: (1) RSS khai báo trong trang hoặc ở đường dẫn quen thuộc (`/rss`, `/feed`); (2) sitemap tin tức (`sitemap.xml`, sitemap Google News); (3) quét HTML trang chủ, chuyên mục và phân trang, lọc link bài, lấy tiêu đề/ảnh/tóm tắt từ thẻ `og:*`. Hiện cách đang dùng cho từng nguồn | Bắt buộc |
| T3 | Khu vực tin | Thêm, xoá, đổi tên; mỗi khu chứa một hoặc nhiều nguồn | Bắt buộc |
| T4 | Kéo thả, đổi kích thước | Mở lại app vẫn đúng bố cục | Bắt buộc |
| T5 | Làm mới | Bằng tay và theo chu kỳ (mặc định 15 phút với RSS/sitemap, 30 phút với quét HTML) | Bắt buộc |
| T6 | Đọc bài | Xem tiêu đề, ảnh, tóm tắt; mở bài gốc bằng trình duyệt | Bắt buộc |
| T7 | Đã đọc, đánh dấu lưu | Trạng thái còn sau khi đóng app | Nên có |
| T8 | Đọc offline | Mất mạng vẫn xem được tin đã tải | Nên có |
| T9 | Nhập/xuất OPML | Chuyển danh sách nguồn từ trình đọc RSS khác | Để sau |
| T10 | Trang chặn đọc tự động | Trang chặn hoặc chỉ hiện nội dung bằng JavaScript thì khu vực tin báo rõ lý do ("Trang này chặn đọc tự động" / "Trang cần JavaScript") kèm nút mở bằng trình duyệt ngoài | Nên có |
| T11 | Khu tin theo chủ đề | Mỗi khu gắn một chủ đề (Công nghệ, Tự động hoá, Kinh tế, Chính trị, Thế giới, Thể thao, Văn hoá, Sức khoẻ, Giáo dục, Khác) hoặc nguồn (T3). Bài mới tự xếp vào khu có chủ đề trùng: ưu tiên chuyên mục do nguồn ghi (thẻ `<category>`, đoạn đường dẫn như `/kinh-doanh/`), sau đó chấm điểm từ khoá trên tiêu đề và tóm tắt; không khớp thì vào khu "Khác". Bộ phân loại là hàm thuần, test bằng bài mẫu. Nâng lên mô hình nhỏ (TinyML) khi có dữ liệu đã gắn nhãn | Nên có |
| T12 | Chỉnh màn hình | Trong Cài đặt có tab "Chỉnh màn hình": chọn trang (các trang chuyên mục), kéo đầu khu để dời, kéo góc để đổi cỡ, sửa tiêu đề khu, đổi chủ đề khu. Trang "Chuyên mục" chia nhiều trang, chuyển bằng nút chevron trước/sau (biểu tượng SVG); cũng kéo thả được trực tiếp. Khu bị đè thì bị đẩy xuống, hàng trống được dồn lên | Bắt buộc |

**Quy tắc quét (T2):**

- Tôn trọng `robots.txt`; User-Agent ghi rõ tên app
- Mỗi trang tối đa 1 yêu cầu mỗi 2–3 giây; độ sâu mặc định 2 tầng (trang chủ → chuyên mục → phân trang), tối đa 50 bài mới mỗi lần
- Gửi `If-Modified-Since` / `ETag`; chỉ tải bài chưa có trong cơ sở dữ liệu
- Nhận diện link bài: cùng tên miền, đường dẫn có dạng bài (có mã số hoặc đuôi `.html`, đủ dài), bỏ link chuyên mục, tag, tác giả

**Giới hạn:** trang chỉ hiện nội dung bằng JavaScript thì quét HTML không ra bài; trang có paywall chỉ lấy được tóm tắt.

## Phần nhạc

Nhạc phát từ file trên máy (nghe offline). Link SoundCloud được lưu để mở bằng trình duyệt, hoặc tải về theo N15 nếu tác giả cho tải.

| Mã | Chức năng | Đạt khi | Ưu tiên |
| --- | --- | --- | --- |
| N1 | Import MP3, M4A, MP4, WAV, OGG | Chọn nhiều file; app chép vào thư viện riêng; file không giải mã được thì báo rõ | Bắt buộc |
| N2 | Thư viện | Tìm kiếm, sắp xếp, đổi tên, xoá | Bắt buộc |
| N3 | Trình phát | Phát, dừng, tua, âm lượng, trộn bài | Bắt buộc |
| N4 | Phát nền | Chuyển sang đọc tin hoặc đóng cửa sổ chính, nhạc không ngắt | Bắt buộc |
| N5 | Playlist | Tạo, kéo đổi thứ tự bài | Nên có |
| N6 | SoundCloud | Dán link bài hoặc playlist, lưu lại với tên và ảnh bìa; bấm phát thì mở bằng trình duyệt ngoài; bài cho tải thì có nút tải theo N15 | Nên có |
| N7 | Bảng media của hệ điều hành | Hiện bài đang phát và phím điều khiển trong bảng media của Windows, Linux | Để sau |
| N8 | Đảo nhạc nổi | Cửa sổ nhỏ không viền, luôn ở trên cùng; thu gọn hiện tên bài, di chuột thì mở ra nút phát/dừng, chuyển bài, thanh tua | Bắt buộc |
| N9 | Chạy ngầm | Đóng cửa sổ chính thì app thu xuống biểu tượng ở khay hệ thống, nhạc vẫn phát; mở lại cửa sổ chính và thoát hẳn từ menu biểu tượng | Bắt buộc |
| N10 | Âm lượng riêng | Thanh âm lượng của app tách khỏi âm lượng tổng; app hiện thành một dòng riêng trong bộ trộn âm của hệ điều hành | Bắt buộc |
| N11 | Chế độ lặp | Nút xoay vòng: tắt → lặp cả danh sách → lặp một bài; nhớ chế độ sau khi đóng app | Bắt buộc |
| N12 | Yêu thích | Nút ♥ trên mỗi bài; mục "Bài đã thích" phát được như một playlist | Bắt buộc |
| N13 | Nhãn | Tạo nhãn tự đặt (vui, buồn, tập trung…); một bài có nhiều nhãn; bấm nhãn để phát cả nhóm | Nên có |
| N14 | Thống kê nghe | Nghe quá 30 giây hoặc quá nửa bài thì tính một lượt; có mục "Nghe nhiều nhất" (tuần, tháng, mọi lúc) và "Nghe gần đây" | Nên có |
| N15 | Tải nhạc từ URL | Dán link bài, link playlist/album hoặc link file; app tải về thư viện khi nguồn cho phép tải, chọn được định dạng, nhiều bài chạy theo hàng đợi. Chi tiết ở mục "Quy trình tải nhạc (N15)" | Nên có |

Âm lượng riêng chỉ là mức của app so với âm lượng tổng: kéo âm lượng tổng xuống vẫn làm nhỏ cả app. Trên Linux, bộ trộn âm phụ thuộc PulseAudio hoặc PipeWire.

MP4 chỉ phát phần tiếng; app không có khung xem video.

### Quy trình tải nhạc (N15)

| Bước | Việc | Chi tiết |
| --- | --- | --- |
| 1. Nhập URL | Nhận link bài, link playlist/album, hoặc link thẳng tới file | Kiểm tra URL hợp lệ (chỉ `http`/`https`); dán nhiều dòng thì mỗi dòng là một URL |
| 2. Nhận diện nguồn | Xác định nền tảng và nguồn có cho tải không | **Cho tải:** link thẳng tới file âm thanh/video; trang có link tải công khai hoặc thẻ `<audio>`/`<source>`/`og:audio` trỏ tới file; SoundCloud có bật nút tải (API, trường `downloadable`); Jamendo (API); Internet Archive (API). **Không cho tải:** YouTube, luồng phát trực tuyến, nội dung DRM, nguồn không rõ. Báo lý do cụ thể, không tải |
| 3. Lấy thông tin | Tên bài, tác giả, thời lượng, ảnh bìa; với playlist/album thì lấy danh sách bài | Lấy từ API của nguồn, thẻ `og:*` của trang, hoặc tiêu đề HTTP của file. Hiện danh sách để người dùng tick chọn hoặc bỏ từng bài; bài không cho tải trong playlist hiện xám, không chọn được |
| 4. Chọn định dạng | MP3 / MP4 (AAC) / WebM (Opus, `PENDING_CONFIRMATION`, xem điểm cần chốt) / giữ gốc; chọn chất lượng | Mặc định: giữ gốc. Chất lượng: 128 / 192 / 320 kbps, không vượt chất lượng của file gốc. Nhớ lựa chọn lần trước |
| 5. Hàng đợi tải và xử lý | Tải từng bài, chuyển định dạng nếu cần, theo dõi tiến trình | Tải song song tối đa 2 bài; mỗi bài có trạng thái: chờ → đang tải (%) → đang chuyển → xong / lỗi. Có nút huỷ, thử lại. Tải ra file tạm, xong mới chuyển vào thư viện; lỗi hay huỷ thì xoá file tạm. Kiểm tra file là âm thanh/video thật và Symphonia giải mã được trước khi đưa vào thư viện |
| 6. Kết quả | Nhiều file nhạc trong thư viện | Mỗi file thành một bài trong `tracks`, kèm link gốc, tác giả, ảnh bìa. Tải từ playlist thì tự tạo playlist cùng tên (N5). Dùng được ngay với yêu thích, nhãn, thống kê, phát offline |

Hàng đợi chỉ nằm trong bộ nhớ: thoát app giữa chừng thì các bài chưa xong phải thêm lại.

## Giao diện

&#91;embedded content: phác thảo màn hình chính\]

Lưới tin có 12 cột; bố cục lưu tự động sau mỗi lần kéo. App hỗ trợ giao diện sáng và tối. Màu nền: tối Charcoal / Slate Dark (`#12151C`–`#181A20`), sáng Warm Off-White / Paper Cream (`#F8F6F1`–`#FAF9F6`). Người dùng chọn một trong 3 kiểu bề mặt: phẳng nổi nhẹ (Flat Solid with Subtle Elevation), kính mờ trong suốt (Frosted / Translucent Layer), gradient lưới mềm (Soft Mesh / Ambient Gradient). Chế độ màu và kiểu bề mặt được lưu. Thanh bên phần nhạc gồm: Thư viện, Bài đã thích, Nghe gần đây, Nghe nhiều nhất, các nhãn, các playlist.

&#91;embedded content: đảo nhạc nổi · 2 trạng thái\]

Đảo nhạc là cửa sổ riêng, nằm giữa mép trên màn hình và luôn ở trên các cửa sổ khác. Đóng cửa sổ chính thì app thu xuống khay hệ thống và đảo vẫn hiện khi có nhạc.

**Trang cài đặt:** thanh bên có tab "Cài đặt chung" và "Chỉnh màn hình" (T12). Mỗi mục cài đặt là một hàng: tiêu đề và mô tả bên trái, điều khiển bên phải. Cài đặt chung gồm: nguồn tin (dán link, danh sách nguồn có nút xoá); giao diện (nhóm tab chỉ có biểu tượng: sáng, tối, theo hệ thống); nền (nhóm tab: Trơn, Chuyển màu, Kính mờ); giữ tin trong 7 / 30 / 90 ngày; lịch dọn tin cũ mỗi 6 giờ / 12 giờ / mỗi ngày kèm nút "Dọn ngay" và thời điểm dọn gần nhất. Dọn tin chạy trong app (kiểm lúc mở và mỗi 10 phút, dọn trên luồng nền), xoá bài tải về quá hạn trừ bài đã lưu (T7), rồi thu hồi dung lượng file CSDL. Mọi thay đổi lưu ngay vào SQLite.

**Cửa sổ chính không viền:** app tự vẽ thanh tiêu đề (kéo để dời, nhấn đúp để phóng to, nút thu nhỏ / phóng to / đóng) và tự xử lý kéo mép để đổi cỡ, để nền phủ cả thanh tiêu đề, thanh bên và thanh nhạc. Xem `docs/adr/ADR-004-frameless-window.md`.

**Ảnh bài:** app tải ảnh của bài (từ feed), cắt vừa khung 360×225, lưu JPEG trong thư mục cache của người dùng (tên file là băm của link ảnh); 60 bài mới nhất có ảnh trên giao diện, còn lại dùng ô màu giữ chỗ. Ảnh cũ bị xoá theo lịch dọn tin.

**Giao diện nhạc (chủ dự án chốt 2026-12-15, dữ liệu mẫu tới giai đoạn 4):** trang "Thư viện" có hàng nút lọc bo tròn ở trên (Tất cả, Bài hát, Nghệ sĩ, Album, Playlist); mỗi bài một hàng: ảnh bìa, nút phát, nghệ sĩ, tên bài, thời điểm thêm, nhãn, sóng âm có tiến độ và độ dài; không có bình luận, lượt thích, chia sẻ, đăng lại, lượt nghe. Nút hàng chờ ở góc phải thanh nhạc mở hộp "Tiếp theo" (bài đang phát, danh sách chờ, nút Xoá, nút đóng; bấm ra ngoài thì đóng). Nút lặp xoay vòng: tắt → lặp cả danh sách → lặp một bài (có huy hiệu "1"). Hộp hàng chờ trượt từ dưới lên và hiện dần khi mở. Không có cột "Đang phát" bên phải; bài đang phát chỉ nằm ở thanh nhạc và hộp hàng chờ.

**Đọc bài trong app (chưa nằm trong phạm vi):** RSS chỉ có tiêu đề, ảnh, một câu tóm tắt và link (đã kiểm feed VnExpress ngày 2026-12-15). Thân bài VnExpress nằm sẵn trong HTML tĩnh nên lấy được bằng tải trang + `scraper` + ammonia, không cần WebView. Trang nào chỉ hiện nội dung bằng JavaScript thì xử lý như T10 (mở trình duyệt). Các báo khác: `PENDING_CONFIRMATION`, kiểm khi thêm nguồn.

**Trạng thái cửa sổ:** lần đầu mở, cửa sổ chính có kích thước mặc định và nằm giữa màn hình chính. Khi đóng, app lưu rộng, cao, vị trí và trạng thái phóng to vào thư mục cấu hình của người dùng; lần sau khôi phục lại. Vị trí đã lưu nằm ngoài màn hình thì quay về giữa; kích thước bị kẹp theo màn hình, có kích thước tối thiểu. Đảo nhạc nhớ vị trí theo cách tương tự.

**Giao diện co giãn (responsive, chủ dự án chốt 2026-12-15):** mọi màn hình dùng được ở mọi cỡ cửa sổ, từ cỡ tối thiểu tới phóng to, trên màn hình 1366×768 tới 4K, tỉ lệ hiển thị (DPI) 100–200%.

- Không gán cứng kích thước bằng `px` trong component. Rộng, cao lấy từ layout: kéo giãn (`horizontal-stretch`, `vertical-stretch`), tỉ lệ theo phần tử cha, `min-*` / `max-*`.
- Khoảng cách, bo góc, cỡ chữ, cỡ biểu tượng, chiều cao hàng lấy từ token chung trong global (`Theme` hoặc global kích thước riêng), không viết số `px` rải rác trong component. Đổi token là đổi cả app.
- Chỉ được ghi số `px` ở: nơi khai báo token, viền 1px, kích thước tối thiểu cửa sổ. Trong Slint `px` là px logic (đã nhân DPI); không dùng `phx`.
- Nội dung dài thì xuống dòng hoặc cắt có dấu "…"; không tràn, không đè nhau, không thanh cuộn ngang. Danh sách, lưới, thẻ tự dàn lại theo chiều rộng.
- Cửa sổ hẹp: thanh bên thu lại chỉ còn biểu tượng (ngưỡng: xem "Các điểm cần bạn chốt").
- **Đạt khi:** mỗi màn hình mới hoặc sửa được chạy thử ở 4 cỡ: cỡ tối thiểu, 1280×760, phóng to trên 1920×1080, và tỉ lệ hiển thị 150%. Không có chữ mất nghĩa, phần tử tràn hay đè, thanh cuộn ngang. Làm tới màn hình nào thì đạt tới màn hình đó; giao diện làm trước quy tắc này được rà ở task P1-05.

## Kiến trúc và dữ liệu

App gồm 2 tiến trình, đều viết bằng Rust, không dùng WebView:

| Tiến trình | Giao diện | Việc |
| --- | --- | --- |
| `app` (cửa sổ chính) | Slint | Lưới tin, quản lý nguồn, thư viện nhạc, playlist, nhãn, thống kê, hàng đợi N15, cài đặt. Đóng cửa sổ thì tiến trình thoát hẳn để giải phóng RAM |
| `player` (chạy nền) | Slint | Giải mã và phát nhạc, đảo nhạc, biểu tượng khay. Chạy suốt khi có nhạc hoặc khi app đang mở; menu khay mở lại cửa sổ chính hoặc thoát cả hai |

- Mở app: `app` khởi động; nếu `player` chưa chạy thì `app` khởi động `player`.
- `app` gửi lệnh cho `player` (phát danh sách, dừng, tua, chuyển bài, âm lượng, chế độ lặp); `player` gửi lại trạng thái (bài đang phát, vị trí, đang phát/dừng).
- Cả hai mở chung một file SQLite. `player` chỉ ghi `plays` và cài đặt phát nhạc; `app` ghi phần còn lại.

&#91;embedded content: kiến trúc app\]

| Thành phần | Đề xuất |
| --- | --- |
| Cửa sổ chính | Slint (ADR-003) |
| Trình phát, đảo nhạc | Slint |
| Giải mã nhạc | Symphonia (MP3, AAC-LC trong M4A/MP4, WAV, Vorbis trong OGG) |
| Xuất âm thanh | cpal (WASAPI trên Windows; ALSA/PulseAudio/PipeWire trên Linux) |
| Biểu tượng khay | tray-icon (hoặc ksni trên Linux, chốt ở giai đoạn 0) |
| IPC giữa 2 tiến trình | Local socket (named pipe trên Windows, Unix socket trên Linux) qua crate interprocess; mỗi dòng một tin nhắn JSON |
| Lưới kéo thả | Tự viết bằng Slint (12 cột, kéo, đổi cỡ) |
| Tải feed, trang, file nhạc | reqwest |
| Phân tích RSS/Atom | feed-rs |
| Phân tích sitemap | quick-xml |
| Quét HTML | scraper (bộ chọn CSS) |
| Lọc HTML trước khi hiển thị | ammonia |
| Lưu dữ liệu | SQLite qua rusqlite, chế độ WAL |
| Chuyển định dạng (N15) | ffmpeg đi kèm bộ cài, gọi như chương trình ngoài (thêm khoảng 80 MB) |
| Mở trình duyệt ngoài | crate open |
| Đóng gói | Windows: .msi hoặc .exe; Linux: .AppImage và .deb (công cụ chốt ở giai đoạn 0, đề xuất cargo-packager) |
| Âm lượng riêng | Mức âm lượng nhân vào mẫu âm thanh trong `player`, lưu trong cài đặt. `player` là tiến trình phát tiếng nên hiện một dòng riêng trong bộ trộn âm |

| Bảng dữ liệu | Trường chính |
| --- | --- |
| sources | id, url, tên, khu vực, cách lấy (rss, sitemap, html), lần tải gần nhất, ETag, lỗi gần nhất |
| articles | id, source\_id, guid hoặc url, tiêu đề, link, ảnh, tóm tắt, ngày, đã đọc, đã lưu |
| panels | id, tên, x, y, rộng, cao |
| tracks | id, tên, nguồn (file, tải từ URL, hoặc SoundCloud), đường dẫn hoặc link, link gốc, tác giả, thời lượng, yêu thích |
| playlists, playlist\_items | tên playlist; bài và thứ tự |
| tags, track\_tags | tên nhãn; bài và nhãn |
| plays | track\_id, thời điểm nghe |
| settings | chế độ lặp, trộn bài, âm lượng, giao diện… |

**Yêu cầu an toàn:**

- Nội dung lấy từ trang báo phải được lọc HTML (ammonia) trước khi hiển thị; giao diện Slint chỉ hiện văn bản thuần lấy từ HTML đã lọc.
- App không chạy JavaScript từ nguồn ngoài.
- Kênh IPC chỉ mở cho người dùng hiện tại trên máy; `player` kiểm tra mọi tin nhắn nhận được, bỏ tin sai định dạng, chỉ phát file nằm trong thư viện của app.

## Kế hoạch

Khoảng 31–39 ngày làm việc cho một lập trình viên toàn thời gian. Đây là ước tính, chưa tính thời gian học Rust và Slint nếu mới bắt đầu.

| Giai đoạn | Việc chính | Xong khi | Ngày công |
| --- | --- | --- | --- |
| 0. Thử rủi ro | Dựng khung 2 tiến trình; trên cả hai hệ điều hành thử: giao diện cửa sổ chính (Blitz, sau đó Slint theo ADR-003), phát và **tua** MP3/M4A/MP4/WAV/OGG bằng Symphonia + cpal, tên trong bộ trộn âm, đảo nhạc Slint (không viền, trong suốt, luôn trên cùng), khay cùng vòng lặp sự kiện của Slint, IPC, lấy `client_id` API SoundCloud và Jamendo, đóng gói ffmpeg và 2 tiến trình | Chạy được, hoặc đã chọn cách thay thế | 4–5 |
| 1. Lấy tin | T1, T5, T6; SQLite | Thêm 5 nguồn RSS thật, đọc được, mở lại vẫn còn | 4–5 |
| 2. Quét trang | T2 | Dán 5 trang báo thật không dùng link RSS, app tự ra danh sách bài | 4–5 |
| 3. Bố cục | T3, T4 | Kéo, đổi cỡ, khởi động lại vẫn đúng | 5–6 |
| 4. Nhạc | N1–N4, N8–N12 | Import và phát, đảo nổi, chạy ngầm, âm lượng riêng, lặp, yêu thích | 7–8 |
| 5. Bổ sung | T7, T8, T10, N5, N6, N13, N14, N15 | Đạt tiêu chí ở hai bảng chức năng | 6–8 |
| 6. Phát hành | Đóng gói, thử trên máy sạch | Cài và chạy được trên Windows và Linux | 1–2 |

Hết giai đoạn 4 là có bản dùng được hằng ngày. T9 và N7 để cho phiên bản sau.

## Rủi ro và điểm cần chốt

Rủi ro Blitz đã xử lý ở giai đoạn 0: cửa sổ chính chuyển sang Slint (ADR-003).

| Rủi ro | Cách xử lý |
| --- | --- |
| Slint chưa có làm mờ nền (backdrop blur); kiểu "kính mờ" chỉ là lớp bán trong suốt | Chấp nhận ở v1; xem lại khi Slint hỗ trợ |
| Lưới kéo thả phải tự viết, không có thư viện sẵn | Giới hạn ở 12 cột, kéo và đổi cỡ theo ô; cộng thêm ngày công ở giai đoạn 3 |
| Symphonia không giải mã Opus và HE-AAC; một số M4A hoặc WebM không phát được | Kiểm tra lúc import (N1) và lúc tải (N15); báo rõ, hoặc chuyển sang MP3 bằng ffmpeg nếu người dùng đồng ý |
| Khay hệ thống trên Linux cần vòng lặp GTK (tray-icon) có thể xung đột với vòng lặp sự kiện của Slint | Thử ở giai đoạn 0; thay thế: ksni (StatusNotifierItem, không cần GTK) |
| Đảo nhạc luôn ở trên cùng, nền trong suốt có thể chạy không ổn trên Linux (Wayland, một số môi trường desktop) | Thử ở giai đoạn 0; nếu lỗi, đảo là cửa sổ nhỏ có viền |
| 2 tiến trình lệch trạng thái hoặc `player` chạy mồ côi | `player` là nguồn sự thật về trạng thái phát; `app` hỏi lại trạng thái khi kết nối; thoát từ khay thì đóng cả hai |
| Giấy phép Slint: GPLv3, hoặc giấy phép miễn phí bản quyền cho app desktop có điều kiện ghi công | Dùng cá nhân không vướng; chốt giấy phép trước khi phát hành rộng |
| Build trên Linux cần thư viện hệ thống (ALSA dev cho cpal, có thể GTK cho khay) | Ghi rõ gói cần cài trong README và CI |
| Trang báo chặn tải tự động (Cloudflare…) | Ưu tiên RSS, sitemap; tải chậm, lịch sự; vẫn không được thì báo lỗi theo nguồn và cho mở bằng trình duyệt ngoài (T10). Không vượt lớp chặn |
| Trang đổi giao diện làm quét HTML ra sai | Quét dựa trên thẻ `og:*` và dạng đường dẫn, không dựa vào giao diện riêng từng trang; báo lỗi khi nguồn không ra bài |
| Trang hiện nội dung bằng JavaScript | Thử RSS và sitemap trước; nếu cả hai không có thì báo theo T10 |
| Một số web trả XML sai chuẩn | Báo lỗi theo từng nguồn |
| Tải nhạc qua công cụ chuyển đổi YouTube có thể vi phạm điều khoản và bản quyền; trang loại này hay có quảng cáo độc hại | App không tích hợp; chỉ import file bạn có quyền dùng |
| Âm lượng riêng không độc lập hoàn toàn với âm lượng tổng | Ghi rõ trong app |

Các điểm cần bạn chốt (đang tạm theo đề xuất):

- [ ] Giao diện co giãn: cỡ cửa sổ tối thiểu và ngưỡng thu thanh bên? Đề xuất: tối thiểu 960×600; hẹp hơn 1200 px logic thì thanh bên chỉ còn biểu tượng.
- [ ] Giữ tin cũ bao lâu? Đề xuất: 30 ngày, trừ bài đã lưu.
- [ ] Ngôn ngữ giao diện? Đề xuất: tiếng Việt.
- [ ] Đảo nhạc luôn hiện hay chỉ hiện khi có nhạc? Đề xuất: chỉ hiện khi có nhạc.
- [ ] Độ sâu và số bài mỗi lần quét? Đề xuất: 2 tầng, tối đa 50 bài mới.
- [ ] Ngưỡng tính một lượt nghe? Đề xuất: quá 30 giây hoặc quá nửa bài.
- [ ] Nhãn có sẵn khi mới cài? Đề xuất: không có sẵn, người dùng tự tạo.
- [ ] N15 có giữ định dạng WebM (Opus) không? Symphonia không giải mã Opus, nên file WebM tải về sẽ không phát được nếu không thêm bộ giải mã Opus (thư viện C libopus). Đề xuất: bỏ WebM ở phiên bản 1, chỉ MP3 / MP4 (AAC) / giữ gốc.
- [ ] Giấy phép Slint cho bản phát hành: GPLv3 hay giấy phép miễn phí có ghi công? Đề xuất: giấy phép miễn phí có ghi công (dòng "Made with Slint" trong mục Giới thiệu).
