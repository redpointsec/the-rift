import { useNavigate, useParams } from "react-router-dom";
import { useQuery } from "@apollo/client";
import { GET_POST } from "../../graphql/queries";
import PostCard, { PostData } from "./PostCard";

export default function PostPage() {
  const { postId } = useParams<{ postId: string }>();
  const navigate = useNavigate();

  const { data, loading } = useQuery(GET_POST, {
    variables: { id: postId },
    skip: !postId,
  });

  if (loading) return <div className="loading">Summoning…</div>;

  const p = data?.getPost;
  if (!p) {
    return (
      <div className="profile-not-found">
        <h2>Post Not Found</h2>
        <p>This scroll has been lost to the Void.</p>
      </div>
    );
  }

  const post: PostData = {
    id: p.id,
    authorId: p.authorId,
    authorUsername: p.authorUsername,
    authorPicture: p.authorPicture,
    content: p.content,
    createdAt: p.createdAt,
    likeCount: p.likeCount ?? 0,
    likedByMe: p.likedByMe ?? false,
    commentCount: p.commentCount ?? 0,
  };

  return (
    <div className="post-page-view">
      <button className="btn-back" onClick={() => navigate(-1)}>← Back</button>
      <PostCard post={post} defaultShowComments onDelete={() => navigate(-1)} />
    </div>
  );
}
