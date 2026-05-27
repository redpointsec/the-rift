import { useState } from "react";
import { useMutation } from "@apollo/client";
import { CREATE_POST } from "../../graphql/mutations";
import { PostData } from "./PostCard";

export default function CreatePost({ onPost }: { onPost: (post: PostData) => void }) {
  const [content, setContent] = useState("");
  const [error, setError] = useState<string | null>(null);

  const [createPost, { loading }] = useMutation(CREATE_POST, {
    onCompleted: (data) => {
      setContent("");
      setError(null);
      const p = data.createPost;
      onPost({
        id: p.id,
        authorId: p.authorId,
        authorUsername: p.authorUsername,
        authorPicture: p.authorPicture,
        content: p.content,
        createdAt: p.createdAt,
        likeCount: 0,
        likedByMe: false,
        commentCount: 0,
      });
    },
    onError: (err) => setError(err.message),
  });

  return (
    <div className="create-post">
      <textarea
        className="create-post-textarea"
        placeholder="What's happening on the Rift?"
        value={content}
        onChange={(e) => { setContent(e.target.value); setError(null); }}
        maxLength={500}
        rows={3}
      />
      {error && <p className="create-post-error">{error}</p>}
      <div className="create-post-footer">
        <span className="char-count">{content.length}/500</span>
        <button
          className="btn-post"
          disabled={!content.trim() || loading}
          onClick={() => createPost({ variables: { content } })}
        >
          {loading ? "Posting…" : "Post to The Rift"}
        </button>
      </div>
    </div>
  );
}
