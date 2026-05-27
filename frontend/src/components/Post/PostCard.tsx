import { Link } from "react-router-dom";

export interface PostData {
  id: string;
  authorUsername: string;
  authorPicture?: string;
  content: string;
  createdAt: string;
}

function relativeTime(iso: string): string {
  const diff = Date.now() - new Date(iso).getTime();
  const m = Math.floor(diff / 60_000);
  if (m < 1) return "just now";
  if (m < 60) return `${m}m`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h}h`;
  return `${Math.floor(h / 24)}d`;
}

export default function PostCard({ post }: { post: PostData }) {
  return (
    <div className="post-card">
      <div className="post-header">
        <Link to={`/profile/${post.authorUsername}`} className="post-author-link">
          <img
            className="post-author-avatar"
            src={post.authorPicture ?? ""}
            alt={post.authorUsername}
            onError={(e) => { (e.currentTarget as HTMLImageElement).style.opacity = "0.2"; }}
          />
          <span className="post-author-name">{post.authorUsername}</span>
        </Link>
        <span className="post-timestamp">{relativeTime(post.createdAt)}</span>
      </div>
      <p className="post-content">{post.content}</p>
    </div>
  );
}
