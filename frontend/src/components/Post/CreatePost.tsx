import { useState } from "react";
import { useMutation } from "@apollo/client";
import { CREATE_POST } from "../../graphql/mutations";

export default function CreatePost({ onPost }: { onPost: () => void }) {
  const [content, setContent] = useState("");

  const [createPost, { loading }] = useMutation(CREATE_POST, {
    onCompleted: () => { setContent(""); onPost(); },
  });

  return (
    <div className="create-post">
      <textarea
        className="create-post-textarea"
        placeholder="What's happening on the Rift?"
        value={content}
        onChange={(e) => setContent(e.target.value)}
        maxLength={500}
        rows={3}
      />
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
