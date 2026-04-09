use std::collections::HashSet;

use chrono::{DateTime, Utc};
use rusqlite::params;

#[derive(Clone, Debug)]
pub struct Post {
    pub id: i64,
    pub author: String,
    pub content: String,
    pub timestamp: DateTime<Utc>,
}

pub struct SharedState {
    db: rusqlite::Connection,
    online_users: HashSet<String>,
}

impl SharedState {
    pub fn new(db_path: &str) -> anyhow::Result<Self> {
        let db = rusqlite::Connection::open(db_path)?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS posts (
                id        INTEGER PRIMARY KEY AUTOINCREMENT,
                author    TEXT NOT NULL,
                content   TEXT NOT NULL,
                timestamp TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_posts_timestamp ON posts(timestamp DESC);",
        )?;
        Ok(Self {
            db,
            online_users: HashSet::new(),
        })
    }

    pub fn add_post(&mut self, author: &str, content: &str) -> anyhow::Result<Post> {
        let now = Utc::now();
        let ts = now.to_rfc3339();
        self.db.execute(
            "INSERT INTO posts (author, content, timestamp) VALUES (?1, ?2, ?3)",
            params![author, content, ts],
        )?;
        let id = self.db.last_insert_rowid();
        Ok(Post {
            id,
            author: author.to_string(),
            content: content.to_string(),
            timestamp: now,
        })
    }

    pub fn get_posts(&self, limit: usize) -> anyhow::Result<Vec<Post>> {
        let mut stmt = self
            .db
            .prepare("SELECT id, author, content, timestamp FROM posts ORDER BY timestamp DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            let ts_str: String = row.get(3)?;
            let timestamp = DateTime::parse_from_rfc3339(&ts_str)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now());
            Ok(Post {
                id: row.get(0)?,
                author: row.get(1)?,
                content: row.get(2)?,
                timestamp,
            })
        })?;
        let mut posts = Vec::new();
        for row in rows {
            posts.push(row?);
        }
        Ok(posts)
    }

    pub fn user_joined(&mut self, username: &str) {
        self.online_users.insert(username.to_string());
    }

    pub fn user_left(&mut self, username: &str) {
        self.online_users.remove(username);
    }

    pub fn online_user_list(&self) -> Vec<String> {
        let mut users: Vec<String> = self.online_users.iter().cloned().collect();
        users.sort();
        users
    }
}
