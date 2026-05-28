import { useEffect, useRef, useState } from "react";
import { Link, useNavigate } from "react-router-dom";
import { useMutation, useQuery } from "@apollo/client";
import { ME, GET_CONVERSATIONS, GET_MESSAGES, GET_FRIENDS } from "../../graphql/queries";
import { ACCEPT_CHAT_REQUEST, DECLINE_CHAT_REQUEST, START_CHAT } from "../../graphql/mutations";

// ── Types ─────────────────────────────────────────────────────────────────────

interface Conversation {
  id: string;
  otherUserId: string;
  otherUsername: string;
  otherPicture?: string;
  status: string;   // "active" | "pending"
  isRequester: boolean;
  lastMessage?: string;
  updatedAt: string;
}

interface WsMessage {
  id: string;
  conversationId: string;
  senderId: string;
  senderUsername: string;
  senderPicture?: string;
  content: string;
  createdAt: string;
}

interface Friend {
  id: string;
  username: string;
  profilePicture?: string;
}

// ── Friend picker (new conversation) ─────────────────────────────────────────

function FriendPicker({
  myId,
  onSelect,
}: {
  myId: string;
  onSelect: (friendId: string) => void;
}) {
  const [query, setQuery] = useState("");
  const [open, setOpen] = useState(false);
  const wrapRef = useRef<HTMLDivElement>(null);

  const { data } = useQuery(GET_FRIENDS, {
    variables: { userId: myId },
    skip: !myId,
  });
  const friends: Friend[] = data?.getFriends ?? [];

  const filtered = query.trim()
    ? friends.filter((f) =>
        f.username.toLowerCase().includes(query.toLowerCase())
      )
    : friends;

  // Close on outside click
  useEffect(() => {
    if (!open) return;
    function handler(e: MouseEvent) {
      if (wrapRef.current && !wrapRef.current.contains(e.target as Node)) {
        setOpen(false);
        setQuery("");
      }
    }
    document.addEventListener("mousedown", handler);
    return () => document.removeEventListener("mousedown", handler);
  }, [open]);

  return (
    <div className="friend-picker-wrap" ref={wrapRef}>
      <input
        className="friend-picker-input"
        placeholder="Search friends to chat…"
        value={query}
        onChange={(e) => setQuery(e.target.value)}
        onFocus={() => setOpen(true)}
      />
      {open && (
        <div className="friend-picker-dropdown">
          {filtered.length === 0 ? (
            <p className="friend-picker-empty">
              {friends.length === 0 ? "No friends yet." : "No match."}
            </p>
          ) : (
            filtered.map((f) => (
              <div
                key={f.id}
                className="friend-picker-item"
                onMouseDown={() => {
                  setOpen(false);
                  setQuery("");
                  onSelect(f.id);
                }}
              >
                {f.profilePicture ? (
                  <img
                    className="friend-picker-avatar"
                    src={f.profilePicture}
                    alt={f.username}
                    onError={(e) => {
                      (e.currentTarget as HTMLImageElement).style.opacity = "0.2";
                    }}
                  />
                ) : (
                  <div className="friend-picker-avatar-placeholder">
                    {f.username[0]?.toUpperCase()}
                  </div>
                )}
                <span className="friend-picker-name">{f.username}</span>
              </div>
            ))
          )}
        </div>
      )}
    </div>
  );
}

// ── MessagesPage ──────────────────────────────────────────────────────────────

