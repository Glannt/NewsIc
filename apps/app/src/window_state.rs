//! Nhớ kích thước, vị trí, trạng thái phóng to của cửa sổ chính (spec "Trạng thái cửa sổ").
//! Đơn vị: pixel vật lý. Lưu trong bảng `settings` (thư mục dữ liệu của người dùng).

/// Hình chữ nhật: vị trí + kích thước.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WinState {
    pub bounds: Bounds,
    pub maximized: bool,
}

impl WinState {
    /// Dạng lưu: `x,y,w,h,maximized(0/1)`.
    #[must_use]
    pub fn encode(self) -> String {
        let b = self.bounds;
        format!(
            "{},{},{},{},{}",
            b.x,
            b.y,
            b.w,
            b.h,
            u8::from(self.maximized)
        )
    }

    /// Chuỗi hỏng thì `None` (khi đó mở cửa sổ mặc định).
    #[must_use]
    pub fn decode(s: &str) -> Option<Self> {
        let v: Vec<i32> = s
            .split(',')
            .map(|p| p.trim().parse().ok())
            .collect::<Option<_>>()?;
        let [x, y, width, height, max] = v[..] else {
            return None;
        };
        Some(Self {
            bounds: Bounds {
                x,
                y,
                w: width,
                h: height,
            },
            maximized: max == 1,
        })
    }
}

/// Chọn vị trí và kích thước khi mở cửa sổ.
///
/// `monitors[0]` là màn hình chính. Lần đầu (không có `saved`) hoặc khi vị trí đã lưu không còn
/// nằm trên màn hình nào: dùng `default` (kích thước), đặt giữa màn hình chính. Kích thước luôn
/// bị kẹp trong màn hình chứa cửa sổ và không nhỏ hơn `min`.
#[must_use]
pub fn placement(
    saved: Option<WinState>,
    monitors: &[Bounds],
    default: (i32, i32),
    min: (i32, i32),
) -> WinState {
    let Some(&primary) = monitors.first() else {
        // Không biết màn hình: giữ trạng thái đã lưu hoặc mặc định ở góc.
        return saved.unwrap_or(WinState {
            bounds: Bounds {
                x: 0,
                y: 0,
                w: default.0,
                h: default.1,
            },
            maximized: false,
        });
    };
    let fit =
        |w: i32, h: i32, m: Bounds| (w.clamp(min.0.min(m.w), m.w), h.clamp(min.1.min(m.h), m.h));
    // Còn nhìn thấy khi thanh tiêu đề (dải 40px trên cùng, giữa cửa sổ) nằm trong một màn hình.
    let home = saved.and_then(|s| {
        let (cx, cy) = (s.bounds.x + s.bounds.w / 2, s.bounds.y + 20);
        monitors
            .iter()
            .find(|m| cx >= m.x && cx < m.x + m.w && cy >= m.y && cy < m.y + m.h)
            .map(|&m| (s, m))
    });
    if let Some((s, m)) = home {
        let (w, h) = fit(s.bounds.w, s.bounds.h, m);
        WinState {
            bounds: Bounds {
                x: s.bounds.x.clamp(m.x, m.x + m.w - w),
                y: s.bounds.y.clamp(m.y, m.y + m.h - h),
                w,
                h,
            },
            maximized: s.maximized,
        }
    } else {
        let (w, h) = fit(default.0, default.1, primary);
        WinState {
            bounds: Bounds {
                x: primary.x + (primary.w - w) / 2,
                y: primary.y + (primary.h - h) / 2,
                w,
                h,
            },
            maximized: saved.is_some_and(|s| s.maximized),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAIN: Bounds = Bounds {
        x: 0,
        y: 0,
        w: 1920,
        h: 1080,
    };
    const LEFT: Bounds = Bounds {
        x: -1280,
        y: 0,
        w: 1280,
        h: 1024,
    };
    const DEF: (i32, i32) = (1280, 760);
    const MIN: (i32, i32) = (1080, 660);

    fn st(x: i32, y: i32, w: i32, h: i32, maximized: bool) -> WinState {
        WinState {
            bounds: Bounds { x, y, w, h },
            maximized,
        }
    }

    #[test]
    fn first_launch_centers_default_size() {
        assert_eq!(
            placement(None, &[MAIN], DEF, MIN),
            st(320, 160, 1280, 760, false)
        );
    }

    #[test]
    fn saved_state_restored_on_its_monitor() {
        let s = st(-1200, 50, 1100, 700, false);
        assert_eq!(placement(Some(s), &[MAIN, LEFT], DEF, MIN), s);
        let max = st(100, 100, 1300, 800, true);
        assert_eq!(placement(Some(max), &[MAIN], DEF, MIN), max);
    }

    #[test]
    fn unplugged_monitor_falls_back_to_center_keeping_maximized() {
        let s = st(-1200, 50, 1100, 700, true);
        assert_eq!(
            placement(Some(s), &[MAIN], DEF, MIN),
            st(320, 160, 1280, 760, true)
        );
    }

    #[test]
    fn size_clamped_to_monitor_and_min() {
        assert_eq!(
            placement(Some(st(10, 10, 1800, 300, false)), &[MAIN], DEF, MIN),
            st(10, 10, 1800, 660, false)
        );
        assert_eq!(
            placement(Some(st(0, 0, 3000, 2000, false)), &[MAIN], DEF, MIN),
            st(0, 0, 1920, 1080, false)
        );
        let small = Bounds {
            x: 0,
            y: 0,
            w: 1024,
            h: 600,
        };
        assert_eq!(
            placement(None, &[small], DEF, MIN),
            st(0, 0, 1024, 600, false)
        );
    }

    #[test]
    fn encode_decode_round_trip() {
        let s = st(-5, 7, 1200, 700, true);
        assert_eq!(WinState::decode(&s.encode()), Some(s));
        assert_eq!(WinState::decode("1,2,3"), None);
        assert_eq!(WinState::decode("a,b,c,d,e"), None);
    }
}
