use anyhow::Result;
use chrono::Utc;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::models::Remember;

pub struct PaginatedResult<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub offset: i64,
    pub limit: i64,
}

pub async fn create_pool(db_path: &str) -> Result<SqlitePool> {
    if let Some(parent) = std::path::Path::new(db_path).parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }

    let pool = SqlitePool::connect_with(
        sqlx::sqlite::SqliteConnectOptions::new()
            .filename(db_path)
            .create_if_missing(true)
            .busy_timeout(std::time::Duration::from_secs(5))
            .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal),
    )
    .await?;
    Ok(pool)
}

pub struct AddRememberParams {
    pub text: String,
    pub tags: Vec<String>,
}

pub async fn add_remember(pool: &SqlitePool, params: AddRememberParams) -> Result<Remember> {
    if params.text.trim().is_empty() {
        anyhow::bail!("Text cannot be empty");
    }

    let id = Uuid::new_v4();
    let now = Utc::now();
    let tags_json = serde_json::to_string(&params.tags)?;

    sqlx::query(
        r#"
        INSERT INTO remembers (id, text, tags, created_at)
        VALUES ($1, $2, $3, $4)
        "#,
    )
    .bind(id.to_string())
    .bind(&params.text)
    .bind(&tags_json)
    .bind(now.to_rfc3339())
    .execute(pool)
    .await?;

    tracing::info!(id = %id, tags = ?params.tags, "Added remember");

    get_remember_by_id(pool, id.to_string()).await
}

pub struct ListRemembersParams {
    pub offset: i64,
    pub limit: i64,
    pub tag: Option<String>,
}

pub async fn list_remembers(
    pool: &SqlitePool,
    params: ListRemembersParams,
) -> Result<PaginatedResult<Remember>> {
    let (total_query, total_args) = if let Some(ref tag) = params.tag {
        let tag_json = format!("%{}%", tag);
        (
            "SELECT COUNT(*) FROM remembers WHERE deleted_at IS NULL AND tags LIKE ?".to_string(),
            vec![tag_json],
        )
    } else {
        (
            "SELECT COUNT(*) FROM remembers WHERE deleted_at IS NULL".to_string(),
            vec![],
        )
    };

    let total_row = if !total_args.is_empty() {
        sqlx::query_as(&total_query)
            .bind(&total_args[0])
            .fetch_one(pool)
            .await?
    } else {
        sqlx::query_as(&total_query).fetch_one(pool).await?
    };
    let total: (i64,) = total_row;

    let (query, bind_tag) = if let Some(ref tag) = params.tag {
        let tag_json = format!("%{}%", tag);
        (
            r#"
            SELECT id, text, tags, created_at, deleted_at
            FROM remembers
            WHERE deleted_at IS NULL AND tags LIKE ?
            ORDER BY created_at DESC
            LIMIT ? OFFSET ?
            "#
            .to_string(),
            Some(tag_json),
        )
    } else {
        (
            r#"
            SELECT id, text, tags, created_at, deleted_at
            FROM remembers
            WHERE deleted_at IS NULL
            ORDER BY created_at DESC
            LIMIT ? OFFSET ?
            "#
            .to_string(),
            None,
        )
    };

    let rows = if let Some(ref t) = bind_tag {
        sqlx::query(&query)
            .bind(t)
            .bind(params.limit)
            .bind(params.offset)
            .fetch_all(pool)
            .await?
    } else {
        sqlx::query(&query)
            .bind(params.limit)
            .bind(params.offset)
            .fetch_all(pool)
            .await?
    };

    tracing::debug!(
        total = total.0,
        offset = params.offset,
        limit = params.limit,
        tag = ?params.tag,
        "Listed remembers"
    );

    Ok(PaginatedResult {
        items: rows_to_remembers(rows)?,
        total: total.0,
        offset: params.offset,
        limit: params.limit,
    })
}

pub async fn soft_delete_remember(pool: &SqlitePool, id: String) -> Result<String> {
    Uuid::parse_str(&id)?;

    let existing = get_remember_by_id(pool, id.clone()).await?;
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        r#"
        UPDATE remembers
        SET deleted_at = $1
        WHERE id = $2
        "#,
    )
    .bind(&now)
    .bind(&id)
    .execute(pool)
    .await?;

    tracing::info!(id = %id, text = %existing.text, "Soft deleted remember");

    Ok(existing.text)
}

