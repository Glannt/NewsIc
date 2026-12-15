//! Giao diện co giãn (spec "Giao diện co giãn"): số `px` chỉ được ghi trong `metrics.slint`,
//! viền/đường kẻ 1px và cỡ cửa sổ mặc định/tối thiểu của `MainWindow`.

use std::fs;
use std::path::Path;

/// Cỡ cửa sổ (`preferred-*`, `min-*` của `MainWindow`) là ngoại lệ được ghi px.
const WINDOW_SIZES: [&str; 4] = [
    "preferred-width: 1280px;",
    "preferred-height: 760px;",
    "min-width: 1080px;",
    "min-height: 660px;",
];

/// Trả các số `px` trong dòng, bỏ phần chú thích `//`.
fn px_literals(line: &str) -> Vec<String> {
    let code = line.split("//").next().unwrap_or("");
    let bytes = code.as_bytes();
    let mut found = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        // Số đứng đầu một từ (không phải phần cuối tên như `space-2xs`, `h1`).
        let starts_number =
            bytes[i].is_ascii_digit() && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric());
        if starts_number {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            if code[i..].starts_with("px") {
                found.push(code[start..i + 2].to_string());
            }
        } else {
            i += 1;
        }
    }
    found
}

#[test]
fn no_hard_coded_px_outside_tokens() {
    let ui = Path::new(env!("CARGO_MANIFEST_DIR")).join("ui");
    let mut bad = Vec::new();
    for entry in fs::read_dir(&ui).expect("thư mục ui") {
        let path = entry.expect("mục trong ui").path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.extension().is_none_or(|e| e != "slint") || name == "metrics.slint" {
            continue;
        }
        let text = fs::read_to_string(&path).expect("đọc file slint");
        for (n, line) in text.lines().enumerate() {
            if WINDOW_SIZES.iter().any(|w| line.trim() == *w) {
                continue;
            }
            for lit in px_literals(line) {
                if lit != "1px" {
                    bad.push(format!("{name}:{}: {lit}", n + 1));
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "px gán cứng, dùng token trong metrics.slint:\n{}",
        bad.join("\n")
    );
}

#[test]
fn finds_px_literals() {
    assert_eq!(px_literals("width: 12px; // 99px"), ["12px"]);
    assert_eq!(px_literals("x: a - 1px; y: 6.5px;"), ["1px", "6.5px"]);
    assert_eq!(
        px_literals("font-size: Metrics.font-2xl;"),
        Vec::<String>::new()
    );
}
