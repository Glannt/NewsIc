//! Tiến trình `app`: cửa sổ chính (Slint, không WebView).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod board;
mod browser;
mod cleanup;
mod fetch;
mod state;
mod thumbs;
mod window_state;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use board::Mode;
use news_core::topic::Topic;
use slint::winit_030::{WinitWindowAccessor, winit};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use state::State;
use storage::Db;
use window_state::{Bounds, WinState};

slint::include_modules!();

type Shared = Rc<RefCell<State>>;

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

/// `newsic.db` trong thư mục dữ liệu của người dùng (`%APPDATA%\Newsic\data`, `~/.local/share/newsic`).
fn db_path() -> Option<PathBuf> {
    let dirs = directories::ProjectDirs::from("", "", "Newsic")?;
    std::fs::create_dir_all(dirs.data_dir()).ok()?;
    Some(dirs.data_dir().join("newsic.db"))
}

/// Ảnh thu nhỏ trong thư mục cache của người dùng (`%LOCALAPPDATA%\Newsic\cache\thumbs`, `~/.cache/newsic/thumbs`).
fn thumb_dir() -> Option<PathBuf> {
    let dirs = directories::ProjectDirs::from("", "", "Newsic")?;
    Some(dirs.cache_dir().join("thumbs"))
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

/// Ghi lỗi lên thanh trên thay vì nuốt.
fn report<T>(ui: &MainWindow, what: &str, r: storage::Result<T>) -> Option<T> {
    match r {
        Ok(v) => Some(v),
        Err(e) => {
            ui.set_error_text(format!("Lỗi {what}: {e}").into());
            None
        }
    }
}

fn refresh(ui: &MainWindow, st: &State) {
    let t = now();
    let articles = st.article_data(t);
    if let Some(hero) = articles.first() {
        ui.set_hero(hero.clone());
    }
    ui.set_articles(ModelRc::new(VecModel::from(
        articles.iter().skip(1).take(3).cloned().collect::<Vec<_>>(),
    )));
    ui.set_recent(ModelRc::new(VecModel::from(articles)));
    ui.set_pages(ModelRc::new(VecModel::from(st.page_data())));
    ui.set_sources(ModelRc::new(VecModel::from(st.source_data())));
    let last = st
        .db
        .setting("cleanup.last_run")
        .ok()
        .flatten()
        .and_then(|v| v.parse().ok());
    let removed = st
        .db
        .setting("cleanup.last_removed")
        .ok()
        .flatten()
        .unwrap_or_default();
    ui.set_cleanup_status(
        match last {
            Some(l) => format!(
                "Lần dọn cuối: {} · đã xoá {removed} bài.",
                cleanup::ago(l, t)
            ),
            None => "Chưa dọn lần nào.".into(),
        }
        .into(),
    );
}

// ---- giao diện sáng/tối, nền ----

fn load_appearance(ui: &MainWindow, db: &Db) {
    let theme = ui.global::<Theme>();
    match db.setting("theme.mode").ok().flatten().as_deref() {
        Some("dark") => theme.set_mode(ThemeMode::Dark),
        Some("system") => theme.set_mode(ThemeMode::System),
        _ => theme.set_mode(ThemeMode::Light),
    }
    match db.setting("theme.surface").ok().flatten().as_deref() {
        Some("mesh") => theme.set_surface(SurfaceStyle::Mesh),
        Some("frosted") => theme.set_surface(SurfaceStyle::Frosted),
        _ => theme.set_surface(SurfaceStyle::Flat),
    }
}

fn save_appearance(ui: &MainWindow, db: &Db) -> storage::Result<()> {
    let theme = ui.global::<Theme>();
    let mode = match theme.get_mode() {
        ThemeMode::Dark => "dark",
        ThemeMode::System => "system",
        ThemeMode::Light => "light",
    };
    let surface = match theme.get_surface() {
        SurfaceStyle::Mesh => "mesh",
        SurfaceStyle::Frosted => "frosted",
        SurfaceStyle::Flat => "flat",
    };
    db.set_setting("theme.mode", mode)?;
    db.set_setting("theme.surface", surface)
}

// ---- cửa sổ ----

/// Lần đầu ở giữa màn hình chính; sau đó khôi phục kích thước, vị trí, phóng to đã lưu.
fn restore_window(ui: &MainWindow, saved: Option<WinState>) -> bool {
    let window = ui.window();
    let placed = window.with_winit_window(|w| {
        let primary = w.primary_monitor().or_else(|| w.current_monitor());
        let scale = primary
            .as_ref()
            .map_or(1.0, winit::monitor::MonitorHandle::scale_factor);
        let rect = |m: &winit::monitor::MonitorHandle| {
            let (p, s) = (m.position(), m.size());
            Bounds {
                x: p.x,
                y: p.y,
                w: i32::try_from(s.width).unwrap_or(i32::MAX),
                h: i32::try_from(s.height).unwrap_or(i32::MAX),
            }
        };
        let mut monitors: Vec<Bounds> = primary.iter().map(rect).collect();
        monitors.extend(w.available_monitors().map(|m| rect(&m)));
        #[allow(clippy::cast_possible_truncation, reason = "kích thước cửa sổ, nhỏ")]
        let px = |logical: f64| (logical * scale).round() as i32;
        window_state::placement(
            saved,
            &monitors,
            (px(1280.0), px(760.0)),
            (px(1080.0), px(660.0)),
        )
    });
    let Some(p) = placed else { return false };
    // Qua winit, không qua `Window::set_size` của Slint (cái đó ghim kích thước, chặn phóng to).
    window.with_winit_window(|w| {
        w.set_outer_position(winit::dpi::PhysicalPosition::new(p.bounds.x, p.bounds.y));
        let _ = w.request_inner_size(winit::dpi::PhysicalSize::new(
            u32::try_from(p.bounds.w).unwrap_or(1280),
            u32::try_from(p.bounds.h).unwrap_or(760),
        ));
        w.set_maximized(p.maximized);
    });
    true
}

/// Cửa sổ winit chỉ có sau khi vòng sự kiện chạy: thử lại mỗi 10 ms, tối đa 1 giây.
fn place_when_ready(weak: slint::Weak<MainWindow>, saved: Option<WinState>, tries: u32) {
    slint::Timer::single_shot(Duration::from_millis(10), move || {
        if let Some(ui) = weak.upgrade()
            && !restore_window(&ui, saved)
            && tries < 100
        {
            place_when_ready(weak, saved, tries + 1);
        }
    });
}

/// Lưu trạng thái cửa sổ. Khi đang phóng to, giữ kích thước thường đã lưu trước đó.
fn save_window(ui: &MainWindow, db: &Db) -> storage::Result<()> {
    let window = ui.window();
    let maximized = window
        .with_winit_window(winit::window::Window::is_maximized)
        .unwrap_or(false);
    let previous = db
        .setting("window.main")?
        .as_deref()
        .and_then(WinState::decode);
    let bounds = match previous {
        Some(prev) if maximized => prev.bounds,
        _ => {
            let (p, s) = (window.position(), window.size());
            Bounds {
                x: p.x,
                y: p.y,
                w: i32::try_from(s.width).unwrap_or(i32::MAX),
                h: i32::try_from(s.height).unwrap_or(i32::MAX),
            }
        }
    };
    db.set_setting("window.main", &WinState { bounds, maximized }.encode())
}

fn wire_window(ui: &MainWindow, state: &Shared) {
    let weak = ui.as_weak();
    ui.on_start_drag(move || {
        if let Some(ui) = weak.upgrade() {
            ui.window().with_winit_window(|w| w.drag_window().ok());
        }
    });
    let weak = ui.as_weak();
    ui.on_start_resize(move |dir| {
        use winit::window::ResizeDirection as D;
        let d = match dir {
            0 => D::North,
            1 => D::NorthEast,
            2 => D::East,
            3 => D::SouthEast,
            4 => D::South,
            5 => D::SouthWest,
            6 => D::West,
            _ => D::NorthWest,
        };
        if let Some(ui) = weak.upgrade() {
            ui.window()
                .with_winit_window(|w| w.drag_resize_window(d).ok());
        }
    });
    let weak = ui.as_weak();
    ui.on_toggle_maximize(move || {
        if let Some(ui) = weak.upgrade() {
            ui.window()
                .with_winit_window(|w| w.set_maximized(!w.is_maximized()));
        }
    });
    let weak = ui.as_weak();
    ui.on_minimize_window(move || {
        if let Some(ui) = weak.upgrade() {
            ui.window().set_minimized(true);
        }
    });
    // Đóng bằng nút trên thanh trên hoặc Alt+F4: lưu cửa sổ và giao diện trước.
    let on_close = {
        let (weak, state) = (ui.as_weak(), state.clone());
        move || {
            if let Some(ui) = weak.upgrade() {
                let st = state.borrow();
                let _ = report(&ui, "lưu cửa sổ", save_window(&ui, &st.db));
                let _ = report(&ui, "lưu giao diện", save_appearance(&ui, &st.db));
            }
        }
    };
    // Alt+F4 đi cùng đường với nút đóng: chạy chuyển cảnh, rồi `close-window` lưu và ẩn cửa sổ.
    let weak = ui.as_weak();
    ui.window()
        .on_close_requested(move || match weak.upgrade() {
            Some(ui) => {
                ui.invoke_window_action(WindowAction::Close);
                slint::CloseRequestResponse::KeepWindowShown
            }
            None => slint::CloseRequestResponse::HideWindow,
        });
    let weak = ui.as_weak();
    ui.on_close_window(move || {
        on_close();
        if let Some(ui) = weak.upgrade() {
            let _ = ui.hide();
        }
    });
}

// ---- bố cục, nguồn ----

/// Callback sửa bố cục: chạy `f`, lưu, vẽ lại.
fn on_layout<A: 'static>(
    ui: &MainWindow,
    state: &Shared,
    f: impl Fn(&mut State, A) + 'static,
) -> impl Fn(A) + 'static {
    let (weak, state) = (ui.as_weak(), state.clone());
    move |args| {
        let Some(ui) = weak.upgrade() else { return };
        let mut st = state.borrow_mut();
        f(&mut st, args);
        report(&ui, "lưu bố cục", st.save_layout());
        refresh(&ui, &st);
    }
}

