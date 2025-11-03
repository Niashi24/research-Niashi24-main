-- Add migration script here
CREATE TABLE timer_entries (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL,
    entry_type TEXT NOT NULL,  -- "work", "break", "add_work", "add_break"
    start TEXT,
    end TEXT,
    duration INTEGER,
    work_time INTEGER,
    break_time INTEGER,
    earned_break_time INTEGER NOT NULL
);


