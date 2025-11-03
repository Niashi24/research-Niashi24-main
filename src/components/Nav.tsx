import { NavLink, NavLinkRenderProps } from "react-router-dom"

const Nav = () => {
  const style = ({ isActive }: NavLinkRenderProps) => (
    "nav-link" + (isActive ? " active" : "")
  );

  return (
    <nav className="navbar">
        <NavLink to="/" className={style}>Work</NavLink>
        {/* <NavLink to="/tasks" className={style}>Play</NavLink> */}
        <NavLink to="/stats" className={style}>Stats</NavLink>
    </nav>
  );
}

export default Nav