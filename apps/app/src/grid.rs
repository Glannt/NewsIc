//! Lưới tin 12 cột (T4): toạ độ theo ô, kéo và đổi cỡ.

pub const COLS: i32 = 12;

/// Vị trí một khu vực tin, tính theo ô lưới (x, w theo cột; y, h theo hàng).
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
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Move,
    Resize,
}

/// Áp độ lệch `dx`, `dy` (số ô) lên `r`, giữ khu vực nằm trong 12 cột và tối thiểu 1×1 ô.
#[must_use]
pub fn apply(r: Rect, mode: Mode, dx: i32, dy: i32) -> Rect {
    match mode {
        Mode::Move => Rect {
            x: (r.x + dx).clamp(0, COLS - r.w),
            y: (r.y + dy).max(0),
            ..r
        },
        Mode::Resize => Rect {
            w: (r.w + dx).clamp(1, COLS - r.x),
            h: (r.h + dy).max(1),
            ..r
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{Mode, Rect, apply};

    const R: Rect = Rect {
        x: 2,
        y: 1,
        w: 4,
        h: 3,
    };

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
        assert_eq!(apply(R, Mode::Resize, -9, -9), Rect { w: 1, h: 1, ..R });
    }
}
