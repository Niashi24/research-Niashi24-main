use anyhow::Context;
use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::db::TimerEntryRow;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimerEntry {
    pub user_id: Uuid,
    pub entry_type: TimerEntryType,
}

impl TimerEntry {
    fn to_row(self) -> TimerEntryRow {
        self.entry_type.to_row(self.user_id)
    }

    pub async fn insert(self, db: SqlitePool) -> anyhow::Result<()> {
        let row: TimerEntryRow = self.to_row();
        let result = row.insert(db).await?;
        dbg!(result);

        Ok(())
    }

    pub fn try_from_row(row: TimerEntryRow) -> anyhow::Result<Self> {
        let user_id: Uuid = row.user_id.parse()?;

        let entry_type = match row.entry_type.as_str() {
            "work" => {
                let entry = WorkEntry::try_from_row(row)?;

                TimerEntryType::Work(entry)
            },
            "break" => {
                let entry = BreakEntry::try_from_row(row)?;
                TimerEntryType::Break(entry)
            },            
            x => { anyhow::bail!("unknown entry_type: {:?}", x); }
        };

        Ok(Self {
            user_id,
            entry_type,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum TimerEntryType {
    Work(WorkEntry),
    Break(BreakEntry),
    // AddWork(AddWorkEntry),
    // AddBreak(AddBreakEntry),
}

impl TimerEntryType {
    // pub fn break_time_earned(&self) -> TimeDelta {
    //     match self {
    //         TimerEntryType::Work(work_entry) => work_entry.break_time_earned(),
    //         TimerEntryType::Break(break_entry) => break_entry.break_time_earned(),
    //         // TimerEntryType::AddWork(add_work_entry) => add_work_entry.break_time_earned(),
    //         // TimerEntryType::AddBreak(add_break_entry) => add_break_entry.break_time_earned(),
    //     }
    // }

    pub fn to_row(self, user_id: Uuid) -> TimerEntryRow {
        match self {
            TimerEntryType::Work(work_entry) => work_entry.to_row(user_id),
            TimerEntryType::Break(break_entry) => break_entry.to_row(user_id),
            // TimerEntryType::AddWork(add_work_entry) => add_work_entry.to_row(user_id),
            // TimerEntryType::AddBreak(add_break_entry) => add_break_entry.to_row(user_id),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkEntry {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    pub ratio: WorkBreakRatio,
}

impl WorkEntry {
    pub fn break_time_earned(&self) -> TimeDelta {
        self.end
            .signed_duration_since(self.start)
            .checked_mul(self.ratio.break_time())
            .unwrap()
            .checked_div(self.ratio.work_time())
            .unwrap()
    }

    pub fn to_row(self, user_id: Uuid) -> TimerEntryRow {
        TimerEntryRow {
            id: Uuid::new_v4().to_string(),
            user_id: user_id.to_string(),
            entry_type: String::from("work"),
            start: Some(self.start.to_rfc3339()),
            end: Some(self.end.to_rfc3339()),
            duration: None,
            work_time: Some(self.ratio.work_time()),
            break_time: Some(self.ratio.break_time()),
            earned_break_time: self.break_time_earned().num_milliseconds(),
        }
    }

    pub fn try_from_row(row: TimerEntryRow) -> anyhow::Result<Self> {
        Ok(Self {
            start: DateTime::parse_from_rfc3339(&row.start.with_context(|| "missing start")?)?
                .to_utc(),
            end: DateTime::parse_from_rfc3339(&row.end.with_context(|| "missing end")?)?.to_utc(),
            ratio: WorkBreakRatio {
                work_time: row.work_time.with_context(|| "missing work_time")?,
                break_time: row.break_time.with_context(|| "missing break_time")?,
            },
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BreakEntry {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
}

impl BreakEntry {
    pub fn break_time_earned(&self) -> TimeDelta {
        -self.end.signed_duration_since(self.start)
    }

    pub fn to_row(self, user_id: Uuid) -> TimerEntryRow {
        TimerEntryRow {
            id: Uuid::new_v4().to_string(),
            user_id: user_id.to_string(),
            entry_type: String::from("break"),
            start: Some(self.start.to_rfc3339()),
            end: Some(self.end.to_rfc3339()),
            duration: None,
            work_time: None,
            break_time: None,
            earned_break_time: self.break_time_earned().num_milliseconds(),
        }
    }

    pub fn try_from_row(row: TimerEntryRow) -> anyhow::Result<Self> {
        Ok(Self {
            start: DateTime::parse_from_rfc3339(&row.start.with_context(|| "missing start")?)?
                .to_utc(),
            end: DateTime::parse_from_rfc3339(&row.end.with_context(|| "missing end")?)?.to_utc(),
        })
    }
}

// #[derive(Debug, Clone, Serialize, Deserialize)]
// pub struct AddWorkEntry {
//     duration: TimeDelta,
//     ratio: WorkBreakRatio,
// }

// impl AddWorkEntry {
//     pub fn break_time_earned(&self) -> TimeDelta {
//         self.duration
//             .checked_mul(self.ratio.break_time())
//             .unwrap()
//             .checked_div(self.ratio.work_time())
//             .unwrap()
//     }

//     pub fn to_row(self, _user_id: Uuid) -> TimerEntryRow {
//         todo!()
//     }
// }

// #[derive(Debug, Clone, Serialize, Deserialize)]
// pub struct AddBreakEntry {
//     duration: TimeDelta,
// }

// impl AddBreakEntry {
//     pub fn break_time_earned(&self) -> TimeDelta {
//         -self.duration
//     }

//     pub fn to_row(self, _user_id: Uuid) -> TimerEntryRow {
//         todo!()
//     }
// }

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkBreakRatio {
    work_time: i32,
    break_time: i32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct WorkBreakRatioError {
    pub work_time_nonpositive: bool,
    pub break_time_nonpositive: bool,
}

impl WorkBreakRatio {
    pub const fn new(work_time: i32, break_time: i32) -> Result<Self, WorkBreakRatioError> {
        if work_time <= 0 || break_time <= 0 {
            Err(WorkBreakRatioError {
                work_time_nonpositive: work_time <= 0,
                break_time_nonpositive: break_time <= 0,
            })
        } else {
            Ok(Self {
                work_time,
                break_time,
            })
        }
    }

    pub fn work_time(&self) -> i32 {
        self.work_time
    }

    pub fn break_time(&self) -> i32 {
        self.break_time
    }
}
