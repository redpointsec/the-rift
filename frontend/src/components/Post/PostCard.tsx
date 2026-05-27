import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { useMutation, useQuery } from "@apollo/client";
import { ME, GET_COMMENTS } from "../../graphql/queries";
import {
  LIKE_POST, UNLIKE_POST, DELETE_POST,
  ADD_COMMENT, DELETE_COMMENT, LIKE_COMMENT, UNLIKE_COMMENT,
} from "../../graphql/mutations";

export interface PostData {
  id: string;
  authorId: string;
  authorUsername: string;
  authorPicture?: string;
  content: string;
  createdAt: string;
  likeCount?: number;
  likedByMe?: boolean;
  commentCount?: number;
}

interface CommentData {
  id: string;
  postId: string;
  authorId: string;
  authorUsername: string;
  authorPicture?: string;
  content: string;
  likeCount: number;
  likedByMe: boolean;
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

// ── Comment item ─────────────────────────────────────────────────────────────

function CommentItem({
  comment, myId, onDelete,
}: {
  comment: CommentData;
  myId?: string;
  onDelete: () => void;
}) {
  const [liked, setLiked] = useState(comment.likedByMe);
  const [likes, setLikes] = useState(comment.likeCount);
  const [confirmingDelete, setConfirmingDelete] = useState(false);

  const [likeComment] = useMutation(LIKE_COMMENT, {
    variables: { commentId: comment.id },
    onCompleted: () => { setLiked(true); setLikes((n) => n + 1); },
  });
  const [unlikeComment] = useMutation(UNLIKE_COMMENT, {
    variables: { commentId: comment.id },
    onCompleted: () => { setLiked(false); setLikes((n) => Math.max(0, n - 1)); },
  });
  const [deleteComment] = useMutation(DELETE_COMMENT, {
    variables: { commentId: comment.id },
    onCompleted: onDelete,
  });

  return (
    <div className="comment-item">
      <Link to={`/profile/${comment.authorUsername}`}>
        <img
          className="comment-avatar"
          src={comment.authorPicture ?? ""}
          alt={comment.authorUsername}
          onError={(e) => { (e.currentTarget as HTMLImageElement).style.opacity = "0.2"; }}
        />
      </Link>
      <div className="comment-body">
        <div className="comment-header">
          <Link to={`/profile/${comment.authorUsername}`} className="comment-author">
            {comment.authorUsername}
          </Link>
          <span className="comment-time">{relativeTime(comment.createdAt)}</span>
        </div>
        <p className="comment-content">{comment.content}</p>
        <div className="comment-actions">
          <button
            className={`btn-like-comment ${liked ? "liked" : ""}`}
            onClick={() => liked ? unlikeComment() : likeComment()}
            title={liked ? "Unlike" : "Like"}
          >
            ♥{likes > 0 ? ` ${likes}` : ""}
          </button>
          {myId === comment.authorId && (
            confirmingDelete ? (
              <span className="delete-confirm-inline">
                <span className="delete-confirm-label">Delete?</span>
                <button className="btn-confirm-yes" onClick={() => deleteComment()}>Yes</button>
                <button className="btn-confirm-no" onClick={() => setConfirmingDelete(false)}>No</button>
              </span>
            ) : (
              <button className="btn-delete-comment" onClick={() => setConfirmingDelete(true)} title="Delete comment">
                ✕
              </button>
            )
          )}
        </div>
      </div>
    </div>
  );
}

// ── Post card ─────────────────────────────────────────────────────────────────

export default function PostCard({
  post,
  onDelete,
  defaultShowComments = false,
}: {
  post: PostData;
  onDelete?: () => void;
  defaultShowComments?: boolean;
}) {
  const { data: meData } = useQuery(ME);
  const myId = meData?.me?.id;

  const [liked, setLiked] = useState(post.likedByMe ?? false);
  const [likeCount, setLikeCount] = useState(post.likeCount ?? 0);
  const [commentCount, setCommentCount] = useState(post.commentCount ?? 0);
  const [showComments, setShowComments] = useState(defaultShowComments);
  const [newComment, setNewComment] = useState("");
  const [localComments, setLocalComments] = useState<CommentData[]>([]);
  const [confirmingDelete, setConfirmingDelete] = useState(false);

  const { data: commentsData } = useQuery(GET_COMMENTS, {
    variables: { postId: post.id },
    skip: !showComments,
  });

  useEffect(() => {
    if (commentsData?.getComments) {
      setLocalComments(commentsData.getComments);
    }
  }, [commentsData]);

  const [likePost] = useMutation(LIKE_POST, {
    variables: { postId: post.id },
    onCompleted: () => { setLiked(true); setLikeCount((n) => n + 1); },
  });
  const [unlikePost] = useMutation(UNLIKE_POST, {
    variables: { postId: post.id },
    onCompleted: () => { setLiked(false); setLikeCount((n) => Math.max(0, n - 1)); },
  });
  const [deletePost] = useMutation(DELETE_POST, {
    variables: { postId: post.id },
    onCompleted: () => onDelete?.(),
  });
  const [addComment, { loading: addingComment }] = useMutation(ADD_COMMENT, {
    onCompleted: (data) => {
      const c = data.addComment as CommentData;
      setLocalComments((prev) => [...prev, c]);
      setCommentCount((n) => n + 1);
      setNewComment("");
    },
  });

  const submitComment = () => {
    const trimmed = newComment.trim();
    if (!trimmed) return;
    addComment({ variables: { postId: post.id, content: trimmed } });
  };

  return (
    <div className="post-card">
      {/* Header */}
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
        <div className="post-header-right">
          <span className="post-timestamp">{relativeTime(post.createdAt)}</span>
          {myId === post.authorId && (
            confirmingDelete ? (
              <span className="delete-confirm-inline">
                <span className="delete-confirm-label">Delete?</span>
                <button className="btn-confirm-yes" onClick={() => deletePost()}>Yes</button>
                <button className="btn-confirm-no" onClick={() => setConfirmingDelete(false)}>No</button>
              </span>
            ) : (
              <button className="btn-delete-post" onClick={() => setConfirmingDelete(true)} title="Delete post">
                ✕
              </button>
            )
          )}
        </div>
      </div>

      {/* Content */}
      <p className="post-content">{post.content}</p>

      {/* Action bar */}
      <div className="post-actions">
        <button
          className={`btn-like-post ${liked ? "liked" : ""}`}
          onClick={() => liked ? unlikePost() : likePost()}
        >
          ♥{likeCount > 0 ? ` ${likeCount}` : ""}
        </button>
        <button
          className={`btn-comment-toggle ${showComments ? "active" : ""}`}
          onClick={() => setShowComments((s) => !s)}
        >
          ✦ {commentCount > 0 ? commentCount : "Comment"}
        </button>
      </div>

      {/* Comments */}
      {showComments && (
        <div className="comment-section">
          {localComments.map((c) => (
            <CommentItem
              key={c.id}
              comment={c}
              myId={myId}
              onDelete={() => {
                setLocalComments((prev) => prev.filter((x) => x.id !== c.id));
                setCommentCount((n) => Math.max(0, n - 1));
              }}
            />
          ))}
          <div className="comment-form">
            <input
              className="comment-input"
              placeholder="Write a comment…"
              value={newComment}
              maxLength={300}
              onChange={(e) => setNewComment(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); submitComment(); }
              }}
            />
            <button
              className="btn-add-comment"
              disabled={!newComment.trim() || addingComment}
              onClick={submitComment}
            >
              Post
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
