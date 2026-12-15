//! Tải và phân tích feed/trang báo, quét trang (T1, T2), lọc HTML.

pub mod feed;
pub mod topic;

/// Lọc HTML lấy từ feed/trang trước khi hiển thị (AGENTS.md §3).
///
/// Bỏ `<script>`, `<style>`, thuộc tính sự kiện (`on*`), link `javascript:`;
/// giữ thẻ văn bản, ảnh và link an toàn.
#[must_use]
pub fn sanitize_html(raw: &str) -> String {
    ammonia::clean(raw)
}

#[cfg(test)]
mod tests {
    use super::sanitize_html;

    #[test]
    fn strips_scripts_handlers_and_js_links() {
        let out = sanitize_html(
            r#"<p onclick="x()">Tin <b>mới</b></p><script>alert(1)</script>
               <a href="javascript:alert(1)">bấm</a><img src="https://a.vn/x.jpg" onerror="x()">"#,
        );
        assert!(out.contains("<p>Tin <b>mới</b></p>"));
        assert!(out.contains(r#"<img src="https://a.vn/x.jpg">"#));
        assert!(!out.contains("script"));
        assert!(!out.contains("onclick"));
        assert!(!out.contains("onerror"));
        assert!(!out.contains("javascript:"));
    }
}
