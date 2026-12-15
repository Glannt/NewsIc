//! Tải và phân tích feed RSS 2.0 / Atom (T1).
//!
//! `parse` là hàm thuần (bytes vào, bài ra) để test bằng fixture; `Fetcher` lo phần mạng.

use std::fmt;
use std::io::Read;
use std::time::Duration;

use reqwest::StatusCode;
use reqwest::header::{CONTENT_TYPE, ETAG, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED};

/// User-Agent ghi rõ tên app (AGENTS.md §3).
pub const USER_AGENT: &str = concat!(
    "Newsic/",
    env!("CARGO_PKG_VERSION"),
    " (+https://github.com/Glannt/NewsIc)"
);

/// Feed lớn hơn mức này thì bỏ (feed báo thường dưới 200 KB).
pub const MAX_BYTES: u64 = 5 * 1024 * 1024;

const TIMEOUT: Duration = Duration::from_secs(20);

/// Một bài lấy từ feed; chữ đã lọc HTML, chỉ còn văn bản thuần.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedItem {
    pub title: String,
    pub summary: Option<String>,
    pub link: String,
    pub image: Option<String>,
    pub published_at: Option<i64>,
    pub categories: Vec<String>,
}

#[derive(Debug)]
pub enum FeedError {
    /// Không gửi được yêu cầu (sai địa chỉ, mất mạng, hết thời gian chờ).
    Network(reqwest::Error),
    Status(u16),
    TooLarge,
    Invalid(String),
    /// Link ảnh trả về thứ không phải ảnh.
    NotImage,
}

impl fmt::Display for FeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Network(e) if e.is_timeout() => f.write_str("Hết thời gian chờ máy chủ"),
            Self::Network(e) if e.is_connect() => f.write_str("Không kết nối được máy chủ"),
            Self::Network(e) if e.is_builder() => f.write_str("Địa chỉ không hợp lệ"),
            Self::Network(_) => f.write_str("Lỗi mạng khi tải feed"),
            Self::Status(code) => write!(f, "Máy chủ trả mã {code}"),
            Self::TooLarge => write!(f, "Feed quá lớn (trên {} MB)", MAX_BYTES / 1024 / 1024),
            Self::Invalid(_) => f.write_str("Không phải RSS hoặc Atom hợp lệ"),
            Self::NotImage => f.write_str("Không phải ảnh"),
        }
    }
}

impl std::error::Error for FeedError {}

/// Phân tích RSS 2.0, RSS 1, Atom hoặc JSON Feed. Bài không có tiêu đề hoặc link http(s) bị bỏ.
///
/// # Errors
/// `Invalid` nếu không phải feed.
pub fn parse(bytes: &[u8]) -> Result<Vec<FeedItem>, FeedError> {
    let feed = feed_rs::parser::parse(bytes).map_err(|e| FeedError::Invalid(e.to_string()))?;
    Ok(feed.entries.into_iter().filter_map(item).collect())
}

fn item(e: feed_rs::model::Entry) -> Option<FeedItem> {
    let title = plain_text(&e.title?.content);
    let link = e.links.into_iter().map(|l| l.href).find(|h| is_web(h))?;
    if title.is_empty() {
        return None;
    }
    let raw = e
        .summary
        .map(|t| t.content)
        .or_else(|| e.content.and_then(|c| c.body))
        .unwrap_or_default();
    let image = e
        .media
        .iter()
        .flat_map(|m| {
            let content = m
                .content
                .iter()
                .filter(|c| c.content_type.as_ref().is_none_or(|t| t.ty() == "image"))
                .filter_map(|c| c.url.as_ref().map(ToString::to_string));
            let thumbs = m.thumbnails.iter().map(|t| t.image.uri.clone());
            content.chain(thumbs).collect::<Vec<_>>()
        })
        .chain(first_img_src(&raw))
        .find(|u| is_web(u));
    let summary = Some(plain_text(&raw)).filter(|s| !s.is_empty());
    Some(FeedItem {
        title,
        summary,
        link,
        image,
        published_at: e.published.or(e.updated).map(|d| d.timestamp().as_second()),
        categories: e.categories.into_iter().map(|c| c.term).collect(),
    })
}

