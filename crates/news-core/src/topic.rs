//! Phân loại chủ đề bài báo (T11): chọn khu tin cho bài lấy từ RSS.
//!
//! Hai bước, đều là hàm thuần, không gọi mạng:
//! 1. Gợi ý từ nguồn: thẻ `<category>` của bài, hoặc đoạn đường dẫn trong link
//!    (ví dụ `vnexpress.net/kinh-doanh/...`). Nguồn tự ghi chuyên mục nên tin cậy hơn.
//!    Link bài VnExpress không có chuyên mục, nên bước 2 vẫn cần.
//! 2. Chấm điểm từ khoá trên tiêu đề (nhân 2) và tóm tắt.
//!
//! shortcut: từ khoá viết tay, chỉ khớp chữ thường có dấu (NFC); nâng lên mô hình nhỏ
//! (TinyML / phân loại văn bản) khi có dữ liệu bài đã gắn nhãn từ thư viện của người dùng.

/// Chủ đề của một bài. `Other` khi không đoán được.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Topic {
    Technology,
    Automation,
    Economy,
    Politics,
    World,
    Sports,
    Culture,
    Health,
    Education,
    Other,
}

impl Topic {
    /// Mọi chủ đề, theo thứ tự hiển thị.
    pub const ALL: [Self; 10] = [
        Self::Technology,
        Self::Automation,
        Self::Economy,
        Self::Politics,
        Self::World,
        Self::Sports,
        Self::Culture,
        Self::Health,
        Self::Education,
        Self::Other,
    ];

    /// Tên hiển thị tiếng Việt.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Technology => "Công nghệ",
            Self::Automation => "Tự động hoá",
            Self::Economy => "Kinh tế",
            Self::Politics => "Chính trị",
            Self::World => "Thế giới",
            Self::Sports => "Thể thao",
            Self::Culture => "Văn hoá",
            Self::Health => "Sức khoẻ",
            Self::Education => "Giáo dục",
            Self::Other => "Khác",
        }
    }

    /// Khoá ổn định để lưu vào CSDL (không đổi khi đổi tên hiển thị).
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Technology => "technology",
            Self::Automation => "automation",
            Self::Economy => "economy",
            Self::Politics => "politics",
            Self::World => "world",
            Self::Sports => "sports",
            Self::Culture => "culture",
            Self::Health => "health",
            Self::Education => "education",
            Self::Other => "other",
        }
    }

    /// Ngược của [`Topic::key`]; khoá lạ thì `None`.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.key() == key)
    }

    /// Đoạn đường dẫn / tên chuyên mục mà các báo hay dùng (không dấu, gạch nối).
    const fn slugs(self) -> &'static [&'static str] {
        match self {
            Self::Technology => &[
                "so-hoa",
                "cong-nghe",
                "khoa-hoc-cong-nghe",
                "tech",
                "technology",
            ],
            Self::Automation => &["tu-dong-hoa", "robot", "automation"],
            Self::Economy => &[
                "kinh-doanh",
                "kinh-te",
                "tai-chinh",
                "bat-dong-san",
                "business",
            ],
            Self::Politics => &["chinh-tri", "thoi-su", "politics"],
            Self::World => &["the-gioi", "quoc-te", "world"],
            Self::Sports => &["the-thao", "bong-da", "sports"],
            Self::Culture => &["van-hoa", "giai-tri", "du-lich", "entertainment"],
            Self::Health => &["suc-khoe", "y-te", "health"],
            Self::Education => &["giao-duc", "education"],
            Self::Other => &[],
        }
    }

    /// Từ khoá chữ thường có dấu.
    #[allow(clippy::too_many_lines, reason = "bảng dữ liệu, không phải logic")]
    const fn keywords(self) -> &'static [&'static str] {
        match self {
            Self::Technology => &[
                "công nghệ",
                "trí tuệ nhân tạo",
                " ai ",
                "chip",
                "điện thoại",
                "smartphone",
                "phần mềm",
                "ứng dụng",
                "internet",
                "máy tính",
                "laptop",
                "iphone",
                "android",
                "bảo mật",
                "dữ liệu",
                "điện toán đám mây",
                "chuyển đổi số",
                "startup",
            ],
            Self::Automation => &[
                "tự động hoá",
                "tự động hóa",
                "robot",
                "rô bốt",
                "dây chuyền",
                "nhà máy thông minh",
                "xe tự lái",
                "plc",
                "cánh tay máy",
            ],
            Self::Economy => &[
                "kinh tế",
                "gdp",
                "lạm phát",
                "lãi suất",
                "ngân hàng",
                "chứng khoán",
                "cổ phiếu",
                "doanh nghiệp",
                "xuất khẩu",
                "thị trường",
                "tăng trưởng",
                "giá vàng",
                "bất động sản",
            ],
            Self::Politics => &[
                "quốc hội",
                "chính phủ",
                "thủ tướng",
                "bộ trưởng",
                "đại biểu",
                "nghị quyết",
                "luật",
                "bầu cử",
                "chủ tịch nước",
                "đảng",
            ],
            Self::World => &[
                "mỹ",
                "trung quốc",
                "nga",
                "ukraine",
                "liên hợp quốc",
                "nato",
                "châu âu",
                "tổng thống",
                "quốc tế",
            ],
            Self::Sports => &[
                "bóng đá",
                "đội tuyển",
                "world cup",
                "v-league",
                "huấn luyện viên",
                "cầu thủ",
                "trận",
                "giải đấu",
                "sea games",
                "olympic",
            ],
            Self::Culture => &[
                "văn hoá",
                "văn hóa",
                "lễ hội",
                "nghệ thuật",
                "triển lãm",
                "phim",
                "ca sĩ",
                "âm nhạc",
                "du lịch",
                "khảo cổ",
                "di sản",
            ],
            Self::Health => &[
                "sức khoẻ",
                "sức khỏe",
                "bệnh",
                "bác sĩ",
                "bệnh viện",
                "vaccine",
                "dinh dưỡng",
                "y tế",
            ],
            Self::Education => &[
                "giáo dục",
                "học sinh",
                "sinh viên",
                "đại học",
                "tuyển sinh",
                "kỳ thi",
                "giáo viên",
            ],
            Self::Other => &[],
        }
    }
}

