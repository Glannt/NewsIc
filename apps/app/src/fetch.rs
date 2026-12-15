//! Tải feed của các nguồn rồi lưu bài vào SQLite (T1, T5), làm ảnh thu nhỏ. Chạy trên luồng nền.

use std::path::Path;
use std::time::{Duration, Instant};

use news_core::feed::{FeedItem, Fetched, Fetcher, Validators};
use news_core::topic::classify;
use storage::{Db, Source};

/// Giãn cách hai yêu cầu liên tiếp tới cùng máy chủ (spec: tối đa 1 yêu cầu mỗi 2–3 giây).
const SAME_HOST_GAP: Duration = Duration::from_secs(2);

/// Chu kỳ làm mới chọn được trong Cài đặt (phút); spec T5: mặc định 15 phút với RSS.
pub const MINUTES: [i32; 3] = [15, 30, 60];
pub const DEFAULT_MINUTES: i32 = 15;

/// Chỉ làm ảnh thu nhỏ cho chừng này bài mới nhất mỗi lần.
const THUMB_LIMIT: u32 = 200;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub added: usize,
    pub failed: usize,
}

impl Outcome {
    /// Dòng trạng thái cho trang "Tin mới".
    pub fn message(&self) -> String {
        let added = if self.added == 0 {
            "Không có bài mới".to_owned()
        } else {
            format!("Đã tải {} bài mới", self.added)
        };
        match self.failed {
            0 => added,
            n => format!("{added} · {n} nguồn lỗi (xem Cài đặt)"),
        }
    }
}

fn host(url: &str) -> &str {
    url.split("://")
        .nth(1)
        .and_then(|r| r.split(['/', '?', '#']).next())
        .unwrap_or(url)
}

/// Bài từ feed → bản ghi lưu, kèm chủ đề phân loại sẵn.
pub fn to_articles(source_id: i64, items: Vec<FeedItem>, now: i64) -> Vec<storage::Article> {
    items
        .into_iter()
        .map(|i| {
            let categories: Vec<&str> = i.categories.iter().map(String::as_str).collect();
            let topic = classify(
                &i.title,
                i.summary.as_deref().unwrap_or(""),
                &categories,
                &i.link,
            );
            storage::Article {
                source_id: Some(source_id),
                topic: Some(topic.key().into()),
                title: i.title,
                summary: i.summary,
                link: i.link,
                image: i.image,
                published_at: i.published_at,
                fetched_at: now,
            }
        })
        .collect()
}

/// Tải lần lượt từng nguồn (có điều kiện theo `ETag` / `Last-Modified`); ghi lỗi của nguồn hỏng, xoá lỗi cũ
/// của nguồn tải được.
///
/// # Errors
/// Lỗi SQLite (lỗi mạng của một nguồn không làm dừng các nguồn khác).
pub fn fetch_all(db: &mut Db, sources: &[Source], now: i64) -> storage::Result<Outcome> {
    let mut out = Outcome::default();
    let fetcher = match Fetcher::new() {
        Ok(f) => f,
        Err(e) => {
            for s in sources {
                db.set_source_error(s.id, Some(&e.to_string()))?;
            }
            out.failed = sources.len();
            return Ok(out);
        }
    };
    let mut last: Option<(&str, Instant)> = None;
    for s in sources {
        let h = host(&s.url);
        if let Some((prev, at)) = last
            && prev == h
        {
            std::thread::sleep(SAME_HOST_GAP.saturating_sub(at.elapsed()));
        }
        let prev = Validators {
            etag: s.etag.clone(),
            last_modified: s.last_modified.clone(),
        };
        let result = fetcher.fetch(&s.url, &prev);
        last = Some((h, Instant::now()));
        match result {
            Ok(Fetched::NotModified) => db.set_source_error(s.id, None)?,
            Ok(Fetched::Feed { items, validators }) => {
                out.added += db.insert_articles(&to_articles(s.id, items, now))?;
                db.set_source_error(s.id, None)?;
                db.set_source_validators(
                    s.id,
                    validators.etag.as_deref(),
                    validators.last_modified.as_deref(),
                )?;
            }
            Err(e) => {
                out.failed += 1;
                db.set_source_error(s.id, Some(&e.to_string()))?;
            }
        }
    }
    Ok(out)
}

/// Làm ảnh thu nhỏ còn thiếu cho các bài mới nhất; trả số ảnh làm được.
///
/// # Errors
/// Lỗi SQLite khi đọc danh sách bài.
pub fn fill_thumbs(db: &Db, dir: &Path) -> storage::Result<usize> {
    let Ok(fetcher) = Fetcher::new() else {
        return Ok(0);
    };
    let urls: Vec<String> = db
        .articles(THUMB_LIMIT)?
        .into_iter()
        .filter_map(|a| a.image)
        .collect();
    Ok(crate::thumbs::fill(&fetcher, dir, &urls))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_and_message() {
        assert_eq!(host("https://vnexpress.net/rss/a.rss"), "vnexpress.net");
        assert_eq!(host("http://a.vn?x=1"), "a.vn");
        assert_eq!(
            Outcome {
                added: 0,
                failed: 0
            }
            .message(),
            "Không có bài mới"
        );
        assert_eq!(
            Outcome {
                added: 5,
                failed: 1
            }
            .message(),
            "Đã tải 5 bài mới · 1 nguồn lỗi (xem Cài đặt)"
        );
    }

    #[test]
    fn items_get_topic_and_source() {
        let items = vec![FeedItem {
            title: "Lãi suất tiết kiệm giảm".into(),
            summary: None,
            link: "https://a.vn/kinh-doanh/x.html".into(),
            image: Some("https://a.vn/x.jpg".into()),
            published_at: Some(10),
            categories: Vec::new(),
        }];
        let a = &to_articles(7, items, 99)[0];
        assert_eq!(a.source_id, Some(7));
        assert_eq!(a.topic.as_deref(), Some("economy"));
        assert_eq!(a.fetched_at, 99);
        assert_eq!(a.image.as_deref(), Some("https://a.vn/x.jpg"));
    }
}
