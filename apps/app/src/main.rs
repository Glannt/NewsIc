//! Tiến trình `app`: cửa sổ chính (Dioxus native, bộ vẽ Blitz, không WebView).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use dioxus::prelude::*;

fn main() {
    dioxus::launch(app);
}

fn app() -> Element {
    rsx! {
        main {
            h1 { "Tin tức và nhạc" }
            p { "Khung P0-01" }
        }
    }
}
