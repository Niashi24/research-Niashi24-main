import { invoke } from "@tauri-apps/api/core";
import TimerButton from "./TimerButton";
import { FaBookOpen, FaStop, FaCoffee } from "react-icons/fa";
import { useEffect, useState } from "react";

function formatTimer(ms: number): string {
  const isNegative = ms < 0 ? '-' : '';

  let n = Math.round(Math.abs(ms));
  const millis = n % 1000;
  n = (n - millis) / 1000;
  const secs = n % 60;
  n = (n - secs) / 60;
  const minutes = n % 60;
  n = (n - minutes) / 60;
  const hours = n > 0 ? `${n}:` : '';

  const pad = (x: number, n: number) => x.toString().padStart(n, "0");
  
  return isNegative + hours + `${pad(minutes, 2)}:${pad(secs, 2)}.${pad(millis, 3)}`;
}

function Timer() {
  const clickWorkButton = async () => {
    let result = await invoke('work_button');
    console.log(result);
    let time = await invoke('total_break_time_ms');
    console.log(time);
  }

  const clickPauseButton = async () => {
    let result = await invoke('pause_button');
    console.log(result);
    let time = await invoke('total_break_time_ms');
    console.log(time);
  }

  const clickBreakButton = async () => {
    let result = await invoke('break_button');
    console.log(result);
    let time = await invoke('total_break_time_ms');
    console.log(time);
  }

  const [runningTime, setRunningTime] = useState("");
  const [breakTime, setBreakTime] = useState("");

  useEffect(() => {
    const intervalId = setInterval(() => {
      const updateTimer = async () => {
        let totalBreakTimeMs: number = await invoke<number>('total_break_time_ms');
        let runningTimeMs: number = await invoke<number>('running_time_ms');
        
        setBreakTime(formatTimer(totalBreakTimeMs));
        setRunningTime(formatTimer(runningTimeMs));

      };
      updateTimer();
    }, 1 / 60 * 1000);

    return () => clearInterval(intervalId);
  }, []);

  const workTimerClass = () => {
    return "work-timer" + (runningTime != "00:00.000" ? " running" : "");
  }

  return (
    <div className="timer-main">
      <div className="timer">
        <div className="break-timer">{breakTime}</div>
        <div className={workTimerClass()}>{runningTime}</div>
      </div>
      <div className="timer-controls">
        <div className="main-buttons">
          <TimerButton title="Work" active={true} onClick={clickWorkButton}>
            <FaBookOpen />
          </TimerButton>
          <TimerButton title="Pause" active={true} onClick={clickPauseButton}>
            <FaStop />
          </TimerButton>
          <TimerButton title="Break" active={true} onClick={clickBreakButton}>
            <FaCoffee />
          </TimerButton>
        </div>
        <div className="timer-settings"></div>
      </div>
    </div>
  );
}

export default Timer;
