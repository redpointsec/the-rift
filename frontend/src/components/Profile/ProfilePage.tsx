import { useMutation, useQuery } from "@apollo/client";
import { Link, useParams } from "react-router-dom";
import { ADD_FRIEND, REMOVE_FRIEND } from "../../graphql/mutations";
import { GET_FRIEND_STATUS, GET_FRIENDS, GET_USER } from "../../graphql/queries";

const SPLASH_BASE = "https://ddragon.leagueoflegends.com/cdn/img/champion/splash";

function FriendButton({ userId, status, onToggle }: {
  userId: string;
  status: string;
  onToggle: () => void;
}) {
  const isFriends = status === "friends";

  const [addFriend, { loading: adding }] = useMutation(ADD_FRIEND, {
    variables: { userId },
    onCompleted: onToggle,
  });

  const [removeFriend, { loading: removing }] = useMutation(REMOVE_FRIEND, {
    variables: { userId },
    onCompleted: onToggle,
  });

  const loading = adding || removing;

  return (
    <button
      className={`btn-friend ${isFriends ? "is-friends" : ""}`}
      disabled={loading}
      onClick={() => isFriends ? removeFriend() : addFriend()}
    >
      {loading ? "…" : isFriends ? "✓ Friends" : "+ Add Friend"}
    </button>
  );
}

export default function ProfilePage() {
  const { username } = useParams<{ username: string }>();

  const { data: userData, loading: userLoading } = useQuery(GET_USER, {
    variables: { username },
    skip: !username,
  });

  const user = userData?.getUser;

  const { data: friendsData } = useQuery(GET_FRIENDS, {
    variables: { userId: user?.id },
    skip: !user?.id,
  });

  const { data: statusData, refetch: refetchStatus } = useQuery(GET_FRIEND_STATUS, {
    variables: { userId: user?.id },
    skip: !user?.id,
  });

  const friends = friendsData?.getFriends ?? [];
  const friendStatus = statusData?.getFriendStatus ?? "none";
  const splashUrl = `${SPLASH_BASE}/${username}_0.jpg`;

  if (userLoading) {
    return <div className="loading">Summoning…</div>;
  }

  if (!user) {
    return (
      <div className="profile-not-found">
        <h2>Champion Not Found</h2>
        <p>No summoner goes by that name.</p>
      </div>
    );
  }

  return (
    <div className="profile-page">
      {/* Splash art banner */}
      <div
        className="profile-banner"
        style={{ backgroundImage: `url(${splashUrl})` }}
      />

      {/* Header row: avatar + name + action */}
      <div className="profile-header">
        <img
          className="profile-avatar-large"
          src={user.profilePicture ?? ""}
          alt={user.username}
          onError={(e) => {
            (e.currentTarget as HTMLImageElement).style.opacity = "0.3";
          }}
        />
        <div className="profile-meta">
          <h1 className="profile-name">{user.username}</h1>
          {user.bio && <p className="profile-bio">{user.bio}</p>}
        </div>
        {friendStatus !== "self" && (
          <div className="profile-actions">
            <FriendButton
              userId={user.id}
              status={friendStatus}
              onToggle={() => refetchStatus()}
            />
          </div>
        )}
      </div>

      <div className="profile-divider" />

      {/* Friends grid */}
      <div className="friends-section">
        <p className="section-header">
          Friends{friends.length > 0 ? ` · ${friends.length}` : ""}
        </p>
        {friends.length === 0 ? (
          <p className="no-friends">No allies on The Rift yet.</p>
        ) : (
          <div className="friends-grid">
            {friends.map((f: { id: string; username: string; profilePicture?: string }) => (
              <Link to={`/profile/${f.username}`} key={f.id} className="friend-card">
                <img
                  className="friend-avatar"
                  src={f.profilePicture ?? ""}
                  alt={f.username}
                  onError={(e) => {
                    (e.currentTarget as HTMLImageElement).style.opacity = "0.2";
                  }}
                />
                <span className="friend-name">{f.username}</span>
              </Link>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
