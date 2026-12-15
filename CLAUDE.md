# CLAUDE.md — Entry point for Claude Code

@AGENTS.md

## Bắt buộc đọc trước khi làm bất kỳ task nào

1. `AGENTS.md` — hợp đồng vận hành cho AI agent (quy tắc bắt buộc).
2. `spec.md` — phạm vi sản phẩm, chức năng (T*, N*), kiến trúc, dữ liệu, kế hoạch, rủi ro.
3. `tasks.md` — phân rã công việc theo giai đoạn, phụ thuộc và trạng thái.
4. `docs/adr/` — quyết định kiến trúc đã chốt (nếu có).

## Ghi chú

- Đây là dự án **Specification-Driven Development (SDD)**. Tài liệu là nguồn sự thật.
- Không tự ý sửa `spec.md` hoặc ADR để hợp với code; cần đổi thì đề xuất cho chủ dự án.
- Khi tài liệu xung đột hoặc thiếu dữ kiện: dừng lại, ghi điểm cần chốt, không tự suy diễn.
- Ngôn ngữ: tài liệu và chuỗi giao diện bằng tiếng Việt; identifier trong code bằng tiếng Anh.

## Mô hình làm việc (1 Team Lead + 2 subagent)

- **Main session = Team Lead + Developer:** điều phối, lập kế hoạch, code, tích hợp, sửa lỗi.
- **`ba-architect`** (subagent, read-only): gọi khi task chạm phạm vi spec, cần thiết kế mới, hoặc cần ADR trước khi code.
- **`qa-reviewer`** (subagent, review + chạy test, không sửa code): gọi sau khi implement xong task không tầm thường.
- Quy trình: Request → Lead phân tích → (ba-architect) → Lead lập kế hoạch & implement → (qa-reviewer) → Lead sửa & báo cáo.
- Gọi tuần tự, một specialist mỗi lúc; chỉ chạy song song khi hai việc độc lập thật sự. Task nhỏ thì không gọi subagent.
- Quy tắc code/kiến trúc tóm tắt ở `.claude/rules/` (tự nạp khi làm việc trong `crates/`, `apps/`).

> `AGENTS.md` được import ở trên và là nguồn quy tắc chính. Nếu có mâu thuẫn giữa file này và `AGENTS.md`, `AGENTS.md` thắng.
