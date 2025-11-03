import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import "./Task.css";

interface TaskProps {
  id: string;
}

interface TaskValue {
  id: string,
  title: string,
  description: string,
  checked: boolean,
}

const Task = ({ id }: TaskProps) => {
  const [task, setTask] = useState<TaskValue | null>(null);

  useEffect(() => {
    const fetchTask = async() => {
      const fetchedTask = await invoke<TaskValue>("get_task_info", { id });
      console.log(fetchedTask);
      setTask(fetchedTask);
    }
    
    fetchTask();
  }, [id]);

  if (task === null) {
    return <div className="task">Loading...</div>
  }

  return (
    <div className="task">
      <div className="task-left-sidebar">
        <input type="checkbox" checked={task.checked} />
      </div>
      <div className="task-body">
        <h1>{task.title}</h1>
      </div>
    </div>
  )
}

export default Task