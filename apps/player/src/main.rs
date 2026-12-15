//! Tiến trình `player`: phát nhạc, đảo nhạc, khay hệ thống (Slint).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

slint::slint! {
    export component PlayerIsland inherits Window {
        title: "Đảo nhạc";
        width: 360px;
        height: 48px;
        Text {
            text: "Chưa phát bài nào";
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    PlayerIsland::new()?.run()
}
