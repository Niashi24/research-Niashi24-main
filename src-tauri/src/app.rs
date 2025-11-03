use std::sync::Mutex;

use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{Executor, FromRow, Row, SqlitePool};
use tauri::{App, Manager, State};
use uuid::Uuid;

use crate::{
    db::{TimerEntryRow, total_break_time},
    timer::{BreakEntry, TimerEntry, TimerEntryType, WorkBreakRatio, WorkEntry},
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            init_app(app)?;

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            work_button,
            pause_button,
            break_button,
            total_break_time_ms,
            running_time_ms,
            all_timer_entries_for_user,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppState {
    user_id: Uuid,
    work_time_ratio: WorkBreakRatio,
    timer_state: TimerState,
}

impl AppState {
    pub fn pending_break_time(&self) -> TimeDelta {
        match &self.timer_state {
            TimerState::Paused => TimeDelta::zero(),
            TimerState::Playing { kind: TimerKind::Break, start_timestamp } => {
                let elapsed = Utc::now().signed_duration_since(start_timestamp);
                -elapsed
            }
            TimerState::Playing { kind: TimerKind::Work, start_timestamp } => {
                let elapsed = Utc::now().signed_duration_since(start_timestamp);
                elapsed
                    .checked_mul(self.work_time_ratio.break_time()).unwrap()
                    .checked_div(self.work_time_ratio.work_time()).unwrap()
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum TimerState {
    Paused,
    Playing {
        kind: TimerKind,
        start_timestamp: DateTime<Utc>,
    },
}

impl TimerState {
    pub fn running_time(&self) -> TimeDelta {
        match self {
            Self::Paused => TimeDelta::zero(),
            Self::Playing { kind: _kind, start_timestamp } => Utc::now().signed_duration_since(start_timestamp),
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum TimerKind {
    Work,
    Break,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            user_id: Uuid::new_v4(),
            timer_state: TimerState::Paused,
            work_time_ratio: WorkBreakRatio::new(2, 1).unwrap(),
        }
    }
}

fn init_app(app: &mut App) -> anyhow::Result<()> {
    tauri::async_runtime::block_on(async move {
        let db = crate::db::connect_to_database(app).await?;
        let app_state = create_app_state(&db).await?;
        dbg!(&app_state);
        app.manage(std::sync::Mutex::new(app_state));
        app.manage(db);
        anyhow::Result::<_>::Ok(())
    })?;

    Ok(())
}

async fn create_app_state(db: &SqlitePool) -> anyhow::Result<AppState> {
    match db.fetch_one("SELECT state_json FROM appstate").await {
        Ok(row) => {
            let json: &str = row.try_get::<&str, _>("state_json")?;
            match serde_json::from_str::<AppState>(json) {
                Ok(app_state) => Ok(app_state),
                Err(e) => {
                    println!("error deserializing AppState json: {e}");
                    println!("json: {json}");

                    let app_state = AppState::default();

                    let json = serde_json::to_string(&app_state)?;

                    sqlx::query("INSERT INTO appstate (state_json) VALUES (?1)")
                        .bind(json)
                        .execute(db)
                        .await?;

                    Ok(app_state)
                }
            }
        }
        Err(sqlx::Error::RowNotFound) => {
            let app_state = AppState::default();

            let json = serde_json::to_string(&app_state)?;

            sqlx::query("INSERT INTO appstate (state_json) VALUES (?1)")
                .bind(json)
                .execute(db)
                .await?;

            Ok(app_state)
        }
        Err(e) => Err(e.into()),
    }
}

#[tauri::command]
async fn work_button(
    app_state: tauri::State<'_, Mutex<AppState>>,
    db: State<'_, SqlitePool>,
) -> Result<(), String> {
    let state = { app_state.lock().unwrap().timer_state.clone() };

    match state {
        TimerState::Playing {
            kind: TimerKind::Work,
            ..
        } => {}
        TimerState::Paused => {
            app_state.lock().unwrap().timer_state = TimerState::Playing {
                kind: TimerKind::Work,
                start_timestamp: Utc::now(),
            }
        }
        TimerState::Playing {
            kind: TimerKind::Break,
            start_timestamp,
        } => {
            let now = Utc::now();
            let user_id = { app_state.lock().unwrap().user_id.clone() };

            let entry = TimerEntry {
                user_id,
                entry_type: TimerEntryType::Break(BreakEntry {
                    start: start_timestamp,
                    end: now,
                }),
            };

            dbg!(&entry);

            let err = entry.insert((*db).clone()).await;
            err.map_err(|e| e.to_string())?;

            app_state.lock().unwrap().timer_state = TimerState::Playing {
                kind: TimerKind::Work,
                start_timestamp: now,
            }
        }
    }

    Ok(())
}

#[tauri::command]
async fn pause_button(
    app_state: tauri::State<'_, Mutex<AppState>>,
    db: State<'_, SqlitePool>,
) -> Result<(), String> {
    let state = { app_state.lock().unwrap().clone() };

    match state.timer_state {
        TimerState::Paused => Ok(()),
        TimerState::Playing {
            kind,
            start_timestamp,
        } => {
            let now = Utc::now();
            let entry_type = match kind {
                TimerKind::Break => TimerEntryType::Break(BreakEntry {
                    start: start_timestamp,
                    end: now,
                }),
                TimerKind::Work => TimerEntryType::Work(WorkEntry {
                    start: start_timestamp,
                    end: now,
                    ratio: state.work_time_ratio,
                }),
            };

            let entry = TimerEntry {
                user_id: state.user_id,
                entry_type,
            };
            dbg!(&entry);

            entry
                .insert((*db).clone())
                .await
                .map_err(|e| e.to_string())?;

            app_state.lock().unwrap().timer_state = TimerState::Paused;

            Ok(())
        }
    }
}

#[tauri::command]
async fn break_button(
    app_state: tauri::State<'_, Mutex<AppState>>,
    db: State<'_, SqlitePool>,
) -> Result<(), String> {
    let state = { app_state.lock().unwrap().clone() };

    match state.timer_state {
        TimerState::Paused => {
            app_state.lock().unwrap().timer_state = TimerState::Playing {
                kind: TimerKind::Break,
                start_timestamp: Utc::now(),
            };

            Ok(())
        }
        TimerState::Playing {
            kind: TimerKind::Break,
            ..
        } => Ok(()),
        // work -> break
        TimerState::Playing {
            kind: TimerKind::Work,
            start_timestamp,
        } => {
            let now = Utc::now();

            let entry = TimerEntry {
                user_id: state.user_id,
                entry_type: TimerEntryType::Work(WorkEntry {
                    start: start_timestamp,
                    end: now,
                    ratio: state.work_time_ratio,
                }),
            };
            dbg!(&entry);

            entry
                .insert((*db).clone())
                .await
                .map_err(|e| e.to_string())?;

            app_state.lock().unwrap().timer_state = TimerState::Playing {
                kind: TimerKind::Break,
                start_timestamp: now,
            };

            Ok(())
        }
    }
}

#[tauri::command]
async fn total_break_time_ms(
    app_state: tauri::State<'_, Mutex<AppState>>,
    db: State<'_, SqlitePool>,
) -> Result<i64, String> {
    let user_id = app_state.lock().unwrap().user_id.clone();

    let saved_break_time = total_break_time((*db).clone(), user_id)
        .await
        .map_err(|e| e.to_string())?;

    let pending_time = app_state.lock().unwrap().pending_break_time();

    let total_break_time = pending_time + saved_break_time;

    Ok(total_break_time.num_milliseconds())
}

#[tauri::command]
fn running_time_ms(app_state: State<'_, Mutex<AppState>>) -> i64 {
    app_state.lock().unwrap().timer_state.running_time().num_milliseconds()
}

#[tauri::command]
async fn all_timer_entries_for_user(app_state: State<'_, Mutex<AppState>>, db: State<'_, SqlitePool>) -> Result<Vec<TimerEntry>, String> {
    let user_id = app_state.lock().unwrap().user_id.to_string();
    let entries = sqlx::query("SELECT * FROM timer_entries WHERE user_id=(?1)")
        .bind(user_id)
        .fetch_all(&*db).await
        .map_err(|s| s.to_string())?
        .into_iter()
        .map(|s| TimerEntryRow::from_row(&s).unwrap())
        .map(|s| TimerEntry::try_from_row(s).unwrap())
        .collect();


    Ok(entries)
}
