//! Tiến trình `app`: cửa sổ chính (Slint, không WebView).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod board;

use std::cell::RefCell;
use std::rc::Rc;

use board::{Mode, Page, Panel, Rect};
use news_core::topic::{Topic, classify};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

slint::include_modules!();

fn article(title: &str, category: &str, minutes: i32, tone: i32) -> Article {
    Article {
        title: title.into(),
        category: category.into(),
        minutes,
        tone,
    }
}

fn track(title: &str, artist: &str) -> Track {
    Track {
        title: title.into(),
        artist: artist.into(),
    }
}

/// Bài đã lấy về (tiêu đề, tóm tắt, link).
struct Headline {
    title: &'static str,
    summary: &'static str,
    link: &'static str,
}

struct State {
    pages: Vec<Page>,
    sources: Vec<SourceData>,
    headlines: Vec<Headline>,
}

fn panel(topic: Topic, x: i32, y: i32, w: i32, h: i32) -> Panel {
    Panel {
        title: topic.label().into(),
        topic,
        rect: Rect::new(x, y, w, h),
    }
}

impl State {
    // shortcut: bố cục, nguồn và bài mẫu; thay bằng SQLite (P1-01) và tin lấy từ feed (P1-02).
    fn sample() -> Self {
        let h = |title, summary, link| Headline {
            title,
            summary,
            link,
        };
        Self {
            pages: vec![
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
            ],
            sources: vec![
                SourceData {
                    name: "VnExpress Số hoá".into(),
                    url: "https://vnexpress.net/rss/so-hoa.rss".into(),
                },
                SourceData {
                    name: "VnExpress Kinh doanh".into(),
                    url: "https://vnexpress.net/rss/kinh-doanh.rss".into(),
                },
            ],
            headlines: vec![
                h(
                    "Trí tuệ nhân tạo thế hệ mới định hình tương lai công nghệ",
                    "Chip AI mới cho điện thoại",
                    "",
                ),
                h(
                    "Phát hiện đoạn tường Vạn lý Trường thành mới ở Bắc Kinh",
                    "Đội khảo cổ khai quật tiền đồn",
                    "",
                ),
                h(
                    "Lãi suất tiết kiệm tiếp tục giảm",
                    "Nhiều ngân hàng điều chỉnh biểu lãi suất",
                    "",
                ),
                h("Kinh tế số Việt Nam tăng trưởng ấn tượng trong năm", "", ""),
                h(
                    "Quốc hội thông qua luật dữ liệu",
                    "Đại biểu biểu quyết tán thành",
                    "",
                ),
                h("Tổng thống Mỹ thăm châu Âu", "", ""),
                h(
                    "Đội tuyển giành chiến thắng ở trận mở màn",
                    "Huấn luyện viên hài lòng",
                    "",
                ),
                h(
                    "Robot thay người trong dây chuyền lắp ráp",
                    "Nhà máy thông minh ở Bắc Ninh",
                    "",
                ),
                h("Bệnh viện mở khoa dinh dưỡng mới", "", ""),
                h("Tuyển sinh đại học năm 2027 có gì mới", "", ""),
                h("Một ngày ở phố cổ", "", ""),
                h(
                    "Giá vàng lập đỉnh mới",
                    "",
                    "https://vnexpress.net/kinh-doanh/gia-vang-1.html",
                ),
            ],
        }
    }

