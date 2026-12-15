//! SQLite (rusqlite, WAL) và migration dùng chung cho `app` và `player`.
//!
//! Thời gian lưu dạng giây Unix (`i64`). Chủ đề khu/bài lưu dạng chuỗi do `app` đặt,
//! để crate này không phụ thuộc `news-core`.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};

pub use rusqlite::Error;
pub type Result<T> = rusqlite::Result<T>;

/// Mỗi phần tử là một migration; chỉ thêm vào cuối, không sửa bản đã phát hành.
const MIGRATIONS: &[&str] = &[
    // 1: nguồn, bài, bố cục trang/khu, cài đặt (P1-01).
    "CREATE TABLE sources (
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL,
        url TEXT NOT NULL UNIQUE,
        added_at INTEGER NOT NULL
    );
    CREATE TABLE articles (
        id INTEGER PRIMARY KEY,
        source_id INTEGER REFERENCES sources(id) ON DELETE SET NULL,
        title TEXT NOT NULL,
        summary TEXT,
        link TEXT NOT NULL UNIQUE,
        image TEXT,
        topic TEXT,
        published_at INTEGER,
        fetched_at INTEGER NOT NULL,
        saved INTEGER NOT NULL DEFAULT 0
    );
    CREATE INDEX articles_fetched_at ON articles(fetched_at);
    CREATE TABLE pages (
        id INTEGER PRIMARY KEY,
        position INTEGER NOT NULL,
        title TEXT NOT NULL
    );
    CREATE TABLE panels (
        id INTEGER PRIMARY KEY,
        page_id INTEGER NOT NULL REFERENCES pages(id) ON DELETE CASCADE,
        position INTEGER NOT NULL,
        title TEXT NOT NULL,
        topic TEXT NOT NULL,
        x INTEGER NOT NULL,
        y INTEGER NOT NULL,
        w INTEGER NOT NULL,
        h INTEGER NOT NULL
    );
    CREATE TABLE settings (
        key TEXT PRIMARY KEY,
        value TEXT NOT NULL
    );",
    // 2: lỗi lần tải gần nhất của từng nguồn; bỏ bài mẫu `newsic:mau/*` của bản P1-01 (P1-02).
    "ALTER TABLE sources ADD COLUMN last_error TEXT;
    DELETE FROM articles WHERE link LIKE 'newsic:mau/%';",
    // 3: ETag / Last-Modified của feed để tải có điều kiện (P1-03).
    "ALTER TABLE sources ADD COLUMN etag TEXT;
    ALTER TABLE sources ADD COLUMN last_modified TEXT;",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub id: i64,
    pub name: String,
    pub url: String,
    /// Lỗi lần tải gần nhất; `None` nếu tải được hoặc chưa tải.
    pub last_error: Option<String>,
    /// Dấu phiên bản máy chủ trả ở lần tải được gần nhất (gửi lại để nhận 304).
    pub etag: Option<String>,
    pub last_modified: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredPanel {
    pub title: String,
    pub topic: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredPage {
    pub title: String,
    pub panels: Vec<StoredPanel>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Article {
    pub source_id: Option<i64>,
    pub title: String,
    pub summary: Option<String>,
    pub link: String,
    pub image: Option<String>,
    pub topic: Option<String>,
    pub published_at: Option<i64>,
    pub fetched_at: i64,
}

pub struct Db {
    conn: Connection,
}

impl Db {
    /// Mở (tạo nếu chưa có) file CSDL, bật WAL và chạy migration còn thiếu.
    ///
    /// # Errors
    /// Không mở được file, hoặc migration lỗi.
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        Self::init(conn)
    }

    /// CSDL trong bộ nhớ, cho test.
    ///
    /// # Errors
    /// Migration lỗi.
    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(mut conn: Connection) -> Result<Self> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.busy_timeout(std::time::Duration::from_secs(5))?;
        let version: u32 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if version == 0 {
            // Phải đặt trước khi tạo bảng; cho phép `compact` trả lại dung lượng sau khi dọn.
            conn.pragma_update(None, "auto_vacuum", "INCREMENTAL")?;
        }
        for (n, sql) in (1u32..).zip(MIGRATIONS).filter(|(n, _)| *n > version) {
            let tx = conn.transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", n)?;
            tx.commit()?;
        }
        Ok(Self { conn })
    }

    // ---- nguồn tin ----

    /// # Errors
    /// Lỗi SQLite.
    pub fn sources(&self) -> Result<Vec<Source>> {
        let mut st = self.conn.prepare(
            "SELECT id, name, url, last_error, etag, last_modified FROM sources ORDER BY id",
        )?;
        st.query_map([], |r| {
            Ok(Source {
                id: r.get(0)?,
                name: r.get(1)?,
                url: r.get(2)?,
                last_error: r.get(3)?,
                etag: r.get(4)?,
                last_modified: r.get(5)?,
            })
        })?
        .collect()
    }

    /// Thêm nguồn; trả `false` nếu URL đã có.
    ///
    /// # Errors
    /// Lỗi SQLite.
    pub fn add_source(&self, name: &str, url: &str, now: i64) -> Result<bool> {
        let n = self.conn.execute(
            "INSERT OR IGNORE INTO sources (name, url, added_at) VALUES (?1, ?2, ?3)",
            params![name, url, now],
        )?;
        Ok(n == 1)
    }

    /// Lưu `ETag` / `Last-Modified` sau khi tải được feed mới.
    ///
    /// # Errors
    /// Lỗi SQLite.
    pub fn set_source_validators(
        &self,
        id: i64,
        etag: Option<&str>,
        last_modified: Option<&str>,
    ) -> Result<()> {
        self.conn.execute(
            "UPDATE sources SET etag = ?2, last_modified = ?3 WHERE id = ?1",
            params![id, etag, last_modified],
        )?;
        Ok(())
    }

    /// Ghi kết quả lần tải gần nhất (`None` = tải được).
    ///
    /// # Errors
    /// Lỗi SQLite.
    pub fn set_source_error(&self, id: i64, error: Option<&str>) -> Result<()> {
        self.conn.execute(
            "UPDATE sources SET last_error = ?2 WHERE id = ?1",
            params![id, error],
        )?;
        Ok(())
    }

    /// # Errors
    /// Lỗi SQLite.
    pub fn remove_source(&self, id: i64) -> Result<()> {
        self.conn
            .execute("DELETE FROM sources WHERE id = ?1", [id])?;
        Ok(())
    }

    // ---- bố cục ----

    /// # Errors
    /// Lỗi SQLite.
    pub fn layout(&self) -> Result<Vec<StoredPage>> {
        let mut pages = self
            .conn
            .prepare("SELECT id, title FROM pages ORDER BY position")?;
        let mut panels = self.conn.prepare(
            "SELECT title, topic, x, y, w, h FROM panels WHERE page_id = ?1 ORDER BY position",
        )?;
        let rows: Vec<(i64, String)> = pages
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<_>>()?;
        rows.into_iter()
            .map(|(id, title)| {
                let panels = panels
                    .query_map([id], |r| {
                        Ok(StoredPanel {
                            title: r.get(0)?,
                            topic: r.get(1)?,
                            x: r.get(2)?,
                            y: r.get(3)?,
                            w: r.get(4)?,
                            h: r.get(5)?,
                        })
                    })?
                    .collect::<Result<_>>()?;
                Ok(StoredPage { title, panels })
            })
            .collect()
    }

    /// Ghi đè toàn bộ bố cục trong một giao dịch.
    ///
    /// # Errors
    /// Lỗi SQLite; khi lỗi, bố cục cũ giữ nguyên.
    pub fn save_layout(&mut self, pages: &[StoredPage]) -> Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM pages", [])?;
        for (pi, page) in (0i64..).zip(pages) {
            tx.execute(
                "INSERT INTO pages (position, title) VALUES (?1, ?2)",
                params![pi, page.title],
            )?;
            let page_id = tx.last_insert_rowid();
            for (i, p) in (0i64..).zip(&page.panels) {
                tx.execute(
                    "INSERT INTO panels (page_id, position, title, topic, x, y, w, h)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![page_id, i, p.title, p.topic, p.x, p.y, p.w, p.h],
                )?;
            }
        }
        tx.commit()
    }

    // ---- cài đặt ----

    /// # Errors
    /// Lỗi SQLite.
    pub fn setting(&self, key: &str) -> Result<Option<String>> {
        self.conn
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| {
                r.get(0)
            })
            .optional()
    }

    /// # Errors
    /// Lỗi SQLite.
    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            [key, value],
        )?;
        Ok(())
    }

    // ---- bài ----

    /// Lưu nhiều bài trong một giao dịch; trả số bài mới. Bài trùng link bị bỏ qua (giữ trạng thái đã lưu).
    ///
    /// # Errors
    /// Lỗi SQLite; khi lỗi không bài nào được lưu.
    pub fn insert_articles(&mut self, articles: &[Article]) -> Result<usize> {
        let tx = self.conn.transaction()?;
        let mut added = 0;
        {
            let mut st = tx.prepare(
                "INSERT OR IGNORE INTO articles
                 (source_id, title, summary, link, image, topic, published_at, fetched_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?;
            for a in articles {
                added += st.execute(params![
                    a.source_id,
                    a.title,
                    a.summary,
                    a.link,
                    a.image,
                    a.topic,
                    a.published_at,
                    a.fetched_at
                ])?;
            }
        }
        tx.commit()?;
        Ok(added)
    }

    /// Bài mới nhất trước (theo ngày đăng, không có thì ngày tải).
    ///
    /// # Errors
    /// Lỗi SQLite.
    pub fn articles(&self, limit: u32) -> Result<Vec<Article>> {
        let mut st = self.conn.prepare(
            "SELECT source_id, title, summary, link, image, topic, published_at, fetched_at FROM articles
             ORDER BY COALESCE(published_at, fetched_at) DESC, id DESC LIMIT ?1",
        )?;
        st.query_map([limit], |r| {
            Ok(Article {
                source_id: r.get(0)?,
                title: r.get(1)?,
                summary: r.get(2)?,
                link: r.get(3)?,
                image: r.get(4)?,
                topic: r.get(5)?,
                published_at: r.get(6)?,
                fetched_at: r.get(7)?,
            })
        })?
        .collect()
    }

    /// Xoá bài tải trước `before` (giây Unix), trừ bài đã lưu (T7). Trả số bài đã xoá.
    ///
    /// # Errors
    /// Lỗi SQLite.
    pub fn purge_articles(&self, before: i64) -> Result<usize> {
        self.conn.execute(
            "DELETE FROM articles WHERE saved = 0 AND fetched_at < ?1",
            [before],
        )
    }

    /// Thu hồi chỗ trống sau khi dọn (WAL checkpoint + VACUUM nhẹ).
    ///
    /// # Errors
    /// Lỗi SQLite.
    pub fn compact(&self) -> Result<()> {
        self.conn
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE); PRAGMA incremental_vacuum;")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn article(link: &str, fetched_at: i64) -> Article {
        Article {
            source_id: None,
            title: format!("Bài {link}"),
            summary: None,
            link: link.into(),
            image: None,
            topic: Some("Kinh tế".into()),
            published_at: None,
            fetched_at,
        }
    }

    #[test]
    fn migration_runs_once_and_file_reopens() {
        let dir = std::env::temp_dir().join(format!("newsic-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("t.db");
        let _ = std::fs::remove_file(&path);
        {
            let db = Db::open(&path).unwrap();
            db.set_setting("k", "v").unwrap();
        }
        let db = Db::open(&path).unwrap();
        assert_eq!(db.setting("k").unwrap().as_deref(), Some("v"));
        let v: u32 = db
            .conn
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .unwrap();
        assert_eq!(v as usize, MIGRATIONS.len());
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sources_are_unique_by_url() {
        let db = Db::open_in_memory().unwrap();
        assert!(db.add_source("A", "https://a.vn/rss", 1).unwrap());
        assert!(!db.add_source("A2", "https://a.vn/rss", 2).unwrap());
        let s = db.sources().unwrap();
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].last_error, None);
        db.set_source_validators(s[0].id, Some("\"v1\""), None)
            .unwrap();
        assert_eq!(db.sources().unwrap()[0].etag.as_deref(), Some("\"v1\""));
        db.set_source_error(s[0].id, Some("Máy chủ trả mã 404"))
            .unwrap();
        assert_eq!(
            db.sources().unwrap()[0].last_error.as_deref(),
            Some("Máy chủ trả mã 404")
        );
        db.remove_source(s[0].id).unwrap();
        assert_eq!(db.sources().unwrap(), []);
    }

    #[test]
    fn layout_round_trips_and_replaces() {
        let mut db = Db::open_in_memory().unwrap();
        assert_eq!(db.layout().unwrap(), []);
        let panel = |t: &str, x| StoredPanel {
            title: t.into(),
            topic: "Khác".into(),
            x,
            y: 0,
            w: 6,
            h: 2,
        };
        let pages = vec![
            StoredPage {
                title: "1".into(),
                panels: vec![panel("a", 0), panel("b", 6)],
            },
            StoredPage {
                title: "2".into(),
                panels: vec![],
            },
        ];
        db.save_layout(&pages).unwrap();
        assert_eq!(db.layout().unwrap(), pages);
        db.save_layout(&pages[1..]).unwrap();
        assert_eq!(db.layout().unwrap(), pages[1..]);
        let n: i64 = db
            .conn
            .query_row("SELECT COUNT(*) FROM panels", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 0, "khu của trang cũ bị xoá theo");
    }

    #[test]
    fn purge_keeps_recent_and_saved() {
        let mut db = Db::open_in_memory().unwrap();
        let batch = [
            article("old", 100),
            article("saved", 100),
            article("new", 500),
            article("new", 600),
        ];
        assert_eq!(
            db.insert_articles(&batch).unwrap(),
            3,
            "bài trùng link bị bỏ"
        );
        db.conn
            .execute("UPDATE articles SET saved = 1 WHERE link = 'saved'", [])
            .unwrap();
        assert_eq!(db.purge_articles(200).unwrap(), 1);
        let left: Vec<String> = db
            .articles(10)
            .unwrap()
            .into_iter()
            .map(|a| a.link)
            .collect();
        assert_eq!(left, ["new", "saved"]);
        db.compact().unwrap();
    }
}
