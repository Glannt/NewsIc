//! Dữ liệu của cửa sổ chính: bố cục, nguồn, bài; đọc/ghi qua `storage` (P1-01).

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;

use news_core::topic::{Topic, classify};
use slint::{ModelRc, SharedString, VecModel};
use storage::{Db, Source, StoredPage, StoredPanel};

use crate::board::{self, Page, Panel, Rect};
use crate::{Article, PageData, PanelData, SourceData, cleanup};

/// Số bài nạp lên giao diện.
const ARTICLE_LIMIT: u32 = 500;
/// Số bài đầu danh sách có ảnh thu nhỏ (mỗi ảnh ~240 KB RAM sau khi giải mã).
const THUMB_SHOWN: usize = 60;

pub struct State {
    pub db: Db,
    pub pages: Vec<Page>,
    pub sources: Vec<Source>,
    pub articles: Vec<storage::Article>,
    /// Thư mục ảnh thu nhỏ (`None`: không có thư mục cache, bài hiện không ảnh).
    pub thumb_dir: Option<PathBuf>,
    /// Ảnh thu nhỏ đã đọc, theo link ảnh gốc; chỉ giữ ảnh đọc được để ảnh tải sau vẫn hiện.
    thumb_cache: RefCell<HashMap<String, slint::Image>>,
    /// Số lượt tải feed đang chạy; lượt theo chu kỳ bỏ qua nếu còn lượt khác.
    pub fetching: u32,
}

fn panel(topic: Topic, x: i32, y: i32, w: i32, h: i32) -> Panel {
    Panel {
        title: topic.label().into(),
        topic,
        rect: Rect::new(x, y, w, h),
    }
}

/// Bố cục mặc định lần đầu mở app.
fn default_pages() -> Vec<Page> {
    vec![
        Page {
            title: "Tin chính".into(),
            panels: vec![
                panel(Topic::Technology, 0, 0, 6, 2),
                panel(Topic::Economy, 6, 0, 6, 2),
                panel(Topic::Politics, 0, 2, 4, 2),
                panel(Topic::World, 4, 2, 4, 2),
                panel(Topic::Other, 8, 2, 4, 2),
            ],
        },
        Page {
            title: "Đời sống".into(),
            panels: vec![
                panel(Topic::Sports, 0, 0, 4, 2),
                panel(Topic::Culture, 4, 0, 4, 2),
                panel(Topic::Health, 8, 0, 4, 2),
                panel(Topic::Education, 0, 2, 6, 2),
                panel(Topic::Automation, 6, 2, 6, 2),
            ],
        },
    ]
}

/// Lần đầu: bố cục mặc định và 2 nguồn gợi ý (bài thật tải ở lần làm mới đầu tiên).
fn seed(db: &mut Db, now: i64) -> storage::Result<()> {
    if db.layout()?.is_empty() {
        db.save_layout(&to_stored(&default_pages()))?;
    }
    if db.setting("seeded")?.is_some() {
        return Ok(());
    }
    db.add_source(
        "VnExpress Khoa học công nghệ",
        "https://vnexpress.net/rss/khoa-hoc-cong-nghe.rss",
        now,
    )?;
    db.add_source(
        "VnExpress Kinh doanh",
        "https://vnexpress.net/rss/kinh-doanh.rss",
        now,
    )?;
    db.set_setting("seeded", "1")
}

fn to_stored(pages: &[Page]) -> Vec<StoredPage> {
    pages
        .iter()
        .map(|p| StoredPage {
            title: p.title.clone(),
            panels: p
                .panels
                .iter()
                .map(|q| StoredPanel {
                    title: q.title.clone(),
                    topic: q.topic.key().into(),
                    x: q.rect.x,
                    y: q.rect.y,
                    w: q.rect.w,
                    h: q.rect.h,
                })
                .collect(),
        })
        .collect()
}

