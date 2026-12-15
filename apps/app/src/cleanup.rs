//! Lịch dọn tin cũ: xoá bài tải về quá N ngày (trừ bài đã lưu) để CSDL không phình mãi.
//! Chạy trong app: kiểm mỗi 10 phút, đến hạn thì dọn trên luồng nền (không dùng cron của HĐH).

pub const DAY: i64 = 24 * 3600;

/// Lựa chọn số ngày giữ bài và chu kỳ dọn hiện trong Cài đặt.
pub const RETENTION_DAYS: [i32; 3] = [7, 30, 90];
pub const INTERVAL_HOURS: [i32; 3] = [6, 12, 24];
/// Mặc định theo spec: giữ tin 30 ngày, dọn mỗi ngày.
pub const DEFAULT_RETENTION_DAYS: i32 = 30;
pub const DEFAULT_INTERVAL_HOURS: i32 = 24;

/// Đến hạn chạy chưa (dọn tin, làm mới tin): chưa chạy lần nào, đã qua `interval_secs` từ lần trước,
/// hoặc đồng hồ máy bị lùi.
#[must_use]
pub fn due(last_run: Option<i64>, interval_secs: i64, now: i64) -> bool {
    last_run.is_none_or(|t| now - t >= interval_secs || now < t)
}

/// Mốc thời gian: bài tải trước mốc này bị xoá.
#[must_use]
pub fn cutoff(retention_days: i32, now: i64) -> i64 {
    now - i64::from(retention_days) * DAY
}

/// "vừa xong", "5 phút trước", "3 giờ trước", "2 ngày trước".
#[must_use]
pub fn ago(then: i64, now: i64) -> String {
    let s = (now - then).max(0);
    match s {
        0..60 => "vừa xong".into(),
        60..3600 => format!("{} phút trước", s / 60),
        3600..DAY => format!("{} giờ trước", s / 3600),
        _ => format!("{} ngày trước", s / DAY),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn due_after_interval_or_first_run() {
        assert!(due(None, 24 * 3600, 1000));
        assert!(!due(Some(1000), 6 * 3600, 1000 + 6 * 3600 - 1));
        assert!(due(Some(1000), 6 * 3600, 1000 + 6 * 3600));
        // Đồng hồ máy bị lùi: dọn lại cho chắc.
        assert!(due(Some(5000), 24 * 3600, 1000));
    }

    #[test]
    fn cutoff_and_ago() {
        assert_eq!(cutoff(30, 100 * DAY), 70 * DAY);
        assert_eq!(ago(100, 130), "vừa xong");
        assert_eq!(ago(0, 125), "2 phút trước");
        assert_eq!(ago(0, 3 * 3600), "3 giờ trước");
        assert_eq!(ago(0, 2 * DAY + 5), "2 ngày trước");
        assert_eq!(ago(10, 0), "vừa xong");
    }
}
