import { Link, useNavigate } from "react-router-dom";

export default function Navbar({ username }: { username: string }) {
  const navigate = useNavigate();

  function logout() {
    localStorage.removeItem("auth_token");
    navigate("/login");
  }

  return (
    <nav className="navbar">
      <Link to="/" className="nav-brand">
        The Rift
      </Link>
      <div className="nav-right">
        <span className="nav-username">{username}</span>
        <button onClick={logout} className="btn-logout">
          Leave Rift
        </button>
      </div>
    </nav>
  );
}
