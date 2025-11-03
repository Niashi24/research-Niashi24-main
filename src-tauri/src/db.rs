use anyhow::Context;
use chrono::TimeDelta;
use sqlx::{migrate::MigrateDatabase, Sqlite, SqlitePool};
use tauri::{App, Manager};
use uuid::Uuid;

pub async fn connect_to_database(app: &App) -> anyhow::Result<SqlitePool> {
    let mut path = app.path().app_data_dir()?;

    std::fs::create_dir_all(path.clone()).with_context(|| format!("create_dir_all at {path:?}"))?;

    path.push("db.sqlite");

    Sqlite::create_database(&format!("sqlite:{}", path.to_str().unwrap())).await?;

    let db = SqlitePool::connect(path.to_str().unwrap()).await?;

    sqlx::migrate!("./migrations").run(&db).await?;

    Ok(db)
}

#[derive(sqlx::FromRow)]
pub struct TimerEntryRow {
    pub id: String,
    pub user_id: String,
    pub entry_type: String,
    pub start: Option<String>,
    pub end: Option<String>,
    pub duration: Option<i64>,
    pub work_time: Option<i32>,
    pub break_time: Option<i32>,
    pub earned_break_time: i64,
}

impl TimerEntryRow {
    pub async fn insert(
        &self,
        db: SqlitePool,
    ) -> Result<sqlx::sqlite::SqliteQueryResult, sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO timer_entries (
                id, user_id, entry_type, start, "end", duration, work_time, break_time, earned_break_time
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            "#,
        )
            .bind(&self.id)
            .bind(&self.user_id)
            .bind(&self.entry_type)
            .bind(&self.start)
            .bind(&self.end)
            .bind(&self.duration)
            .bind(&self.work_time)
            .bind(&self.break_time)
            .bind(&self.earned_break_time)
        .execute(&db)
        .await
    }
}

pub async fn total_break_time(db: SqlitePool, user_id: Uuid) -> anyhow::Result<TimeDelta> {
    let total_break_time = sqlx::query_scalar::<_, i64>(
        "SELECT SUM(earned_break_time) FROM timer_entries WHERE user_id=(?1)",
    )
    .bind(user_id.to_string())
    .fetch_optional(&db)
    .await
    .with_context(|| format!("getting total break time for user {:?}", user_id))?
    .unwrap_or(0);

    Ok(TimeDelta::milliseconds(total_break_time))
}
