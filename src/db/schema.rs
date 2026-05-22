use anyhow::Result;
use sqlx::SqlitePool;

pub async fn init_db(pool: &SqlitePool) -> Result<()> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS remembers (
            id TEXT PRIMARY KEY,
            text TEXT NOT NULL,
            tags TEXT NOT NULL DEFAULT '[]',
            created_at TEXT NOT NULL,
            deleted_at TEXT
        )
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE VIRTUAL TABLE IF NOT EXISTS remembers_fts USING fts5(
            text,
            content='remembers',
            content_rowid='rowid'
        )
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TRIGGER IF NOT EXISTS remembers_ai AFTER INSERT ON remembers BEGIN
            INSERT INTO remembers_fts(rowid, text) VALUES (new.rowid, new.text);
        END
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TRIGGER IF NOT EXISTS remembers_ad AFTER DELETE ON remembers BEGIN
            DELETE FROM remembers_fts WHERE rowid = old.rowid;
        END
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE TRIGGER IF NOT EXISTS remembers_au AFTER UPDATE ON remembers BEGIN
            UPDATE remembers_fts SET text = new.text WHERE rowid = old.rowid;
        END
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE INDEX IF NOT EXISTS idx_remembers_deleted_at ON remembers(deleted_at)
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        CREATE INDEX IF NOT EXISTS idx_remembers_tags ON remembers(tags)
        "#,
    )
    .execute(pool)
    .await?;

    Ok(())
}
