import "./Header.css";
import Logo from "./Logo";
import Nav from "./Nav";
import ProfileIcon from "./ProfileIcon";

const Header = () => {
  
    
  return (
    <header className="header">
      <Logo/>
      <Nav/>
      <ProfileIcon/>
    </header>
  )
}

export default Header