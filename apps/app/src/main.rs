//! Tiến trình `app`: cửa sổ chính (Dioxus native, bộ vẽ Blitz, không WebView).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod grid;

use dioxus::prelude::*;
use grid::{COLS, Mode, Rect};

// shortcut: dữ liệu mẫu cho P0-02; thay bằng dữ liệu SQLite ở P1/P3.
const SAMPLE_ARTICLE: &str = include_str!("sample_article.html");
const CSS: &str = include_str!("app.css");

/// Đang kéo: khu vực nào, kiểu kéo, ô lúc bắt đầu và ô hiện tại dưới chuột.
#[derive(Clone, Copy, PartialEq)]
struct Drag {
    panel: usize,
    mode: Mode,
    start: Option<(i32, i32)>,
    cur: (i32, i32),
}

impl Drag {
    fn new(panel: usize, mode: Mode) -> Self {
        Self {
            panel,
            mode,
            start: None,
            cur: (0, 0),
        }
    }

    /// Vị trí xem trước của khu vực đang kéo.
    fn preview(self, r: Rect) -> Rect {
        let (sx, sy) = self.start.unwrap_or(self.cur);
        grid::apply(r, self.mode, self.cur.0 - sx, self.cur.1 - sy)
    }
}

fn main() {
    dioxus::launch(app);
}

fn app() -> Element {
    let panels = use_signal(|| {
        vec![
            ("Thời sự", Rect::new(0, 0, 4, 3)),
            ("Công nghệ", Rect::new(4, 0, 5, 3)),
            ("Thể thao", Rect::new(9, 0, 3, 4)),
            ("Kinh doanh", Rect::new(0, 3, 6, 2)),
        ]
    });
    let mut reading = use_signal(|| false);
    let mut dark = use_signal(|| false);
    let article = use_hook(|| news_core::sanitize_html(SAMPLE_ARTICLE));
    let theme = if dark() { "root dark" } else { "root" };

    rsx! {
        document::Title { "Tin tức và nhạc" }
        style { {CSS} }
        div { class: "{theme}",
            header { class: "bar",
                h1 { "Tin tức và nhạc" }
                button { onclick: move |_| reading.toggle(),
                    if reading() { "← Về lưới tin" } else { "Đọc bài mẫu" }
                }
                button { onclick: move |_| dark.toggle(),
                    if dark() { "Giao diện sáng" } else { "Giao diện tối" }
                }
            }
            if reading() {
                article { class: "article", dangerous_inner_html: "{article}" }
            } else {
                Board { panels }
            }
        }
    }
}

/// Lưới tin 12 cột: kéo tiêu đề để dời, kéo góc để đổi cỡ.
#[component]
fn Board(panels: Signal<Vec<(&'static str, Rect)>>) -> Element {
    let mut drag = use_signal(|| None::<Drag>);
    let rows = panels
        .read()
        .iter()
        .map(|(_, r)| r.y + r.h)
        .max()
        .unwrap_or(0)
        + 3;
    let grid_style = format!("grid-template-rows: repeat({rows}, 80px);");

    rsx! {
        div { class: "board",
            div { class: "grid", style: "{grid_style}",
                for (i, (title, rect)) in panels.read().iter().copied().enumerate() {
                    {
                        let dragging = drag().filter(|d| d.panel == i);
                        let r = dragging.map_or(rect, |d| d.preview(rect));
                        rsx! {
                            section {
                                key: "{i}",
                                class: if dragging.is_some() { "panel dragging" } else { "panel" },
                                style: "grid-column: {r.x + 1} / span {r.w}; grid-row: {r.y + 1} / span {r.h};",
                                div {
                                    class: "panel-head",
                                    onmousedown: move |_| drag.set(Some(Drag::new(i, Mode::Move))),
                                    "{title}"
                                    span { class: "size", "{r.w}×{r.h}" }
                                }
                                div { class: "panel-body",
                                    for n in 1..=8 {
                                        p { "Tiêu đề bài viết mẫu số {n} của khu {title}" }
                                    }
                                }
                                div {
                                    class: "resize",
                                    onmousedown: move |_| drag.set(Some(Drag::new(i, Mode::Resize))),
                                }
                            }
                        }
                    }
                }
            }
            // Blitz chưa cho đo kích thước phần tử (onmounted, onresize chưa hỗ trợ):
            // khi kéo, phủ một lưới ô trong suốt để biết chuột đang ở ô nào.
            if drag().is_some() {
                div {
                    class: "grid overlay",
                    style: "{grid_style}",
                    onmouseup: move |_| {
                        if let Some(d) = drag() {
                            let mut p = panels.write();
                            p[d.panel].1 = d.preview(p[d.panel].1);
                        }
                        drag.set(None);
                    },
                    for row in 0..rows {
                        for col in 0..COLS {
                            div {
                                key: "{row}-{col}",
                                class: "cell",
                                style: "grid-column: {col + 1}; grid-row: {row + 1};",
                                onmousemove: move |_| {
                                    if let Some(mut d) = drag() {
                                        d.start.get_or_insert((col, row));
                                        d.cur = (col, row);
                                        drag.set(Some(d));
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}