fn is_web(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

/// HTML → văn bản thuần: ammonia bỏ mọi thẻ (và nội dung script/style), rồi giải các thực thể
/// nó thêm vào. Kết quả chỉ hiện trong `Text` của Slint, không bao giờ được hiểu lại là HTML.
fn plain_text(html: &str) -> String {
    let cleaned = ammonia::Builder::empty()
        .clean_content_tags(["script", "style"].into())
        .clean(html)
        .to_string();
    cleaned
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// `src` của thẻ `<img>` đầu tiên (VnExpress để ảnh trong `description`).
///
/// shortcut: tìm chuỗi đơn giản, chỉ hiểu `src="..."`; đổi sang `scraper` khi làm P1-04 / T2.
fn first_img_src(html: &str) -> Option<String> {
    let at = html.find("<img")?;
    let rest = &html[at..];
    let start = rest.find("src=\"")? + 5;
    let end = rest[start..].find('"')?;
    Some(rest[start..start + end].replace("&amp;", "&"))
}

/// Dấu phiên bản máy chủ gửi kèm feed; gửi lại ở lần sau để khỏi tải lại khi feed chưa đổi (T5).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Validators {
    pub etag: Option<String>,
    pub last_modified: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Fetched {
    /// 304: feed chưa đổi từ lần trước.
    NotModified,
    Feed {
        items: Vec<FeedItem>,
        validators: Validators,
    },
}

/// Máy khách HTTP dùng lại cho nhiều feed: User-Agent của app, timeout, theo chuyển hướng.
pub struct Fetcher {
    client: reqwest::blocking::Client,
}

impl Fetcher {
    /// # Errors
    /// Không tạo được máy khách TLS.
    pub fn new() -> Result<Self, FeedError> {
        let client = reqwest::blocking::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(TIMEOUT)
            .build()
            .map_err(FeedError::Network)?;
        Ok(Self { client })
    }

    /// Tải và phân tích một feed, gửi `If-None-Match` / `If-Modified-Since` nếu có.
    /// Chạy trên luồng nền, không gọi từ luồng UI.
    ///
    /// # Errors
    /// Lỗi mạng, mã HTTP khác 2xx/304, quá `MAX_BYTES`, hoặc không phải feed.
    pub fn fetch(&self, url: &str, prev: &Validators) -> Result<Fetched, FeedError> {
        let mut req = self.client.get(url);
        if let Some(v) = &prev.etag {
            req = req.header(IF_NONE_MATCH, v);
        }
        if let Some(v) = &prev.last_modified {
            req = req.header(IF_MODIFIED_SINCE, v);
        }
        let resp = req.send().map_err(FeedError::Network)?;
        if resp.status() == StatusCode::NOT_MODIFIED {
            return Ok(Fetched::NotModified);
        }
        let header = |name| {
            resp.headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned)
        };
        let validators = Validators {
            etag: header(ETAG),
            last_modified: header(LAST_MODIFIED),
        };
        let items = parse(&body(resp)?)?;
        Ok(Fetched::Feed { items, validators })
    }

    /// Tải ảnh (để làm ảnh thu nhỏ). Chạy trên luồng nền.
    ///
    /// # Errors
    /// Lỗi mạng, mã HTTP khác 2xx, quá `MAX_BYTES`, hoặc máy chủ không trả `image/*`.
    pub fn image(&self, url: &str) -> Result<Vec<u8>, FeedError> {
        let resp = self.client.get(url).send().map_err(FeedError::Network)?;
        let is_image = resp
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|t| t.starts_with("image/"));
        let bytes = body(resp)?;
        if is_image {
            Ok(bytes)
        } else {
            Err(FeedError::NotImage)
        }
    }
}