fn wire_board(ui: &MainWindow, state: &Shared) {
    let drag = on_layout(
        ui,
        state,
        |st, (page, index, resize, dx, dy): (i32, i32, bool, i32, i32)| {
            let mode = if resize { Mode::Resize } else { Mode::Move };
            if let (Ok(p), Ok(i)) = (usize::try_from(page), usize::try_from(index))
                && let Some(page) = st.pages.get_mut(p)
            {
                page.drag(i, mode, dx, dy);
            }
        },
    );
    ui.on_panel_drag(move |p, i, r, dx, dy| drag((p, i, r, dx, dy)));
    let rename = on_layout(
        ui,
        state,
        |st, (page, index, title): (i32, i32, SharedString)| {
            let title = title.trim();
            if let Some(p) = st.panel_mut(page, index)
                && !title.is_empty()
            {
                title.clone_into(&mut p.title);
            }
        },
    );
    ui.on_panel_rename(move |p, i, t| rename((p, i, t)));
    let cycle = on_layout(ui, state, |st, (page, index): (i32, i32)| {
        if let Some(p) = st.panel_mut(page, index) {
            let next = Topic::ALL
                .iter()
                .position(|t| *t == p.topic)
                .map_or(0, |i| i + 1);
            p.topic = Topic::ALL[next % Topic::ALL.len()];
        }
    });
    ui.on_panel_cycle_topic(move |p, i| cycle((p, i)));
}

