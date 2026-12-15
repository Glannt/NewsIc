# ADR-004: Cửa sổ chính không viền, tự vẽ thanh tiêu đề

- **Trạng thái:** Accepted (chủ dự án yêu cầu 2026-12-15: "Background là ăn hết tất cả kể cả sidebar, dock music hay là cả cái như hình" — hình là thanh tiêu đề của Windows)
- **Liên quan:** ADR-003 (Slint), spec "Trạng thái cửa sổ"

## Bối cảnh

Thanh tiêu đề của hệ điều hành có màu riêng (trên Windows thường tối), không theo nền sáng/tối và 3 kiểu bề mặt của app. Slint không có API đổi màu thanh tiêu đề; gọi `DwmSetWindowAttribute` cần `unsafe` (workspace cấm) và chỉ chạy trên Windows.

## Quyết định

1. `MainWindow` đặt `no-frame: true`. Thanh trên của app làm thanh tiêu đề:
   - Kéo vùng trống để dời cửa sổ (`winit::Window::drag_window`), nhấn đúp để phóng to.
   - Nút thu nhỏ, phóng to / khôi phục, đóng (nút đóng đỏ khi rê chuột).
2. Viền 5 px quanh cửa sổ (ẩn khi phóng to) gọi `drag_resize_window` theo 8 hướng.
3. Bật feature `unstable-winit-030` của Slint để dùng các hàm winit trên (Slint ghi rõ module này có thể đổi ở bản minor sau; khi nâng Slint phải kiểm lại).
4. Vị trí, kích thước, phóng to đặt qua winit (`set_outer_position`, `request_inner_size`, `set_maximized`), không qua `slint::Window::set_size` vì hàm đó ghim kích thước và chặn phóng to. Trạng thái phóng to đọc từ thuộc tính `maximized` có sẵn của `Window` nên luôn khớp khi người dùng phóng to bằng phím tắt.
5. Trạng thái cửa sổ lưu trong bảng `settings` (khoá `window.main`) của `newsic.db` ở thư mục dữ liệu người dùng; khôi phục theo quy tắc ở `apps/app/src/window_state.rs` (lần đầu ở giữa màn hình chính, vị trí ngoài màn hình thì về giữa, kẹp kích thước theo màn hình, có kích thước tối thiểu).

## Đã thử (Windows 11, 2 màn hình)

- Kéo thanh trên: cửa sổ dời đúng (+100, +100 px).
- Kéo mép phải: rộng 1280 → 1202 px.
- Phóng to rồi đóng, mở lại: vẫn phóng to (1696×1066, có viền tràn 8 px như cửa sổ phóng to thường của Windows).
- Lần đầu: cửa sổ 1280×760 ở giữa màn hình chính 1680×1050.

## Hệ quả và rủi ro

- Mất bóng đổ và góc bo của Windows 11 quanh cửa sổ; mất menu chuột phải trên thanh tiêu đề và Snap Layouts khi rê nút phóng to.
- Phóng to cửa sổ không viền có thể che taskbar. Máy thử có taskbar tự ẩn nên chưa kiểm được (`PENDING_CONFIRMATION`).
- Linux X11/Wayland: `drag_window`, `drag_resize_window` có trong winit cho cả hai, nhưng chưa chạy thử (`PENDING_CONFIRMATION`). Nếu Wayland không hỗ trợ, quay lại viền của hệ điều hành trên Linux.