/// Đoán chủ đề của một bài.
///
/// `categories`: các thẻ `<category>` của bài (có thể rỗng). `link`: link bài.
#[must_use]
pub fn classify(title: &str, summary: &str, categories: &[&str], link: &str) -> Topic {
    if let Some(t) = from_source(categories, link) {
        return t;
    }
    // Khoảng trắng hai đầu để khớp từ ngắn như " ai " ở đầu/cuối câu.
    let title = format!(" {} ", title.to_lowercase());
    let summary = format!(" {} ", summary.to_lowercase());
    let mut best = (Topic::Other, 0);
    for topic in Topic::ALL {
        let score: usize = topic
            .keywords()
            .iter()
            .map(|k| title.matches(k).count() * 2 + summary.matches(k).count())
            .sum();
        if score > best.1 {
            best = (topic, score);
        }
    }
    best.0
}

fn from_source(categories: &[&str], link: &str) -> Option<Topic> {
    let mut parts: Vec<String> = categories.iter().map(|c| slugify(c)).collect();
    // Bỏ phần giao thức và tên miền, lấy các đoạn đường dẫn.
    let path = link.split("://").nth(1).unwrap_or(link);
    parts.extend(path.split('/').skip(1).map(str::to_ascii_lowercase));
    Topic::ALL
        .into_iter()
        .find(|t| parts.iter().any(|p| t.slugs().contains(&p.as_str())))
}

/// "Kinh doanh" -> "kinh-doanh"; giữ nguyên chữ có dấu (khi đó sẽ không khớp slug nào).
fn slugify(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_section_wins_over_keywords() {
        let t = classify(
            "Đội tuyển thắng trận",
            "",
            &[],
            "https://vnexpress.net/kinh-doanh/abc-123.html",
        );
        assert_eq!(t, Topic::Economy);
        assert_eq!(
            classify("x", "", &["Thể thao", "Bong da"], ""),
            Topic::Sports
        );
    }

    #[test]
    fn keywords_pick_highest_score() {
        // Bài thật trong feed "số hoá" của VnExpress (2026-12-15) nhưng nói về khảo cổ.
        let t = classify(
            "Phát hiện đoạn tường Vạn lý Trường thành mới ở Bắc Kinh",
            "Đoạn tường thời nhà Tùy được đội khảo cổ khai quật.",
            &[],
            "https://vnexpress.net/phat-hien-doan-tuong-5156328.html",
        );
        assert_eq!(t, Topic::Culture);
        assert_eq!(
            classify(
                "Trí tuệ nhân tạo thế hệ mới",
                "Chip AI cho điện thoại",
                &[],
                ""
            ),
            Topic::Technology
        );
        assert_eq!(
            classify("Robot thay người trong dây chuyền", "", &[], ""),
            Topic::Automation
        );
        assert_eq!(
            classify("Quốc hội thông qua luật mới", "", &[], ""),
            Topic::Politics
        );
    }

    #[test]
    fn keys_round_trip() {
        for t in Topic::ALL {
            assert_eq!(Topic::from_key(t.key()), Some(t));
        }
        assert_eq!(Topic::from_key("nope"), None);
    }

    #[test]
    fn unknown_text_is_other() {
        assert_eq!(classify("Một ngày bình thường", "", &[], ""), Topic::Other);
        assert_eq!(classify("", "", &[], "not a url"), Topic::Other);
    }
}