    /// Xếp bài vào khu theo chủ đề rồi đổi sang dữ liệu cho giao diện.
    fn page_data(&self) -> Vec<PageData> {
        let mut items: Vec<Vec<Vec<SharedString>>> = self
            .pages
            .iter()
            .map(|p| vec![Vec::new(); p.panels.len()])
            .collect();
        for a in &self.headlines {
            let topic = classify(a.title, a.summary, &[], a.link);
            if let Some((pi, i)) = board::route(&self.pages, topic) {
                items[pi][i].push(a.title.into());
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

    fn panel_mut(&mut self, page: i32, index: i32) -> Option<&mut Panel> {
        let page = self.pages.get_mut(usize::try_from(page).ok()?)?;
        page.panels.get_mut(usize::try_from(index).ok()?)
    }
}

/// Kiểm tra link nguồn người dùng dán vào; trả tên hiển thị (tên miền).
fn source_name(url: &str) -> Result<String, &'static str> {
    // shortcut: chỉ kiểm tiền tố và tên miền; kiểm thật (tải, tìm feed) ở P1-02 / P2.
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .ok_or("Link phải bắt đầu bằng http:// hoặc https://")?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if host.is_empty() || !host.contains('.') || host.contains(char::is_whitespace) {
        return Err("Link không có tên miền hợp lệ");
    }
    Ok(host.trim_start_matches("www.").to_owned())
}

fn refresh(ui: &MainWindow, state: &State) {
    ui.set_pages(ModelRc::new(VecModel::from(state.page_data())));
    ui.set_sources(ModelRc::new(VecModel::from(state.sources.clone())));
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    let state = Rc::new(RefCell::new(State::sample()));

    // shortcut: dữ liệu mẫu cho trang chủ và trình phát; thay ở P1 (tin) và P4 (nhạc).
    ui.set_hero(article(
        "Trí tuệ nhân tạo thế hệ mới định hình tương lai công nghệ",
        "Công nghệ",
        5,
        2,
    ));
    ui.set_articles(ModelRc::new(VecModel::from(vec![
        article(
            "Lễ hội văn hoá Hà Nội thu hút hàng nghìn người tham quan",
            "Văn hoá",
            3,
            1,
        ),
        article(
            "Kinh tế số Việt Nam tăng trưởng ấn tượng trong năm",
            "Kinh tế",
            4,
            0,
        ),
        article(
            "Đội tuyển giành chiến thắng ở trận mở màn",
            "Thể thao",
            2,
            3,
        ),
    ])));
    ui.set_playlists(ModelRc::new(VecModel::from(
        ["Lofi sáng", "Acoustic", "Tập trung"]
            .map(SharedString::from)
            .to_vec(),
    )));
    ui.set_now_playing(track("Morning Lofi", "Coffee & Books"));
    ui.set_queue(ModelRc::new(VecModel::from(vec![
        track("Autumn Leaves", "Chill Guitar"),
        track("Rainy Window", "Lofi Beats"),
        track("Deep Focus", "Ambient"),
    ])));
    refresh(&ui, &state.borrow());

    wire(&ui, &state);
    ui.run()
}

/// Nối callback của giao diện: mỗi callback sửa `state` rồi vẽ lại trang và danh sách nguồn.
fn wire(ui: &MainWindow, state: &Rc<RefCell<State>>) {
    ui.on_panel_drag({
        let state = state.clone();
        let weak = ui.as_weak();
        move |page, index, resize, dx, dy| {
            let mode = if resize { Mode::Resize } else { Mode::Move };
            if let (Some(ui), Ok(p), Ok(i)) = (
                weak.upgrade(),
                usize::try_from(page),
                usize::try_from(index),
            ) {
                if let Some(page) = state.borrow_mut().pages.get_mut(p) {
                    page.drag(i, mode, dx, dy);
                }
                refresh(&ui, &state.borrow());
            }
        }
    });
    ui.on_panel_rename({
        let state = state.clone();
        let weak = ui.as_weak();
        move |page, index, title| {
            let title = title.trim();
            if let Some(ui) = weak.upgrade() {
                if let Some(p) = state.borrow_mut().panel_mut(page, index)
                    && !title.is_empty()
                {
                    title.clone_into(&mut p.title);
                }
                refresh(&ui, &state.borrow());
            }
        }
    });
    ui.on_panel_cycle_topic({
        let state = state.clone();
        let weak = ui.as_weak();
        move |page, index| {
            if let Some(ui) = weak.upgrade() {
                if let Some(p) = state.borrow_mut().panel_mut(page, index) {
                    let next = Topic::ALL
                        .iter()
                        .position(|t| *t == p.topic)
                        .map_or(0, |i| i + 1);
                    p.topic = Topic::ALL[next % Topic::ALL.len()];
                }
                refresh(&ui, &state.borrow());
            }
        }
    });
    ui.on_add_source({
        let state = state.clone();
        let weak = ui.as_weak();
        move |url| {
            let Some(ui) = weak.upgrade() else { return };
            let url = url.trim();
            let mut st = state.borrow_mut();
            let error = match source_name(url) {
                Ok(_) if st.sources.iter().any(|s| s.url == url) => "Nguồn này đã có",
                Ok(name) => {
                    st.sources.push(SourceData {
                        name: name.into(),
                        url: url.into(),
                    });
                    ""
                }
                Err(e) => e,
            };
            ui.set_source_error(error.into());
            drop(st);
            refresh(&ui, &state.borrow());
        }
    });
    ui.on_remove_source({
        let state = state.clone();
        let weak = ui.as_weak();
        move |index| {
            let Some(ui) = weak.upgrade() else { return };
            if let Ok(i) = usize::try_from(index)
                && i < state.borrow().sources.len()
            {
                state.borrow_mut().sources.remove(i);
            }
            refresh(&ui, &state.borrow());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_name_checks_scheme_and_host() {
        assert_eq!(
            source_name("https://www.vnexpress.net/rss/so-hoa.rss"),
            Ok("vnexpress.net".into())
        );
        assert_eq!(source_name("http://tinhte.vn"), Ok("tinhte.vn".into()));
        assert!(source_name("vnexpress.net").is_err());
        assert!(source_name("https://").is_err());
        assert!(source_name("https://localhost/x").is_err());
        assert!(source_name("javascript:alert(1)").is_err());
    }

    #[test]
    fn sample_headlines_land_in_matching_panels() {
        let pages = State::sample().page_data();
        let titles = |p: usize| -> Vec<(String, usize)> {
            use slint::Model;
            pages[p]
                .panels
                .iter()
                .map(|panel| (panel.topic.to_string(), panel.items.row_count()))
                .collect()
        };
        let main = titles(0);
        assert!(main.contains(&("Công nghệ".into(), 1)));
        // Lãi suất, kinh tế số, giá vàng (theo đường dẫn /kinh-doanh/).
        assert!(main.contains(&("Kinh tế".into(), 3)));
        assert!(main.contains(&("Khác".into(), 1)));
        let life = titles(1);
        assert!(life.contains(&("Văn hoá".into(), 1)));
        assert!(life.contains(&("Tự động hoá".into(), 1)));
    }
}
