import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react"
import "./Stats.css";

interface TimerEntry {
  userId: string,
  entryType: TimerEntryType,
}

interface TimerEntryType {
  type: 'work' | 'break',
  value: WorkEntry | BreakEntry,
}

interface WorkEntry {
  start: string,
  end: string,
  ratio: WorkBreakRatio,
}

interface WorkBreakRatio {
  workTime: number,
  breakTime: number,
}

interface BreakEntry {
  start: string,
  end: string,
}

function Stats() {
  const [entries, setEntries] = useState<TimerEntry[]>([]);

  useEffect(() => {
    (async () => {
      let result = await invoke<TimerEntry[]>('all_timer_entries_for_user');
      console.log(result);
      setEntries(result);

    })();
  }, []);



  return (
    <main className="stats-page">
      {
        entries.map((entry) => {
          if (entry.entryType.type === 'work') {
            let workEntry = entry.entryType.value as WorkEntry;
            return (
              <div className="timer-entry work-entry">
                Worked from {workEntry.start} to {workEntry.end} w/ {workEntry.ratio.workTime} / {workEntry.ratio.breakTime} ratio.
              </div>
            );
          } else if (entry.entryType.type === 'break') {
            let breakEntry = entry.entryType.value as BreakEntry;
            
            return (
              <div className="timer-entry break-entry">
                Took a break from {breakEntry.start} to {breakEntry.end}.
              </div>
            );
          }
        })
      }
    </main>
  )
}

export default Stats