import { useState } from "react";
import { useMutation, useQuery } from "@apollo/client";
import { Navigate, Route, Routes } from "react-router-dom";
import Navbar from "./components/Layout/Navbar";
import Login from "./components/Auth/Login";
import Register from "./components/Auth/Register";
import ProfilePage from "./components/Profile/ProfilePage";
import PostCard, { PostData } from "./components/Post/PostCard";
import CreatePost from "./components/Post/CreatePost";
import { ME } from "./graphql/queries";
import { CREATE_POST } from "./graphql/mutations";

// Simple inline feed post box + placeholder
function Feed({ username }: { username: string }) {
  const [posts, setPosts] = useState<PostData[]>([]);

  return (
    <main className="feed-page">
      <CreatePost onPost={() => {}} />
      {posts.length === 0 ? (
        <div className="feed-placeholder">
          Search for champions above, add them as friends, and their posts will appear here.
        </div>
      ) : (
        <div className="posts-feed">
          {posts.map((p) => <PostCard key={p.id} post={p} />)}
        </div>
      )}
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
        <Route path="/" element={<Feed username={username} />} />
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
