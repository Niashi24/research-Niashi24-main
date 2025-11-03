
interface TimerButtonProps {
  active: boolean;
  title?: string;
  children?: React.ReactNode;
  onClick: () => void;
}

const TimerButton = ({active, onClick, title, children}: TimerButtonProps) => {
  const className = active ? "timer-button active" : "timer-button";

  return (
    <button title={title} className={className} onClick={onClick}>
        {children}
    </button>
  )
}

export default TimerButton