fn wire_sources(ui: &MainWindow, state: &Shared, path: Option<&PathBuf>) {
    let (weak, shared, path) = (ui.as_weak(), state.clone(), path.cloned());
    ui.on_add_source(move |url| {
        let Some(ui) = weak.upgrade() else { return };
        let url = url.trim();
        let added = {
            let mut st = shared.borrow_mut();
            let error = match source_name(url) {
                Ok(name) => match report(&ui, "thêm nguồn", st.db.add_source(&name, url, now()))
                {
                    Some(true) => "",
                    Some(false) => "Nguồn này đã có",
                    None => "Không lưu được nguồn",
                },
                Err(e) => e,
            };
            ui.set_source_error(error.into());
            report(&ui, "đọc nguồn", st.reload_sources());
            refresh(&ui, &st);
            st.sources
                .iter()
                .find(|s| error.is_empty() && s.url == url)
                .map(|s| s.id)
        };
        if let Some(id) = added {
            run_fetch(&ui, &shared, path.as_ref(), Some(id));
        }
    });
    let (weak, st) = (ui.as_weak(), state.clone());
    ui.on_remove_source(move |index| {
        let Some(ui) = weak.upgrade() else { return };
        let mut st = st.borrow_mut();
        if let Some(id) = usize::try_from(index)
            .ok()
            .and_then(|i| st.sources.get(i))
            .map(|s| s.id)
        {
            report(&ui, "xoá nguồn", st.db.remove_source(id));
        }
        report(&ui, "đọc nguồn", st.reload_sources());
        refresh(&ui, &st);
    });
    let (weak, st) = (ui.as_weak(), state.clone());
    ui.on_appearance_changed(move || {
        if let Some(ui) = weak.upgrade() {
            report(&ui, "lưu giao diện", save_appearance(&ui, &st.borrow().db));
        }
    });
}

