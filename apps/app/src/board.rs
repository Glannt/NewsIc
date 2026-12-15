//! Bảng tin 12 cột (T4, T12): trang, khu tin, kéo/đổi cỡ, xếp bài vào khu theo chủ đề.

use news_core::topic::Topic;

pub const COLS: i32 = 12;

/// Vị trí một khu tin, tính theo ô lưới (x, w theo cột; y, h theo hàng).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    #[must_use]
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    const fn overlaps(self, o: Self) -> bool {
        self.x < o.x + o.w && o.x < self.x + self.w && self.y < o.y + o.h && o.y < self.y + self.h
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Move,
    Resize,
}

/// Áp độ lệch `dx`, `dy` (số ô) lên `r`, giữ khu tin nằm trong 12 cột và tối thiểu 2×1 ô.
#[must_use]
pub fn apply(r: Rect, mode: Mode, dx: i32, dy: i32) -> Rect {
    match mode {
        Mode::Move => Rect {
            x: (r.x + dx).clamp(0, COLS - r.w),
            y: (r.y + dy).max(0),
            ..r
        },
        Mode::Resize => Rect {
            w: (r.w + dx).clamp(2, COLS - r.x),
            h: (r.h + dy).max(1),
            ..r
        },
    }
}

#[derive(Clone, Debug)]
pub struct Panel {
    /// Tiêu đề người dùng đặt (sửa được ở "Chỉnh màn hình").
    pub title: String,
    /// Bài thuộc chủ đề này được xếp vào khu.
    pub topic: Topic,
    pub rect: Rect,
}

#[derive(Clone, Debug)]
pub struct Page {
    pub title: String,
    pub panels: Vec<Panel>,
}

impl Page {
    /// Kéo/đổi cỡ khu `index`, rồi đẩy các khu bị đè xuống dưới để không chồng nhau.
    pub fn drag(&mut self, index: usize, mode: Mode, dx: i32, dy: i32) {
        let Some(p) = self.panels.get_mut(index) else {
            return;
        };
        p.rect = apply(p.rect, mode, dx, dy);
        // Đẩy dây chuyền: khu nào đè khu đã đặt thì xuống ngay dưới khu đó.
        let mut placed = vec![index];
        while let Some(i) = placed.pop() {
            let fixed = self.panels[i].rect;
            for j in 0..self.panels.len() {
                if j != i && self.panels[j].rect.overlaps(fixed) {
                    self.panels[j].rect.y = fixed.y + fixed.h;
                    placed.push(j);
                }
            }
        }
        self.compact();
    }

    /// Dồn mọi khu lên trên hết mức có thể (lấp hàng trống), xét từ trên xuống.
    fn compact(&mut self) {
        let mut order: Vec<usize> = (0..self.panels.len()).collect();
        order.sort_by_key(|&i| (self.panels[i].rect.y, self.panels[i].rect.x));
        for (k, &i) in order.iter().enumerate() {
            loop {
                let mut up = self.panels[i].rect;
                up.y -= 1;
                if up.y < 0 || order[..k].iter().any(|&j| self.panels[j].rect.overlaps(up)) {
                    break;
                }
                self.panels[i].rect = up;
            }
        }
    }

    /// Số hàng lưới mà trang chiếm.
    #[must_use]
    pub fn rows(&self) -> i32 {
        self.panels
            .iter()
            .map(|p| p.rect.y + p.rect.h)
            .max()
            .unwrap_or(0)
    }
}

/// Khu nhận bài có chủ đề `topic` trên mọi trang: khu cùng chủ đề đầu tiên, nếu không có
/// thì khu "Khác" đầu tiên. Trả `(trang, khu)`; `None` khi không khu nào nhận.
#[must_use]
pub fn route(pages: &[Page], topic: Topic) -> Option<(usize, usize)> {
    let find = |t: Topic| {
        pages.iter().enumerate().find_map(|(pi, page)| {
            page.panels
                .iter()
                .position(|p| p.topic == t)
                .map(|i| (pi, i))
        })
    };
    find(topic).or_else(|| find(Topic::Other))
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: Rect = Rect::new(2, 1, 4, 3);

    #[test]
    fn move_stays_inside_columns() {
        assert_eq!(apply(R, Mode::Move, 3, 2), Rect { x: 5, y: 3, ..R });
        assert_eq!(apply(R, Mode::Move, 20, 0).x, 8);
        assert_eq!(apply(R, Mode::Move, -9, -9), Rect { x: 0, y: 0, ..R });
    }

    #[test]
    fn resize_keeps_min_size_and_right_edge() {
        assert_eq!(apply(R, Mode::Resize, 1, 1), Rect { w: 5, h: 4, ..R });
        assert_eq!(apply(R, Mode::Resize, 20, 0).w, 10);
        assert_eq!(apply(R, Mode::Resize, -9, -9), Rect { w: 2, h: 1, ..R });
    }

    fn panel(topic: Topic, rect: Rect) -> Panel {
        Panel {
            title: topic.label().into(),
            topic,
            rect,
        }
    }

    #[test]
    fn drag_pushes_overlapped_panels_down() {
        let mut page = Page {
            title: "T".into(),
            panels: vec![
                panel(Topic::Technology, Rect::new(0, 0, 6, 2)),
                panel(Topic::Economy, Rect::new(6, 0, 6, 2)),
                panel(Topic::Sports, Rect::new(6, 2, 6, 2)),
            ],
        };
        // Kéo khu 0 sang phải 6 cột: đè khu 1, khu 1 đè tiếp khu 2.
        page.drag(0, Mode::Move, 6, 0);
        assert_eq!(page.panels[0].rect, Rect::new(6, 0, 6, 2));
        assert_eq!(page.panels[1].rect, Rect::new(6, 2, 6, 2));
        assert_eq!(page.panels[2].rect, Rect::new(6, 4, 6, 2));
        assert_eq!(page.rows(), 6);
        page.drag(9, Mode::Move, 1, 1); // khu không tồn tại: bỏ qua
    }

    #[test]
    fn drag_compacts_empty_rows() {
        let mut page = Page {
            title: "T".into(),
            panels: vec![
                panel(Topic::Technology, Rect::new(0, 0, 6, 2)),
                panel(Topic::Economy, Rect::new(0, 2, 6, 2)),
            ],
        };
        // Kéo khu 0 sang phải: khu 1 được dồn lên hàng 0.
        page.drag(0, Mode::Move, 6, 3);
        assert_eq!(page.panels[0].rect, Rect::new(6, 0, 6, 2));
        assert_eq!(page.panels[1].rect, Rect::new(0, 0, 6, 2));
    }

    #[test]
    fn route_falls_back_to_other() {
        let pages = vec![
            Page {
                title: "1".into(),
                panels: vec![panel(Topic::Economy, R)],
            },
            Page {
                title: "2".into(),
                panels: vec![panel(Topic::Other, R), panel(Topic::Sports, R)],
            },
        ];
        assert_eq!(route(&pages, Topic::Sports), Some((1, 1)));
        assert_eq!(route(&pages, Topic::Health), Some((1, 0)));
        assert_eq!(route(&pages[..1], Topic::Health), None);
    }
}
