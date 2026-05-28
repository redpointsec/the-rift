import { useState } from "react";
import { useMutation, useQuery } from "@apollo/client";
import { Link, useNavigate, useParams } from "react-router-dom";
import {
  ADD_FRIEND, REMOVE_FRIEND, UPDATE_BIO,
  ACCEPT_FRIEND_REQUEST, DECLINE_FRIEND_REQUEST,
  START_CHAT,
} from "../../graphql/mutations";
import { GET_FRIEND_STATUS, GET_FRIENDS, GET_USER, GET_USER_POSTS, ME } from "../../graphql/queries";
import PostCard, { PostData } from "../Post/PostCard";
import CreatePost from "../Post/CreatePost";

const SPLASH = "https://ddragon.leagueoflegends.com/cdn/img/champion/splash";

// ── Bio editor (own profile only) ────────────────────────────────────────────
function BioEditor({ bio, onSaved }: { bio?: string; onSaved: () => void }) {
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState(bio ?? "");
  const [updateBio, { loading }] = useMutation(UPDATE_BIO, {
    onCompleted: () => { setEditing(false); onSaved(); },
  });

  if (!editing) {
    return (
      <div className="bio-display">
        <p className="profile-bio">{bio || <em className="bio-empty">No bio yet — tell your story.</em>}</p>
        <button className="bio-edit-btn" onClick={() => { setDraft(bio ?? ""); setEditing(true); }}>
          Edit bio
        </button>
      </div>
    );
  }

  return (
    <div className="bio-editor">
      <textarea
        className="bio-textarea"
        value={draft}
        onChange={(e) => setDraft(e.target.value)}
        maxLength={300}
        rows={3}
        autoFocus
      />
      <div className="bio-editor-actions">
        <button className="bio-cancel-btn" onClick={() => setEditing(false)}>Cancel</button>
        <button
          className="bio-save-btn"
          disabled={loading}
          onClick={() => updateBio({ variables: { bio: draft } })}
        >
          {loading ? "Saving…" : "Save"}
        </button>
      </div>
    </div>
  );
}

// ── Friend button ─────────────────────────────────────────────────────────────
function FriendButton({ userId, status, onToggle }: {
  userId: string;
  status: string;
  onToggle: () => void;
}) {
  const [add, { loading: adding }] = useMutation(ADD_FRIEND, { variables: { userId }, onCompleted: onToggle });
  const [remove, { loading: removing }] = useMutation(REMOVE_FRIEND, { variables: { userId }, onCompleted: onToggle });
  const [accept, { loading: accepting }] = useMutation(ACCEPT_FRIEND_REQUEST, { variables: { userId }, onCompleted: onToggle });
  const [decline, { loading: declining }] = useMutation(DECLINE_FRIEND_REQUEST, { variables: { userId }, onCompleted: onToggle });

  const busy = adding || removing || accepting || declining;

  if (status === "pending_received") {
    return (
      <div className="friend-request-actions">
        <button className="btn-accept-request" disabled={busy} onClick={() => accept()}>
          {accepting ? "…" : "✓ Accept"}
        </button>
        <button className="btn-decline-request" disabled={busy} onClick={() => decline()}>
          {declining ? "…" : "✕ Decline"}
        </button>
      </div>
    );
  }

  if (status === "pending_sent") {
    return (
      <button className="btn-friend pending-sent" disabled={busy} onClick={() => remove()}>
        {removing ? "…" : "Request Sent"}
      </button>
    );
  }

  const isFriends = status === "friends";
  return (
    <button
      className={`btn-friend ${isFriends ? "is-friends" : ""}`}
      disabled={busy}
      onClick={() => isFriends ? remove() : add()}
    >
      {busy ? "…" : isFriends ? "✓ Friends" : "+ Add Friend"}
    </button>
  );
}

// ── Friends grid ─────────────────────────────────────────────────────────────
function FriendsGrid({ friends }: { friends: { id: string; username: string; profilePicture?: string }[] }) {
  return (
    <div className="sidebar-card">
      <p className="section-header">Friends{friends.length > 0 ? ` · ${friends.length}` : ""}</p>
      {friends.length === 0 ? (
        <p className="no-friends">No allies yet.</p>
      ) : (
        <div className="friends-grid">
          {friends.map((f) => (
            <Link to={`/profile/${f.username}`} key={f.id} className="friend-card">
              <img
                className="friend-avatar"
                src={f.profilePicture ?? ""}
                alt={f.username}
                onError={(e) => { (e.currentTarget as HTMLImageElement).style.opacity = "0.2"; }}
              />
              <span className="friend-name">{f.username}</span>
            </Link>
          ))}
        </div>
      )}
    </div>
  );
}

