//! Ảnh thu nhỏ của bài: tải ảnh gốc, cắt vừa khung 360×225, lưu JPEG trong thư mục cache.
//!
//! Tên file là băm của link ảnh, không lấy chữ nào từ mạng (chống path traversal, AGENTS.md §3).

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use image::imageops::FilterType;
use image::{ImageReader, Limits};
use news_core::feed::Fetcher;

pub const WIDTH: u32 = 360;
pub const HEIGHT: u32 = 225;

/// Ảnh gốc lớn hơn mức này thì bỏ (chặn ảnh "bom giải nén").
const MAX_SIDE: u32 = 8000;

/// FNV-1a 64 bit: ổn định giữa các bản Rust (khác `DefaultHasher`), đủ để đặt tên file.
fn fnv1a(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

pub fn path_for(dir: &Path, image_url: &str) -> PathBuf {
    dir.join(format!("{:016x}.jpg", fnv1a(image_url)))
}

/// Giải mã ảnh bất kỳ (jpeg/png/webp), cắt giữa cho vừa khung, mã hoá lại JPEG.
///
/// # Errors
/// Không phải ảnh, định dạng không hỗ trợ, hoặc ảnh quá lớn.
pub fn make(bytes: &[u8]) -> image::ImageResult<Vec<u8>> {
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    let mut reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    reader.limits(limits);
    let small = reader
        .decode()?
        .resize_to_fill(WIDTH, HEIGHT, FilterType::Triangle)
        .to_rgb8();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 80).encode_image(&small)?;
    Ok(out)
}

/// Làm ảnh thu nhỏ cho các link chưa có; trả số ảnh làm được. Lỗi từng ảnh thì bỏ qua (bài vẫn hiện,
/// không có ảnh). Ghi file tạm rồi đổi tên để không bao giờ để lại ảnh dở.
pub fn fill(fetcher: &Fetcher, dir: &Path, image_urls: &[String]) -> usize {
    if std::fs::create_dir_all(dir).is_err() {
        return 0;
    }
    let mut made = 0;
    for url in image_urls {
        let path = path_for(dir, url);
        if path.exists() {
            continue;
        }
        let Ok(jpeg) = fetcher
            .image(url)
            .map_err(|_| ())
            .and_then(|b| make(&b).map_err(|_| ()))
        else {
            continue;
        };
        let tmp = path.with_extension("tmp");
        if std::fs::write(&tmp, jpeg).is_ok() && std::fs::rename(&tmp, &path).is_ok() {
            made += 1;
        } else {
            let _ = std::fs::remove_file(&tmp);
        }
    }
    made
}

/// Xoá ảnh thu nhỏ cũ hơn `before` (đi cùng lịch dọn tin cũ). Trả số file đã xoá.
pub fn prune(dir: &Path, before: SystemTime) -> usize {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .filter(|e| {
            e.metadata()
                .and_then(|m| m.modified())
                .is_ok_and(|t| t < before)
        })
        .filter(|e| std::fs::remove_file(e.path()).is_ok())
        .count()
}

/// Đọc ảnh thu nhỏ đã lưu thành ảnh cho Slint.
pub fn load(path: &Path) -> Option<slint::Image> {
    let rgb = image::open(path).ok()?.to_rgb8();
    let buf = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::clone_from_slice(
        rgb.as_raw(),
        rgb.width(),
        rgb.height(),
    );
    Some(slint::Image::from_rgb8(buf))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumbnail_is_cropped_to_frame_and_named_by_hash() {
        let mut png = Vec::new();
        image::RgbImage::from_pixel(1200, 400, image::Rgb([200, 80, 40]))
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let jpeg = make(&png).unwrap();
        let back = image::load_from_memory(&jpeg).unwrap();
        assert_eq!((back.width(), back.height()), (WIDTH, HEIGHT));

        assert!(make(b"<html>not an image</html>").is_err());

        let dir = Path::new("thumbs");
        let a = path_for(dir, "https://a.vn/x.jpg?w=1");
        assert_eq!(a, path_for(dir, "https://a.vn/x.jpg?w=1"));
        assert_ne!(a, path_for(dir, "https://a.vn/x.jpg?w=2"));
        assert_eq!(a.parent(), Some(dir), "tên file không chứa thư mục từ link");
    }
}
