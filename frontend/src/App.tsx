import { useQuery } from "@apollo/client";
import { Navigate, Route, Routes } from "react-router-dom";
import Navbar from "./components/Layout/Navbar";
import Login from "./components/Auth/Login";
import Register from "./components/Auth/Register";
import ProfilePage from "./components/Profile/ProfilePage";
import { ME } from "./graphql/queries";

function Feed() {
  return (
    <main className="feed-page">
      <div className="feed-placeholder">
        <p>Your feed will appear here. Search for champions above and add them as friends.</p>
      </div>
    </main>
  );
}

function ProtectedApp() {
  const { data, loading } = useQuery(ME, {
    skip: !localStorage.getItem("auth_token"),
  });

  if (!localStorage.getItem("auth_token")) return <Navigate to="/login" replace />;
  if (loading) return <div className="loading">Summoning…</div>;
  if (!data?.me) return <Navigate to="/login" replace />;

  const username = data.me.username;

  return (
    <>
      <Navbar username={username} />
      <Routes>
        <Route path="/" element={<Feed />} />
        <Route path="/profile/:username" element={<ProfilePage />} />
        <Route path="*" element={<Navigate to="/" replace />} />
      </Routes>
    </>
  );
}

export default function App() {
  return (
    <Routes>
      <Route path="/login" element={<Login />} />
      <Route path="/register" element={<Register />} />
      <Route path="/*" element={<ProtectedApp />} />
    </Routes>
  );
}
