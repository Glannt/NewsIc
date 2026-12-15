//! Mở link bài gốc bằng trình duyệt mặc định (T6).
//!
//! Link lấy từ feed (dữ liệu ngoài): chỉ nhận `http`/`https`, không ký tự điều khiển hay khoảng trắng,
//! và gọi thẳng chương trình mở link (không qua shell) để link không thể chèn lệnh.

use std::fmt;
use std::process::Command;

#[derive(Debug, PartialEq, Eq)]
pub enum OpenError {
    NotWebLink,
    Launch(String),
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotWebLink => f.write_str("Link bài không phải http/https, không mở"),
            Self::Launch(e) => write!(f, "Không mở được trình duyệt ({e})"),
        }
    }
}

/// Link `http`/`https` có tên máy, không có khoảng trắng hay ký tự điều khiển.
pub fn is_web_link(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"));
    rest.is_some_and(|r| !r.is_empty() && !r.starts_with('/'))
        && !url.chars().any(|c| c.is_control() || c.is_whitespace())
}

/// # Errors
/// Link không hợp lệ hoặc không chạy được chương trình mở link.
pub fn open(url: &str) -> Result<(), OpenError> {
    if !is_web_link(url) {
        return Err(OpenError::NotWebLink);
    }
    // `FileProtocolHandler` mở link bằng trình duyệt mặc định; `cmd /c start` thì sẽ hiểu `&` là lệnh.
    #[cfg(windows)]
    let mut cmd = {
        let mut c = Command::new("rundll32");
        c.args(["url.dll,FileProtocolHandler", url]);
        c
    };
    #[cfg(not(windows))]
    let mut cmd = {
        let mut c = Command::new("xdg-open");
        c.arg(url);
        c
    };
    cmd.spawn()
        .map(drop)
        .map_err(|e| OpenError::Launch(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_web_links_open() {
        assert!(is_web_link("https://vnexpress.net/bai-viet-123.html"));
        assert!(is_web_link("HTTP://example.com/a?b=1&c=2"));
        assert!(!is_web_link("javascript:alert(1)"));
        assert!(!is_web_link("file:///C:/Windows/system32/calc.exe"));
        assert!(!is_web_link("https://"));
        assert!(!is_web_link("https:///path"));
        assert!(!is_web_link("https://a.com/x y"));
        assert!(!is_web_link("https://a.com/\n--flag"));
        assert_eq!(open("ftp://a.com"), Err(OpenError::NotWebLink));
    }
}