// ---- dọn tin cũ ----

fn setting_i32(db: &Db, key: &str, default: i32, allowed: &[i32]) -> i32 {
    db.setting(key)
        .ok()
        .flatten()
        .and_then(|v| v.parse().ok())
        .filter(|v| allowed.contains(v))
        .unwrap_or(default)
}

/// Dọn nếu đến hạn (hoặc `force`). Có file CSDL thì chạy trên luồng nền với kết nối riêng.
fn run_cleanup(ui: &MainWindow, state: &Shared, path: Option<&PathBuf>, force: bool) {
    let st = state.borrow();
    let retention = setting_i32(
        &st.db,
        "cleanup.retention_days",
        cleanup::DEFAULT_RETENTION_DAYS,
        &cleanup::RETENTION_DAYS,
    );
    let hours = setting_i32(
        &st.db,
        "cleanup.interval_hours",
        cleanup::DEFAULT_INTERVAL_HOURS,
        &cleanup::INTERVAL_HOURS,
    );
    let last = st
        .db
        .setting("cleanup.last_run")
        .ok()
        .flatten()
        .and_then(|v| v.parse().ok());
    let t = now();
    if !force && !cleanup::due(last, i64::from(hours) * 3600, t) {
        return;
    }
    let thumbs = st.thumb_dir.clone();
    let purge = move |db: &Db| -> storage::Result<usize> {
        let n = db.purge_articles(cleanup::cutoff(retention, t))?;
        if let Some(dir) = &thumbs {
            let secs = u64::try_from(cleanup::cutoff(retention, t)).unwrap_or(0);
            thumbs::prune(dir, UNIX_EPOCH + Duration::from_secs(secs));
        }
        db.compact()?;
        db.set_setting("cleanup.last_run", &t.to_string())?;
        db.set_setting("cleanup.last_removed", &n.to_string())?;
        Ok(n)
    };
    let Some(path) = path.cloned() else {
        // CSDL trong bộ nhớ (không mở được file): dọn ngay, dữ liệu nhỏ.
        report(ui, "dọn tin cũ", purge(&st.db));
        drop(st);
        let mut st = state.borrow_mut();
        report(ui, "đọc bài", st.reload_articles());
        refresh(ui, &st);
        return;
    };
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let error = Db::open(&path)
            .and_then(|db| purge(&db))
            .err()
            .map(|e| e.to_string());
        let _ = weak.upgrade_in_event_loop(move |ui| {
            ui.invoke_cleanup_finished(error.unwrap_or_default().into());
        });
    });
}

fn wire_cleanup(ui: &MainWindow, state: &Shared, path: Option<&PathBuf>) -> slint::Timer {
    {
        let st = state.borrow();
        ui.set_retention_days(setting_i32(
            &st.db,
            "cleanup.retention_days",
            cleanup::DEFAULT_RETENTION_DAYS,
            &cleanup::RETENTION_DAYS,
        ));
        ui.set_cleanup_hours(setting_i32(
            &st.db,
            "cleanup.interval_hours",
            cleanup::DEFAULT_INTERVAL_HOURS,
            &cleanup::INTERVAL_HOURS,
        ));
    }
    let (weak, st) = (ui.as_weak(), state.clone());
    ui.on_set_retention(move |d| {
        if let Some(ui) = weak.upgrade() {
            ui.set_retention_days(d);
            report(
                &ui,
                "lưu cài đặt",
                st.borrow()
                    .db
                    .set_setting("cleanup.retention_days", &d.to_string()),
            );
        }
    });
    let (weak, st) = (ui.as_weak(), state.clone());
    ui.on_set_cleanup_hours(move |h| {
        if let Some(ui) = weak.upgrade() {
            ui.set_cleanup_hours(h);
            report(
                &ui,
                "lưu cài đặt",
                st.borrow()
                    .db
                    .set_setting("cleanup.interval_hours", &h.to_string()),
            );
        }
    });
    let (weak, st, p) = (ui.as_weak(), state.clone(), path.cloned());
    ui.on_cleanup_now(move || {
        if let Some(ui) = weak.upgrade() {
            run_cleanup(&ui, &st, p.as_ref(), true);
        }
    });
    let (weak, st) = (ui.as_weak(), state.clone());
    ui.on_cleanup_finished(move |error| {
        let Some(ui) = weak.upgrade() else { return };
        if !error.is_empty() {
            ui.set_error_text(format!("Lỗi dọn tin cũ: {error}").into());
        }
        let mut st = st.borrow_mut();
        report(&ui, "đọc bài", st.reload_articles());
        refresh(&ui, &st);
    });
    // Kiểm hạn lúc mở app và mỗi 10 phút.
    run_cleanup(ui, state, path, false);
    let timer = slint::Timer::default();
    let (weak, st, p) = (ui.as_weak(), state.clone(), path.cloned());
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_secs(600),
        move || {
            if let Some(ui) = weak.upgrade() {
                run_cleanup(&ui, &st, p.as_ref(), false);
            }
        },
    );
    timer
}