/// Thân phản hồi 2xx, tối đa `MAX_BYTES`.
fn body(resp: reqwest::blocking::Response) -> Result<Vec<u8>, FeedError> {
    let status = resp.status();
    if !status.is_success() {
        return Err(FeedError::Status(status.as_u16()));
    }
    let mut body = Vec::new();
    resp.take(MAX_BYTES + 1)
        .read_to_end(&mut body)
        .map_err(|e| FeedError::Invalid(e.to_string()))?;
    if body.len() as u64 > MAX_BYTES {
        return Err(FeedError::TooLarge);
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RSS: &[u8] = include_bytes!("../tests/fixtures/rss_vnexpress.xml");
    const ATOM: &[u8] = include_bytes!("../tests/fixtures/atom.xml");

    #[test]
    fn rss_items_are_plain_text_with_image_and_date() {
        let items = parse(RSS).unwrap();
        // Bài thứ 3 có tiêu đề rỗng nên bị bỏ.
        assert_eq!(items.len(), 2);
        let a = &items[0];
        assert_eq!(a.title, "Phát hiện đoạn tường cổ mới ở Bắc Kinh");
        assert_eq!(
            a.summary.as_deref(),
            Some("Đoạn tường thời nhà Tùy & hệ thống phòng thủ phía bắc.")
        );
        assert_eq!(a.link, "https://vnexpress.net/bai-1-111.html");
        assert_eq!(
            a.image.as_deref(),
            Some("https://i1.vnecdn.net/a.jpg?w=1200&h=0")
        );
        // 17:00 +07:00 = 10:00 UTC.
        assert_eq!(a.published_at, Some(1_797_328_800));
        // Không có enclosure: ảnh lấy từ <img> trong mô tả.
        assert_eq!(
            items[1].image.as_deref(),
            Some("https://i1.vnecdn.net/b.jpg")
        );
        assert_eq!(items[1].categories, ["kinh-doanh"]);
    }

    #[test]
    fn atom_summary_html_is_stripped() {
        let items = parse(ATOM).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].link, "https://blog.example/robot");
        assert_eq!(items[0].summary.as_deref(), Some("Dây chuyền tự động."));
        assert_eq!(items[0].image, None);
        assert_eq!(items[0].categories, ["tu-dong-hoa"]);
    }

    /// Máy chủ HTTP một lần trên 127.0.0.1: trả 304 nếu nhận đúng `If-None-Match`, ngược lại trả feed.
    fn serve_once() -> String {
        use std::io::{BufRead, BufReader, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(2) {
                let mut stream = stream.unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut cached = false;
                let mut line = String::new();
                while reader.read_line(&mut line).unwrap() > 2 {
                    cached |= line
                        .to_ascii_lowercase()
                        .starts_with("if-none-match: \"v1\"");
                    line.clear();
                }
                let reply = if cached {
                    "HTTP/1.1 304 Not Modified\r\nContent-Length: 0\r\n\r\n".to_owned()
                } else {
                    format!(
                        "HTTP/1.1 200 OK\r\nETag: \"v1\"\r\nContent-Length: {}\r\n\r\n",
                        ATOM.len()
                    )
                };
                stream.write_all(reply.as_bytes()).unwrap();
                if !cached {
                    stream.write_all(ATOM).unwrap();
                }
            }
        });
        format!("http://{addr}/feed")
    }

    #[test]
    fn second_fetch_with_etag_is_not_modified() {
        let url = serve_once();
        let fetcher = Fetcher::new().unwrap();
        let Fetched::Feed { items, validators } =
            fetcher.fetch(&url, &Validators::default()).unwrap()
        else {
            panic!("lần đầu phải tải feed");
        };
        assert_eq!(items.len(), 1);
        assert_eq!(validators.etag.as_deref(), Some("\"v1\""));
        assert_eq!(
            fetcher.fetch(&url, &validators).unwrap(),
            Fetched::NotModified
        );
    }

    #[test]
    fn non_feed_is_invalid() {
        let err = parse(b"<html><body>Trang chu</body></html>").unwrap_err();
        assert_eq!(err.to_string(), "Không phải RSS hoặc Atom hợp lệ");
    }
}
