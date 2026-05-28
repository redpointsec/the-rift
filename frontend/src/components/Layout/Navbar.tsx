import { useApolloClient } from "@apollo/client";
import { Link, useNavigate } from "react-router-dom";
import SearchBar from "./SearchBar";
import NotificationBell from "./NotificationBell";

export default function Navbar({ username }: { username: string }) {
  const navigate = useNavigate();
  const apolloClient = useApolloClient();

  async function logout() {
    localStorage.removeItem("auth_token");
    await apolloClient.clearStore();
    navigate("/login");
  }

  return (
    <nav className="navbar">
      <Link to="/" className="nav-brand">
        The Rift
      </Link>
      <div className="nav-center">
        <SearchBar />
      </div>
      <div className="nav-right">
        <NotificationBell />
        <Link to="/messages" className="nav-messages" aria-label="Messages">
          💬
        </Link>
        <Link to={`/profile/${username}`} className="nav-username">
          {username}
        </Link>
        <button onClick={logout} className="btn-logout">
          Leave Rift
        </button>
      </div>
    </nav>
  );
}