fn from_stored(pages: Vec<StoredPage>) -> Vec<Page> {
    pages
        .into_iter()
        .map(|p| Page {
            title: p.title,
            panels: p
                .panels
                .into_iter()
                .map(|q| Panel {
                    title: q.title,
                    topic: Topic::from_key(&q.topic).unwrap_or(Topic::Other),
                    rect: Rect::new(q.x, q.y, q.w, q.h),
                })
                .collect(),
        })
        .collect()
}

/// Chủ đề đã lưu cùng bài; bài cũ chưa có thì phân loại lại.
fn topic_of(a: &storage::Article) -> Topic {
    a.topic
        .as_deref()
        .and_then(Topic::from_key)
        .unwrap_or_else(|| classify(&a.title, a.summary.as_deref().unwrap_or(""), &[], &a.link))
}

impl State {
    /// # Errors
    /// Lỗi SQLite khi tạo dữ liệu đầu hoặc đọc.
    pub fn load(mut db: Db, now: i64) -> storage::Result<Self> {
        seed(&mut db, now)?;
        let mut s = Self {
            pages: from_stored(db.layout()?),
            sources: db.sources()?,
            articles: Vec::new(),
            thumb_dir: None,
            thumb_cache: RefCell::default(),
            fetching: 0,
            db,
        };
        s.reload_articles()?;
        Ok(s)
    }

    /// # Errors
    /// Lỗi SQLite.
    pub fn reload_articles(&mut self) -> storage::Result<()> {
        self.articles = self.db.articles(ARTICLE_LIMIT)?;
        Ok(())
    }

    /// # Errors
    /// Lỗi SQLite.
    pub fn reload_sources(&mut self) -> storage::Result<()> {
        self.sources = self.db.sources()?;
        Ok(())
    }

    /// # Errors
    /// Lỗi SQLite; bố cục trong CSDL giữ nguyên.
    pub fn save_layout(&mut self) -> storage::Result<()> {
        self.db.save_layout(&to_stored(&self.pages))
    }

    pub fn panel_mut(&mut self, page: i32, index: i32) -> Option<&mut Panel> {
        let page = self.pages.get_mut(usize::try_from(page).ok()?)?;
        page.panels.get_mut(usize::try_from(index).ok()?)
    }

    pub fn source_data(&self) -> Vec<SourceData> {
        self.sources
            .iter()
            .map(|s| SourceData {
                name: s.name.as_str().into(),
                url: s.url.as_str().into(),
                error: s.last_error.as_deref().unwrap_or_default().into(),
            })
            .collect()
    }

    fn thumb(&self, image_url: Option<&str>) -> slint::Image {
        let (Some(url), Some(dir)) = (image_url, &self.thumb_dir) else {
            return slint::Image::default();
        };
        let mut cache = self.thumb_cache.borrow_mut();
        if let Some(img) = cache.get(url) {
            return img.clone();
        }
        let Some(img) = crate::thumbs::load(&crate::thumbs::path_for(dir, url)) else {
            return slint::Image::default();
        };
        cache.insert(url.to_owned(), img.clone());
        img
    }

    /// Bài cho trang chủ và "Tin mới", mới nhất trước. Chỉ `THUMB_SHOWN` bài đầu có ảnh.
    pub fn article_data(&self, now: i64) -> Vec<Article> {
        // Bỏ ảnh của bài đã trôi khỏi đầu danh sách để RAM không tăng theo thời gian.
        let shown: std::collections::HashSet<&str> = self
            .articles
            .iter()
            .take(THUMB_SHOWN)
            .filter_map(|a| a.image.as_deref())
            .collect();
        self.thumb_cache
            .borrow_mut()
            .retain(|url, _| shown.contains(url.as_str()));
        let source_name = |id: Option<i64>| {
            self.sources
                .iter()
                .find(|s| Some(s.id) == id)
                .map_or_else(SharedString::default, |s| s.name.as_str().into())
        };
        self.articles
            .iter()
            .zip((1..=3).cycle())
            .enumerate()
            .map(|(i, (a, tone))| Article {
                title: a.title.as_str().into(),
                category: topic_of(a).label().into(),
                meta: cleanup::ago(a.published_at.unwrap_or(a.fetched_at), now).into(),
                tone,
                thumb: if i < THUMB_SHOWN {
                    self.thumb(a.image.as_deref())
                } else {
                    slint::Image::default()
                },
                summary: a.summary.as_deref().unwrap_or_default().into(),
                link: a.link.as_str().into(),
                source: source_name(a.source_id),
            })
            .collect()
    }