pub async fn purge_remember(pool: &SqlitePool, id: String) -> Result<String> {
    Uuid::parse_str(&id)?;

    let existing = get_remember_by_id_all(pool, id.clone()).await?;

    sqlx::query("DELETE FROM remembers WHERE id = ?")
        .bind(&id)
        .execute(pool)
        .await?;

    tracing::info!(id = %id, text = %existing.text, "Purged remember");

    Ok(existing.text)
}

pub async fn restore_remember(pool: &SqlitePool, id: String) -> Result<Remember> {
    Uuid::parse_str(&id)?;

    sqlx::query(
        r#"
        UPDATE remembers
        SET deleted_at = NULL
        WHERE id = $1
        "#,
    )
    .bind(&id)
    .execute(pool)
    .await?;

    tracing::info!(id = %id, "Restored remember");

    get_remember_by_id_all(pool, id).await
}

pub struct SearchRemembersParams {
    pub query: String,
    pub offset: i64,
    pub limit: i64,
    pub tag: Option<String>,
}

pub async fn search_remembers(
    pool: &SqlitePool,
    params: SearchRemembersParams,
) -> Result<PaginatedResult<Remember>> {
    let has_query = !params.query.trim().is_empty();

    if has_query {
        search_remembers_fts(pool, &params).await
    } else {
        search_remembers_by_tag_only(pool, &params).await
    }
}

async fn search_remembers_fts(
    pool: &SqlitePool,
    params: &SearchRemembersParams,
) -> Result<PaginatedResult<Remember>> {
    let escaped = escape_fts5(&params.query);

    let (count_query, count_bindings) = if let Some(ref tag) = params.tag {
        let tag_json = format!("%{}%", tag);
        (
            r#"
            SELECT COUNT(*)
            FROM remembers r
            INNER JOIN remembers_fts f ON r.rowid = f.rowid
            WHERE remembers_fts MATCH ? AND r.deleted_at IS NULL AND r.tags LIKE ?
            "#
            .to_string(),
            vec![escaped.clone(), tag_json],
        )
    } else {
        (
            r#"
            SELECT COUNT(*)
            FROM remembers r
            INNER JOIN remembers_fts f ON r.rowid = f.rowid
            WHERE remembers_fts MATCH ? AND r.deleted_at IS NULL
            "#
            .to_string(),
            vec![escaped.clone()],
        )
    };

    let total: (i64,) = if count_bindings.len() == 2 {
        sqlx::query_as(&count_query)
            .bind(&count_bindings[0])
            .bind(&count_bindings[1])
            .fetch_one(pool)
            .await?
    } else {
        sqlx::query_as(&count_query)
            .bind(&count_bindings[0])
            .fetch_one(pool)
            .await?
    };

    let (data_query, data_bindings) = if let Some(ref tag) = params.tag {
        let tag_json = format!("%{}%", tag);
        (
            r#"
            SELECT r.id, r.text, r.tags, r.created_at, r.deleted_at
            FROM remembers r
            INNER JOIN remembers_fts f ON r.rowid = f.rowid
            WHERE remembers_fts MATCH ? AND r.deleted_at IS NULL AND r.tags LIKE ?
            ORDER BY rank
            LIMIT ? OFFSET ?
            "#
            .to_string(),
            vec![escaped, tag_json],
        )
    } else {
        (
            r#"
            SELECT r.id, r.text, r.tags, r.created_at, r.deleted_at
            FROM remembers r
            INNER JOIN remembers_fts f ON r.rowid = f.rowid
            WHERE remembers_fts MATCH ? AND r.deleted_at IS NULL
            ORDER BY rank
            LIMIT ? OFFSET ?
            "#
            .to_string(),
            vec![escaped],
        )
    };

    let rows = if data_bindings.len() == 2 {
        sqlx::query(&data_query)
            .bind(&data_bindings[0])
            .bind(&data_bindings[1])
            .bind(params.limit)
            .bind(params.offset)
            .fetch_all(pool)
            .await?
    } else {
        sqlx::query(&data_query)
            .bind(&data_bindings[0])
            .bind(params.limit)
            .bind(params.offset)
            .fetch_all(pool)
            .await?
    };

    Ok(PaginatedResult {
        items: rows_to_remembers(rows)?,
        total: total.0,
        offset: params.offset,
        limit: params.limit,
    })
}