/// shortcut: nhạc mẫu (tên bài tự đặt); thay bằng thư viện thật và `player` qua IPC ở P0-07 / P4.
fn sample_music(ui: &MainWindow) {
    let track = |title: &str, artist: &str, length: &str, tone, tag: &str, added: &str| Track {
        title: title.into(),
        artist: artist.into(),
        length: length.into(),
        tone,
        tag: tag.into(),
        added: added.into(),
    };
    let library = vec![
        track(
            "Morning Lofi",
            "Coffee & Books",
            "3:45",
            1,
            "Lofi",
            "2 ngày trước",
        ),
        track(
            "Autumn Leaves",
            "Chill Guitar",
            "4:12",
            2,
            "Acoustic",
            "1 tuần trước",
        ),
        track(
            "Rainy Window",
            "Lofi Beats",
            "2:58",
            3,
            "Lofi",
            "2 tuần trước",
        ),
        track(
            "Deep Focus",
            "Ambient",
            "5:07",
            0,
            "Tập trung",
            "1 tháng trước",
        ),
        track("Night Drive", "Synth Club", "3:31", 2, "", "3 tháng trước"),
    ];
    ui.set_now_playing(library[0].clone());
    ui.set_queue(ModelRc::new(VecModel::from(library[1..4].to_vec())));
    ui.set_library(ModelRc::new(VecModel::from(library)));
}

// ---- tải feed (T1) ----

/// Tải feed trên luồng nền (`only`: một nguồn vừa thêm; `None`: mọi nguồn), xong thì gọi `feeds-fetched`.
fn run_fetch(ui: &MainWindow, state: &Shared, path: Option<&PathBuf>, only: Option<i64>) {
    let (sources, thumbs): (Vec<storage::Source>, _) = {
        let st = state.borrow();
        let sources = st
            .sources
            .iter()
            .filter(|s| only.is_none_or(|id| s.id == id))
            .cloned()
            .collect();
        (sources, st.thumb_dir.clone())
    };
    if sources.is_empty() {
        return;
    }
    state.borrow_mut().fetching += 1;
    ui.set_fetch_status("Đang tải tin…".into());
    let t = now();
    let message = |r: storage::Result<fetch::Outcome>| {
        r.map_or_else(|e| format!("Lỗi lưu bài: {e}"), |o| o.message())
    };
    let Some(path) = path.cloned() else {
        // shortcut: CSDL trong bộ nhớ (không mở được file) không chia sẻ được với luồng nền nên tải
        // ngay trên luồng UI, cửa sổ đứng vài giây; chỉ xảy ra khi đã báo lỗi CSDL.
        let msg = message(fetch::fetch_all(&mut state.borrow_mut().db, &sources, t));
        ui.invoke_feeds_fetched(msg.into());
        return;
    };
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let notify = |msg: String| {
            let _ = weak.upgrade_in_event_loop(move |ui| ui.invoke_feeds_fetched(msg.into()));
        };
        let mut db = match Db::open(&path) {
            Ok(db) => db,
            Err(e) => return notify(format!("Lỗi lưu bài: {e}")),
        };
        notify(message(fetch::fetch_all(&mut db, &sources, t)));
        // Bài hiện trước; ảnh thu nhỏ làm sau rồi vẽ lại. Lỗi ở bước này chỉ làm thiếu ảnh nên bỏ qua.
        if let Some(dir) = thumbs
            && fetch::fill_thumbs(&db, &dir).unwrap_or(0) > 0
        {
            let _ = weak.upgrade_in_event_loop(|ui| ui.invoke_thumbs_ready());
        }
    });
}