    /// Xếp bài vào khu theo chủ đề rồi đổi sang dữ liệu cho giao diện.
    pub fn page_data(&self) -> Vec<PageData> {
        let mut items: Vec<Vec<Vec<SharedString>>> = self
            .pages
            .iter()
            .map(|p| vec![Vec::new(); p.panels.len()])
            .collect();
        for a in &self.articles {
            if let Some((pi, i)) = board::route(&self.pages, topic_of(a)) {
                items[pi][i].push(a.title.as_str().into());
            }
        }
        self.pages
            .iter()
            .zip(items)
            .map(|(page, items)| PageData {
                title: page.title.as_str().into(),
                rows: page.rows(),
                panels: ModelRc::new(VecModel::from(
                    page.panels
                        .iter()
                        .zip(items)
                        .map(|(p, items)| PanelData {
                            title: p.title.as_str().into(),
                            topic: p.topic.label().into(),
                            x: p.rect.x,
                            y: p.rect.y,
                            w: p.rect.w,
                            h: p.rect.h,
                            items: ModelRc::new(VecModel::from(items)),
                        })
                        .collect::<Vec<_>>(),
                )),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slint::Model;

    #[test]
    fn first_load_seeds_once_and_routes_by_topic() {
        let mut s = State::load(Db::open_in_memory().unwrap(), 1_000_000).unwrap();
        assert_eq!(s.sources.len(), 2);
        assert_eq!(s.articles.len(), 0, "không còn bài mẫu");
        let item = |title: &str, link: &str| news_core::feed::FeedItem {
            title: title.into(),
            summary: None,
            link: link.into(),
            image: None,
            published_at: None,
            categories: Vec::new(),
        };
        let items = vec![
            item("Chip AI mới cho điện thoại", "https://a.vn/1"),
            item("Lãi suất tiết kiệm giảm", "https://a.vn/2"),
            item("Kinh tế số tăng trưởng", "https://a.vn/3"),
            item("Một ngày ở phố cổ", "https://a.vn/4"),
            item(
                "Robot thay người trong dây chuyền lắp ráp",
                "https://a.vn/5",
            ),
        ];
        let id = s.sources[0].id;
        let n =
            s.db.insert_articles(&crate::fetch::to_articles(id, items, 1_000_000))
                .unwrap();
        assert_eq!(n, 5);
        s.reload_articles().unwrap();
        let counts = |p: usize| -> Vec<(String, usize)> {
            s.page_data()[p]
                .panels
                .iter()
                .map(|panel| (panel.topic.to_string(), panel.items.row_count()))
                .collect()
        };
        let main = counts(0);
        assert!(main.contains(&("Công nghệ".into(), 1)));
        assert!(main.contains(&("Kinh tế".into(), 2)));
        assert!(main.contains(&("Khác".into(), 1)));
        assert!(counts(1).contains(&("Tự động hoá".into(), 1)));
        // Mở lại: không gieo thêm nguồn.
        let s = State::load(s.db, 2_000_000).unwrap();
        assert_eq!((s.sources.len(), s.articles.len()), (2, 5));
    }

    #[test]
    fn layout_survives_save_and_reload() {
        let mut s = State::load(Db::open_in_memory().unwrap(), 0).unwrap();
        s.pages[0].drag(0, board::Mode::Move, 6, 0);
        s.pages[0].panels[0].title = "AI".into();
        s.save_layout().unwrap();
        let s = State::load(s.db, 0).unwrap();
        assert_eq!(s.pages[0].panels[0].title, "AI");
        assert_eq!(s.pages[0].panels[0].rect, Rect::new(6, 0, 6, 2));
    }
}
