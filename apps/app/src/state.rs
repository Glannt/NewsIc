//! Dữ liệu của cửa sổ chính: bố cục, nguồn, bài; đọc/ghi qua `storage` (P1-01).

use news_core::topic::{Topic, classify};
use slint::{ModelRc, SharedString, VecModel};
use storage::{Db, Source, StoredPage, StoredPanel};

use crate::board::{self, Page, Panel, Rect};
use crate::{Article, PageData, PanelData, SourceData, cleanup};

/// Số bài nạp lên giao diện.
const ARTICLE_LIMIT: u32 = 500;

pub struct State {
    pub db: Db,
    pub pages: Vec<Page>,
    pub sources: Vec<Source>,
    pub articles: Vec<storage::Article>,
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

/// Lần đầu: bố cục mặc định, 2 nguồn gợi ý và vài bài mẫu.
///
/// shortcut: bài mẫu có link `newsic:mau/N`; bỏ khi P1-02 tải được RSS thật.
fn seed(db: &mut Db, now: i64) -> storage::Result<()> {
    if db.layout()?.is_empty() {
        db.save_layout(&to_stored(&default_pages()))?;
    }
    if db.setting("seeded")?.is_some() {
        return Ok(());
    }
    db.add_source(
        "VnExpress Số hoá",
        "https://vnexpress.net/rss/so-hoa.rss",
        now,
    )?;
    db.add_source(
        "VnExpress Kinh doanh",
        "https://vnexpress.net/rss/kinh-doanh.rss",
        now,
    )?;
    let samples = [
        (
            "Trí tuệ nhân tạo thế hệ mới định hình tương lai công nghệ",
            "Chip AI mới cho điện thoại",
        ),
        (
            "Phát hiện đoạn tường Vạn lý Trường thành mới ở Bắc Kinh",
            "Đội khảo cổ khai quật tiền đồn",
        ),
        (
            "Lãi suất tiết kiệm tiếp tục giảm",
            "Nhiều ngân hàng điều chỉnh biểu lãi suất",
        ),
        ("Kinh tế số Việt Nam tăng trưởng ấn tượng trong năm", ""),
        (
            "Quốc hội thông qua luật dữ liệu",
            "Đại biểu biểu quyết tán thành",
        ),
        ("Tổng thống Mỹ thăm châu Âu", ""),
        (
            "Đội tuyển giành chiến thắng ở trận mở màn",
            "Huấn luyện viên hài lòng",
        ),
        (
            "Robot thay người trong dây chuyền lắp ráp",
            "Nhà máy thông minh ở Bắc Ninh",
        ),
        ("Bệnh viện mở khoa dinh dưỡng mới", ""),
        ("Tuyển sinh đại học năm 2027 có gì mới", ""),
        ("Một ngày ở phố cổ", ""),
    ];
    for ((title, summary), n) in samples.into_iter().zip(0i64..) {
        db.insert_article(&storage::Article {
            title: title.into(),
            summary: (!summary.is_empty()).then(|| summary.into()),
            link: format!("newsic:mau/{n}"),
            topic: Some(classify(title, summary, &[], "").key().into()),
            published_at: None,
            // Cách nhau 40 phút để danh sách "Tin mới" có thứ tự.
            fetched_at: now - n * 2400,
        })?;
    }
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
            })
            .collect()
    }

    /// Bài cho trang chủ và "Tin mới", mới nhất trước.
    pub fn article_data(&self, now: i64) -> Vec<Article> {
        self.articles
            .iter()
            .zip((1..=3).cycle())
            .map(|(a, tone)| Article {
                title: a.title.as_str().into(),
                category: topic_of(a).label().into(),
                meta: cleanup::ago(a.published_at.unwrap_or(a.fetched_at), now).into(),
                tone,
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
        let s = State::load(Db::open_in_memory().unwrap(), 1_000_000).unwrap();
        assert_eq!(s.sources.len(), 2);
        assert_eq!(s.articles.len(), 11);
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
        // Mở lại: không gieo thêm.
        let db = s.db;
        let s = State::load(db, 2_000_000).unwrap();
        assert_eq!(s.articles.len(), 11);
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
