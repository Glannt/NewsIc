//! Tiến trình `app`: cửa sổ chính (Slint, không WebView).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use slint::{ModelRc, SharedString, VecModel};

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

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;

    // shortcut: dữ liệu mẫu để dựng giao diện; thay bằng dữ liệu SQLite ở P1 (tin) và P4 (nhạc).
    ui.set_hero(article(
        "Trí tuệ nhân tạo thế hệ mới định hình tương lai công nghệ",
        "Công nghệ",
        5,
        2,
    ));
    ui.set_articles(ModelRc::new(VecModel::from(vec![
        article(
            "Lễ hội văn hoá Hà Nội thu hút hàng nghìn người tham quan",
            "Thời sự",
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

    ui.run()
}