async fn search_remembers_by_tag_only(
    pool: &SqlitePool,
    params: &SearchRemembersParams,
) -> Result<PaginatedResult<Remember>> {
    if let Some(ref tag) = params.tag {
        let tag_json = format!("%{}%", tag);

        let total: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM remembers WHERE deleted_at IS NULL AND tags LIKE ?",
        )
        .bind(&tag_json)
        .fetch_one(pool)
        .await?;

        let rows = sqlx::query(
            r#"
            SELECT id, text, tags, created_at, deleted_at
            FROM remembers
            WHERE deleted_at IS NULL AND tags LIKE ?
            ORDER BY created_at DESC
            LIMIT ? OFFSET ?
            "#,
        )
        .bind(&tag_json)
        .bind(params.limit)
        .bind(params.offset)
        .fetch_all(pool)
        .await?;

        Ok(PaginatedResult {
            items: rows_to_remembers(rows)?,
            total: total.0,
            offset: params.offset,
            limit: params.limit,
        })
    } else {
        Ok(PaginatedResult {
            items: vec![],
            total: 0,
            offset: params.offset,
            limit: params.limit,
        })
    }
}

fn escape_fts5(query: &str) -> String {
    query
        .split_whitespace()
        .map(|token| {
            let escaped = token.replace('"', "\"\"");
            format!("\"{}\"", escaped)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub async fn get_remember(pool: &SqlitePool, id: String) -> Result<Remember> {
    tracing::debug!(id = %id, "Getting remember");
    get_remember_by_id(pool, id).await
}

pub struct UpdateRememberParams {
    pub id: String,
    pub text: Option<String>,
    pub tags: Option<Vec<String>>,
}

pub async fn update_remember(pool: &SqlitePool, params: UpdateRememberParams) -> Result<Remember> {
    let existing = get_remember_by_id(pool, params.id.clone()).await?;

    let text = params.text.unwrap_or(existing.text);
    if text.trim().is_empty() {
        anyhow::bail!("Text cannot be empty");
    }

    let tags = params.tags.unwrap_or(existing.tags);
    let tags_json = serde_json::to_string(&tags)?;

    sqlx::query(
        r#"
        UPDATE remembers
        SET text = $1, tags = $2
        WHERE id = $3
        "#,
    )
    .bind(&text)
    .bind(&tags_json)
    .bind(&params.id)
    .execute(pool)
    .await?;

    tracing::info!(id = %params.id, tags = ?tags, "Updated remember");

    get_remember_by_id(pool, params.id).await
}

async fn get_remember_by_id(pool: &SqlitePool, id: String) -> Result<Remember> {
    let row = sqlx::query(
        r#"
        SELECT id, text, tags, created_at, deleted_at
        FROM remembers
        WHERE id = $1 AND deleted_at IS NULL
        "#,
    )
    .bind(&id)
    .fetch_one(pool)
    .await?;

    row_to_remember(row)
}

async fn get_remember_by_id_all(pool: &SqlitePool, id: String) -> Result<Remember> {
    let row = sqlx::query(
        r#"
        SELECT id, text, tags, created_at, deleted_at
        FROM remembers
        WHERE id = $1
        "#,
    )
    .bind(&id)
    .fetch_one(pool)
    .await?;

    row_to_remember(row)
}

fn row_to_remember(row: sqlx::sqlite::SqliteRow) -> Result<Remember> {
    let id: String = row.try_get("id")?;
    let text: String = row.try_get("text")?;
    let tags_json: String = row.try_get("tags")?;
    let created_at: String = row.try_get("created_at")?;
    let deleted_at: Option<String> = row.try_get("deleted_at")?;

    let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();

    Ok(Remember {
        id: Uuid::parse_str(&id)?,
        text,
        tags,
        created_at: chrono::DateTime::parse_from_rfc3339(&created_at)
            .map(|dt| dt.with_timezone(&Utc))?,
        deleted_at: deleted_at
            .map(|d| chrono::DateTime::parse_from_rfc3339(&d).map(|dt| dt.with_timezone(&Utc)))
            .transpose()?,
    })
}

fn rows_to_remembers(rows: Vec<sqlx::sqlite::SqliteRow>) -> Result<Vec<Remember>> {
    rows.into_iter().map(row_to_remember).collect()
}