/// Làm mới tin (T5): bằng tay (nút), theo chu kỳ 15 / 30 / 60 phút, và một lần lúc mở app.
fn wire_fetch(ui: &MainWindow, state: &Shared, path: Option<&PathBuf>) -> slint::Timer {
    ui.set_fetch_minutes(setting_i32(
        &state.borrow().db,
        "fetch.interval_min",
        fetch::DEFAULT_MINUTES,
        &fetch::MINUTES,
    ));
    let (weak, st) = (ui.as_weak(), state.clone());
    ui.on_feeds_fetched(move |msg| {
        let Some(ui) = weak.upgrade() else { return };
        let mut st = st.borrow_mut();
        st.fetching = st.fetching.saturating_sub(1);
        report(
            &ui,
            "lưu giờ làm mới",
            st.db.set_setting("fetch.last_run", &now().to_string()),
        );
        report(&ui, "đọc bài", st.reload_articles());
        report(&ui, "đọc nguồn", st.reload_sources());
        ui.set_fetch_status(msg);
        refresh(&ui, &st);
    });
    let (weak, st) = (ui.as_weak(), state.clone());
    ui.on_thumbs_ready(move || {
        if let Some(ui) = weak.upgrade() {
            refresh(&ui, &st.borrow());
        }
    });
    let (weak, st, p) = (ui.as_weak(), state.clone(), path.cloned());
    ui.on_refresh_feeds(move || {
        if let Some(ui) = weak.upgrade() {
            run_fetch(&ui, &st, p.as_ref(), None);
        }
    });
    let (weak, st) = (ui.as_weak(), state.clone());
    ui.on_set_fetch_minutes(move |m| {
        let Some(ui) = weak.upgrade() else { return };
        if fetch::MINUTES.contains(&m) {
            ui.set_fetch_minutes(m);
            report(
                &ui,
                "lưu cài đặt",
                st.borrow()
                    .db
                    .set_setting("fetch.interval_min", &m.to_string()),
            );
        }
    });
    run_fetch(ui, state, path, None);
    let (weak, st, p) = (ui.as_weak(), state.clone(), path.cloned());
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_secs(60),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let last = {
                let s = st.borrow();
                if s.fetching > 0 {
                    return;
                }
                s.db.setting("fetch.last_run")
                    .ok()
                    .flatten()
                    .and_then(|v| v.parse().ok())
            };
            if cleanup::due(last, i64::from(ui.get_fetch_minutes()) * 60, now()) {
                run_fetch(&ui, &st, p.as_ref(), None);
            }
        },
    );
    timer
}

/// Nút "Đọc bài gốc": mở trình duyệt; lỗi hiện ngay dưới nút.
fn wire_article(ui: &MainWindow) {
    let weak = ui.as_weak();
    ui.on_open_link(move |url| {
        let error = browser::open(&url)
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        if let Some(ui) = weak.upgrade() {
            ui.set_link_error(error.into());
        }
    });
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Cần backend winit để kéo/đổi cỡ cửa sổ không viền.
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .select()?;
    let ui = MainWindow::new()?;

    let path = db_path();
    let (db, path) = match path.as_deref().map(Db::open) {
        Some(Ok(db)) => (db, path),
        failed => {
            if let Some(Err(e)) = failed {
                ui.set_error_text(
                    format!("Không mở được CSDL ({e}); thay đổi sẽ không được lưu").into(),
                );
            }
            (Db::open_in_memory()?, None)
        }
    };
    let state: Shared = Rc::new(RefCell::new(State::load(db, now())?));
    state.borrow_mut().thumb_dir = thumb_dir();

    // shortcut: trình phát dùng dữ liệu mẫu; nối với `player` qua IPC ở P0-07 / P4.
    ui.set_playlists(ModelRc::new(VecModel::from(
        ["Lofi sáng", "Acoustic", "Tập trung"]
            .map(SharedString::from)
            .to_vec(),
    )));
    sample_music(&ui);

    let saved_window = {
        let st = state.borrow();
        load_appearance(&ui, &st.db);
        refresh(&ui, &st);
        st.db
            .setting("window.main")
            .ok()
            .flatten()
            .as_deref()
            .and_then(WinState::decode)
    };
    wire_window(&ui, &state);
    wire_article(&ui);
    wire_board(&ui, &state);
    wire_sources(&ui, &state, path.as_ref());
    let _fetch_timer = wire_fetch(&ui, &state, path.as_ref());
    let _cleanup_timer = wire_cleanup(&ui, &state, path.as_ref());

    ui.show()?;
    place_when_ready(ui.as_weak(), saved_window, 0);
    slint::run_event_loop()?;
    Ok(())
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
}