export default function MessagesPage() {
  const navigate = useNavigate();
  const { data: meData } = useQuery(ME);
  const myId: string | undefined = meData?.me?.id;

  const [selectedConvId, setSelectedConvId] = useState<string | null>(null);
  // Live messages for the open conversation (seeded from GQL, updated via WS)
  const [liveMessages, setLiveMessages] = useState<WsMessage[]>([]);
  const [input, setInput] = useState("");

  const wsRef = useRef<WebSocket | null>(null);
  const bottomRef = useRef<HTMLDivElement>(null);

  // ── Conversation list ───────────────────────────────────────────────────────
  const {
    data: convsData,
    loading: convsLoading,
    refetch: refetchConvs,
  } = useQuery(GET_CONVERSATIONS, { pollInterval: 8_000 });

  const conversations: Conversation[] = convsData?.getConversations ?? [];
  const selectedConv = conversations.find((c) => c.id === selectedConvId) ?? null;
  const isPendingRecipient =
    selectedConv?.status === "pending" && !selectedConv.isRequester;

  // ── Message history (GraphQL) ───────────────────────────────────────────────
  const { data: msgsData } = useQuery(GET_MESSAGES, {
    variables: { conversationId: selectedConvId },
    skip: !selectedConvId,
  });

  // Reset messages when switching conversation
  useEffect(() => {
    setLiveMessages([]);
  }, [selectedConvId]);

  // Seed liveMessages when history loads (after reset clears them)
  useEffect(() => {
    if (!msgsData?.getMessages) return;
    setLiveMessages(
      msgsData.getMessages.map((m: any) => ({
        id: m.id,
        conversationId: m.conversationId,
        senderId: m.senderId,
        senderUsername: m.senderUsername,
        senderPicture: m.senderPicture,
        content: m.content,
        createdAt: m.createdAt,
      }))
    );
  }, [msgsData]);

  // ── Chat mutations ──────────────────────────────────────────────────────────
  const [acceptChat] = useMutation(ACCEPT_CHAT_REQUEST, {
    onCompleted: () => refetchConvs(),
  });
  const [declineChat] = useMutation(DECLINE_CHAT_REQUEST, {
    onCompleted: () => {
      setSelectedConvId(null);
      refetchConvs();
    },
  });

  const [startChat] = useMutation(START_CHAT);

  async function openChatWith(friendId: string) {
    try {
      const result = await startChat({ variables: { userId: friendId } });
      const conv = result.data?.startChat;
      if (conv?.id) {
        await refetchConvs();
        setSelectedConvId(conv.id);
      }
    } catch (e) {
      console.error("startChat failed:", e);
    }
  }

  // ── WebSocket ───────────────────────────────────────────────────────────────
  // VULN V-009: The JWT is passed as a URL query-parameter.
  // It will appear in: nginx/Apache access logs, browser history, and any
  // proxy logs — giving an attacker with log-read access a free session hijack.
  useEffect(() => {
    const token = localStorage.getItem("auth_token");
    if (!token) return;

    const ws = new WebSocket(`ws://localhost:3000/ws?token=${token}`);
    wsRef.current = ws;

    ws.onmessage = (event) => {
      try {
        const msg = JSON.parse(event.data as string);
        if (msg.type === "message") {
          const incoming: WsMessage = {
            id: msg.id,
            conversationId: msg.conversation_id,
            senderId: msg.sender_id,
            senderUsername: msg.sender_username,
            content: msg.content,
            createdAt: msg.created_at,
          };
          // Only append to the live feed if it belongs to the open conversation
          setSelectedConvId((cur) => {
            if (cur === msg.conversation_id) {
              setLiveMessages((prev) =>
                prev.some((m) => m.id === msg.id) ? prev : [...prev, incoming]
              );
            }
            return cur;
          });
          refetchConvs();
        }
      } catch (_) {}
    };

    ws.onerror = () => {};

    return () => {
      ws.close();
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Auto-scroll to bottom when new messages arrive
  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [liveMessages]);

  // ── Send ────────────────────────────────────────────────────────────────────
  function sendMessage() {
    if (!input.trim() || !selectedConvId || !wsRef.current) return;
    if (wsRef.current.readyState !== WebSocket.OPEN) return;

    wsRef.current.send(
      JSON.stringify({
        type: "send_message",
        conversation_id: selectedConvId,
        content: input.trim(),
      })
    );
    setInput("");
  }

  // ── Render ──────────────────────────────────────────────────────────────────
  return (
    <div className="messages-page">
      {/* Left sidebar — conversation list */}
      <div className="conv-list">
        <div className="conv-list-header">
          <h2 className="conv-list-title">Messages</h2>
          <button className="btn-back conv-back" onClick={() => navigate(-1)}>
            ← Back
          </button>
        </div>

        {/* Friend search — start new conversation */}
        {myId && (
          <div className="conv-new-chat">
            <FriendPicker myId={myId} onSelect={openChatWith} />
          </div>
        )}

        {convsLoading && conversations.length === 0 ? (
          <p className="conv-empty">Loading…</p>
        ) : conversations.length === 0 ? (
          <p className="conv-empty">
            No conversations yet.<br />
            Search for a friend above to start one.
          </p>
        ) : (
          conversations.map((c) => (
            <div
              key={c.id}
              className={`conv-item${c.id === selectedConvId ? " active" : ""}${c.status === "pending" ? " pending" : ""}`}
              onClick={() => setSelectedConvId(c.id)}
            >
              <div className="conv-avatar-wrap">
                {c.otherPicture ? (
                  <img
                    className="conv-avatar"
                    src={c.otherPicture}
                    alt={c.otherUsername}
                    onError={(e) => {
                      (e.currentTarget as HTMLImageElement).style.opacity = "0.2";
                    }}
                  />
                ) : (
                  <div className="conv-avatar-placeholder">
                    {c.otherUsername[0]?.toUpperCase()}
                  </div>
                )}
                {c.status === "pending" && (
                  <span className="conv-pending-dot" title="Pending" />
                )}
              </div>
              <div className="conv-meta">
                <span className="conv-username">{c.otherUsername}</span>
                {c.status === "pending" && (
                  <span className="conv-status-badge">
                    {c.isRequester ? "Pending" : "Request"}
                  </span>
                )}
                {c.lastMessage && (
                  <span className="conv-preview">{c.lastMessage}</span>
                )}
              </div>
            </div>
          ))
        )}
      </div>

      {/* Right panel — message thread */}
      <div className="chat-panel">
        {!selectedConvId ? (
          <div className="chat-empty">Select a conversation to start chatting.</div>
        ) : (
          <>
            {/* Chat header */}
            <div className="chat-header">
              <Link
                to={`/profile/${selectedConv?.otherUsername}`}
                className="chat-partner-link"
              >
                {selectedConv?.otherUsername}
              </Link>
              {selectedConv?.status === "pending" && (
                <span className="chat-status-badge">
                  {selectedConv.isRequester ? "Awaiting acceptance…" : "Chat Request"}
                </span>
              )}
            </div>

            {/* Pending-request accept/decline prompt */}
            {isPendingRecipient ? (
              <div className="chat-request-prompt">
                <p className="chat-request-text">
                  <strong>{selectedConv?.otherUsername}</strong> wants to chat with you.
                </p>
                <div className="chat-request-actions">
                  <button
                    className="btn-accept-request"
                    onClick={() =>
                      acceptChat({ variables: { conversationId: selectedConvId } })
                    }
                  >
                    Accept
                  </button>
                  <button
                    className="btn-decline-request"
                    onClick={() =>
                      declineChat({ variables: { conversationId: selectedConvId } })
                    }
                  >
                    Decline
                  </button>
                </div>
              </div>
            ) : (
              <>
                {/* Message bubbles */}
                <div className="chat-messages">
                  {liveMessages.map((m) => (
                    <div
                      key={m.id}
                      className={`chat-bubble${m.senderId === myId ? " mine" : " theirs"}`}
                    >
                      {m.senderId !== myId && (
                        <span className="bubble-sender">{m.senderUsername}</span>
                      )}
                      {/* VULN V-011: content rendered with dangerouslySetInnerHTML
                          so that HTML/JS injected by a malicious sender executes in
                          the victim's browser — stored XSS via WebSocket. */}
                      <span
                        className="bubble-text"
                        // eslint-disable-next-line react/no-danger
                        dangerouslySetInnerHTML={{ __html: m.content }}
                      />
                      <span className="bubble-time">
                        {new Date(m.createdAt).toLocaleTimeString([], {
                          hour: "2-digit",
                          minute: "2-digit",
                        })}
                      </span>
                    </div>
                  ))}
                  <div ref={bottomRef} />
                </div>

                {/* Input row */}
                <div className="chat-input-row">
                  <input
                    className="chat-input"
                    value={input}
                    onChange={(e) => setInput(e.target.value)}
                    onKeyDown={(e) => {
                      if (e.key === "Enter" && !e.shiftKey) {
                        e.preventDefault();
                        sendMessage();
                      }
                    }}
                    placeholder="Send a message…"
                  />
                  <button className="btn-send" onClick={sendMessage}>
                    Send
                  </button>
                </div>
              </>
            )}
          </>
        )}
      </div>
    </div>
  );
}