// ── Locked placeholder ────────────────────────────────────────────────────────
function Locked({ label }: { label: string }) {
  return (
    <div className="locked-section">
      <span className="lock-glyph">⚔</span>
      <p>{label}</p>
    </div>
  );
}

// ── Message button ────────────────────────────────────────────────────────────
function MessageButton({ userId }: { userId: string }) {
  const navigate = useNavigate();
  const [startChat, { loading }] = useMutation(START_CHAT);

  async function handleClick() {
    try {
      const result = await startChat({ variables: { userId } });
      if (result.data?.startChat) {
        navigate("/messages");
      }
    } catch (e) {
      console.error("startChat failed:", e);
    }
  }

  return (
    <button className="btn-message" disabled={loading} onClick={handleClick}>
      {loading ? "…" : "💬 Message"}
    </button>
  );
}

// ── Main profile page ─────────────────────────────────────────────────────────
export default function ProfilePage() {
  const { username } = useParams<{ username: string }>();
  const [deletedPostIds, setDeletedPostIds] = useState<Set<string>>(new Set());

  const { data: meData } = useQuery(ME);
  const isSelf = !!meData?.me && meData.me.username === username;

  const { data: userData, loading: userLoading, refetch: refetchUser } = useQuery(GET_USER, {
    variables: { username },
    skip: !username,
  });

  const user = userData?.getUser;

  const { data: statusData, refetch: refetchStatus } = useQuery(GET_FRIEND_STATUS, {
    variables: { userId: user?.id },
    skip: !user?.id || isSelf,
  });

  const { data: friendsData, refetch: refetchFriends } = useQuery(GET_FRIENDS, {
    variables: { userId: user?.id },
    skip: !user?.id,
  });

  const { data: postsData, refetch: refetchPosts } = useQuery(GET_USER_POSTS, {
    variables: { userId: user?.id },
    skip: !user?.id,
  });

  const friendStatus = isSelf ? "self" : (statusData?.getFriendStatus as string | undefined);
  const friends = friendsData?.getFriends ?? [];
  const posts: PostData[] = (postsData?.getUserPosts ?? [])
    .map((p: any) => ({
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
    .filter((p: PostData) => !deletedPostIds.has(p.id));

  const isFriend = friendStatus === "friends";
  const isStranger = !isSelf && (friendStatus === "none" || friendStatus === "pending_sent" || friendStatus === "pending_received");
  const statusKnown = isSelf || friendStatus !== undefined;

  if (userLoading) return <div className="loading">Summoning…</div>;
  if (!user) return (
    <div className="profile-not-found">
      <h2>Champion Not Found</h2>
      <p>No summoner goes by that name on The Rift.</p>
    </div>
  );

  return (
    <div className="profile-page">
      {/* Banner */}
      <div
        className="profile-banner"
        style={{ backgroundImage: `url(${SPLASH}/${username}_0.jpg)` }}
      />

      {/* Header */}
      <div className="profile-header">
        <img
          className="profile-avatar-large"
          src={user.profilePicture ?? ""}
          alt={user.username}
          onError={(e) => { (e.currentTarget as HTMLImageElement).style.opacity = "0.2"; }}
        />
        <div className="profile-meta">
          <h1 className="profile-name">{user.username}</h1>
          {isSelf ? (
            <BioEditor bio={user.bio} onSaved={() => refetchUser()} />
          ) : (
            <p className="profile-bio">{user.bio}</p>
          )}
        </div>
        {statusKnown && !isSelf && (
          <div className="profile-actions">
            <FriendButton
              userId={user.id}
              status={friendStatus!}
              onToggle={() => { refetchStatus(); refetchFriends(); }}
            />
            <MessageButton userId={user.id} />
          </div>
        )}
      </div>

      <div className="profile-divider" />

      {/* Two-column content */}
      <div className="profile-content">
        {/* Main column — posts */}
        <div className="profile-main">
          {isSelf && <CreatePost onPost={() => { refetchPosts(); }} />}

          {isStranger ? (
            <Locked label={`Add ${user.username} as a friend to see their posts.`} />
          ) : posts.length === 0 ? (
            <div className="no-posts">Nothing posted yet. The Rift is quiet.</div>
          ) : (
            <div className="posts-feed">
              {posts.map((p) => (
                <PostCard
                  key={p.id}
                  post={p}
                  onDelete={() => setDeletedPostIds((prev) => new Set([...prev, p.id]))}
                />
              ))}
            </div>
          )}
        </div>

        {/* Sidebar — friends */}
        <div className="profile-sidebar">
          {isStranger ? (
            <Locked label="Add as a friend to see their allies." />
          ) : (
            <FriendsGrid friends={friends} />
          )}
        </div>
      </div>
    </div>
  );
}
