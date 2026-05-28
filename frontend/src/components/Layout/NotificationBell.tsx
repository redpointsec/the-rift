import { useEffect, useRef, useState } from "react";
import { Link } from "react-router-dom";
import { useMutation, useQuery } from "@apollo/client";
import {
  GET_NOTIFICATIONS,
  GET_UNREAD_NOTIFICATION_COUNT,
} from "../../graphql/queries";
import {
  ACCEPT_FRIEND_REQUEST,
  DECLINE_FRIEND_REQUEST,
  ACCEPT_CHAT_REQUEST,
  DECLINE_CHAT_REQUEST,
  MARK_NOTIFICATIONS_READ,
} from "../../graphql/mutations";

interface NotificationData {
  id: string;
  notificationType: string;
  actorId: string;
  actorUsername: string;
  actorPicture?: string;
  targetId?: string;
  read: boolean;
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

function notifText(type: string): string {
  switch (type) {
    case "friend_request": return "sent you a friend request.";
    case "post_like":      return "liked your post.";
    case "comment":        return "commented on your post.";
    case "comment_like":   return "liked your comment.";
    case "chat_request":   return "wants to chat with you.";
    case "new_message":    return "sent you a message.";
    default:               return "interacted with you.";
  }
}

function NotificationItem({
  notif,
  onAction,
}: {
  notif: NotificationData;
  onAction: () => void;
}) {
  const [accept, { loading: accepting }] = useMutation(ACCEPT_FRIEND_REQUEST, {
    variables: { userId: notif.actorId },
    onCompleted: onAction,
  });
  const [decline, { loading: declining }] = useMutation(DECLINE_FRIEND_REQUEST, {
    variables: { userId: notif.actorId },
    onCompleted: onAction,
  });
  const [acceptChat, { loading: acceptingChat }] = useMutation(ACCEPT_CHAT_REQUEST, {
    variables: { conversationId: notif.targetId },
    onCompleted: onAction,
  });
  const [declineChat, { loading: decliningChat }] = useMutation(DECLINE_CHAT_REQUEST, {
    variables: { conversationId: notif.targetId },
    onCompleted: onAction,
  });

  // Route the notification click target based on type
  let contentLink: string;
  if (notif.notificationType === "friend_request") {
    contentLink = `/profile/${notif.actorUsername}`;
  } else if (notif.notificationType === "chat_request" || notif.notificationType === "new_message") {
    // Open the specific conversation via the ?with= param
    contentLink = `/messages?with=${notif.actorId}`;
  } else {
    contentLink = notif.targetId ? `/post/${notif.targetId}` : `/profile/${notif.actorUsername}`;
  }

  return (
    <div className={`notif-item${notif.read ? "" : " notif-unread"}`}>
      <Link to={`/profile/${notif.actorUsername}`} className="notif-avatar-link">
        <img
          className="notif-avatar"
          src={notif.actorPicture ?? ""}
          alt={notif.actorUsername}
          onError={(e) => { (e.currentTarget as HTMLImageElement).style.opacity = "0.2"; }}
        />
      </Link>
      <div className="notif-body">
        <p className="notif-text">
          <Link to={`/profile/${notif.actorUsername}`} className="notif-actor">
            {notif.actorUsername}
          </Link>
          {" "}
          <Link to={contentLink} className="notif-content-link">
            {notifText(notif.notificationType)}
          </Link>
        </p>
        <span className="notif-time">{relativeTime(notif.createdAt)}</span>

        {notif.notificationType === "friend_request" && (
          <div className="notif-fr-actions">
            <button
              className="btn-accept-request"
              disabled={accepting || declining}
              onClick={() => accept()}
            >
              {accepting ? "…" : "Accept"}
            </button>
            <button
              className="btn-decline-request"
              disabled={accepting || declining}
              onClick={() => decline()}
            >
              {declining ? "…" : "Decline"}
            </button>
          </div>
        )}

        {notif.notificationType === "chat_request" && notif.targetId && (
          <div className="notif-fr-actions">
            <button
              className="btn-accept-request"
              disabled={acceptingChat || decliningChat}
              onClick={() => acceptChat()}
            >
              {acceptingChat ? "…" : "Accept"}
            </button>
            <button
              className="btn-decline-request"
              disabled={acceptingChat || decliningChat}
              onClick={() => declineChat()}
            >
              {decliningChat ? "…" : "Decline"}
            </button>
          </div>
        )}
      </div>
    </div>
  );
}

export default function NotificationBell() {
  const [open, setOpen] = useState(false);
  const wrapperRef = useRef<HTMLDivElement>(null);

  const { data: countData, refetch: refetchCount } = useQuery(
    GET_UNREAD_NOTIFICATION_COUNT,
    { pollInterval: 30_000 }
  );
  const unreadCount: number = countData?.getUnreadNotificationCount ?? 0;

  const {
    data: notifsData,
    loading: notifsLoading,
    refetch: refetchNotifs,
  } = useQuery(GET_NOTIFICATIONS, { skip: !open });

  const [markRead] = useMutation(MARK_NOTIFICATIONS_READ, {
    onCompleted: () => refetchCount(),
  });

  // Close on outside click
  useEffect(() => {
    if (!open) return;
    function handleOutside(e: MouseEvent) {
      if (wrapperRef.current && !wrapperRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    }
    document.addEventListener("mousedown", handleOutside);
    return () => document.removeEventListener("mousedown", handleOutside);
  }, [open]);

  function handleToggle() {
    if (open) {
      setOpen(false);
      return;
    }
    setOpen(true);
    if (unreadCount > 0) {
      markRead();
    }
  }

  function handleAction() {
    refetchNotifs();
    refetchCount();
  }

  const notifications: NotificationData[] = notifsData?.getNotifications ?? [];

  return (
    <div className="notif-bell-wrap" ref={wrapperRef}>
      <button
        className={`btn-bell${unreadCount > 0 ? " has-unread" : ""}`}
        onClick={handleToggle}
        aria-label="Notifications"
      >
        <span className="bell-icon">⚔</span>
        {unreadCount > 0 && (
          <span className="notif-badge">{unreadCount > 9 ? "9+" : unreadCount}</span>
        )}
      </button>

      {open && (
        <div className="notif-dropdown">
          <p className="notif-dropdown-header">Notifications</p>
          {notifsLoading ? (
            <p className="notif-empty">Loading…</p>
          ) : notifications.length === 0 ? (
            <p className="notif-empty">No notifications yet.</p>
          ) : (
            <div className="notif-list">
              {notifications.map((n) => (
                <NotificationItem key={n.id} notif={n} onAction={handleAction} />
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
