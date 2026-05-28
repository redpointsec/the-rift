import { useEffect, useRef, useState } from "react";
import { useQuery } from "@apollo/client";
import { Navigate, Route, Routes } from "react-router-dom";
import Navbar from "./components/Layout/Navbar";
import Login from "./components/Auth/Login";
import Register from "./components/Auth/Register";
import ProfilePage from "./components/Profile/ProfilePage";
import PostPage from "./components/Post/PostPage";
import MessagesPage from "./components/Chat/MessagesPage";
import PostCard, { PostData } from "./components/Post/PostCard";
import CreatePost from "./components/Post/CreatePost";
import { ME, GET_FEED } from "./graphql/queries";

function Feed() {
  const { data, loading } = useQuery(GET_FEED);
  const [posts, setPosts] = useState<PostData[]>([]);
  const loadedRef = useRef(false);

  useEffect(() => {
    if (data?.getFeed && !loadedRef.current) {
      loadedRef.current = true;
      setPosts(
        data.getFeed.map((p: any) => ({
          id: p.id,
          authorId: p.authorId,
          authorUsername: p.authorUsername,
          authorPicture: p.authorPicture,
          content: p.content,
          createdAt: p.createdAt,
          likeCount: p.likeCount ?? 0,
          likedByMe: p.likedByMe ?? false,
          commentCount: p.commentCount ?? 0,
        }))
      );
    }
  }, [data]);

  return (
    <main className="feed-page">
      <CreatePost onPost={(post) => setPosts((prev) => [post, ...prev])} />
      {loading && posts.length === 0 ? (
        <div className="loading">Loading the Rift…</div>
      ) : posts.length === 0 ? (
        <div className="feed-placeholder">
          Search for champions above, add them as friends, and their posts will appear here.
        </div>
      ) : (
        <div className="posts-feed">
          {posts.map((p) => (
            <PostCard
              key={p.id}
              post={p}
              onDelete={() => setPosts((prev) => prev.filter((q) => q.id !== p.id))}
            />
          ))}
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
        <Route path="/" element={<Feed />} />
        <Route path="/profile/:username" element={<ProfilePage />} />
        <Route path="/post/:postId" element={<PostPage />} />
        <Route path="/messages" element={<MessagesPage />} />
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
