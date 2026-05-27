import { useQuery } from "@apollo/client";
import { Navigate, Route, Routes } from "react-router-dom";
import Navbar from "./components/Layout/Navbar";
import Login from "./components/Auth/Login";
import Register from "./components/Auth/Register";
import { ME } from "./graphql/queries";

function Feed({ username }: { username: string }) {
  return (
    <>
      <Navbar username={username} />
      <main className="feed-page">
        <div className="feed-placeholder">
          <p>Your feed will appear here once you add friends.</p>
        </div>
      </main>
    </>
  );
}

function ProtectedRoutes() {
  const { data, loading } = useQuery(ME, {
    skip: !localStorage.getItem("auth_token"),
  });

  if (!localStorage.getItem("auth_token")) return <Navigate to="/login" replace />;
  if (loading) return <div className="loading">Loading…</div>;
  if (!data?.me) return <Navigate to="/login" replace />;

  return <Feed username={data.me.username} />;
}

export default function App() {
  return (
    <Routes>
      <Route path="/login" element={<Login />} />
      <Route path="/register" element={<Register />} />
      <Route path="/*" element={<ProtectedRoutes />} />
    </Routes>
  );
}
