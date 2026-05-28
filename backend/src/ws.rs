// ── WebSocket chat handler ────────────────────────────────────────────────────
//
// Intentional vulnerabilities (for pen-test practice):
//   V-009 — Token passed as URL query param; leaked into server access logs,
//            browser history, and any intermediate proxy logs.
//   V-011 — Message content stored and broadcast without any sanitisation;
//            XSS / HTML-injection payloads are persisted verbatim.
//   V-012 — No participant check in send_message; any authenticated user who
//            knows a conversation ObjectId can inject messages into it.

use axum::extract::ws::{Message, WebSocket};
use chrono::{TimeZone, Utc};
use futures_util::{SinkExt, StreamExt};
use mongodb::bson::{doc, DateTime, oid::ObjectId};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::{mpsc, Mutex};

use crate::{
    auth::Claims,
    db::Db,
    models::{message::MessageDoc, notification::NotificationDoc},
};

// ── Shared state ──────────────────────────────────────────────────────────────

/// Map of connected user ObjectIds → unbounded channel senders.
/// The sender is used to push outbound messages to a specific user's WS connection.
pub type ConnectedUsers = Arc<Mutex<HashMap<ObjectId, mpsc::UnboundedSender<String>>>>;

#[derive(Clone)]
pub struct WsState {
    pub db: Arc<Db>,
    pub connected: ConnectedUsers,
}

// ── Query-param struct (intentional VULN V-009) ───────────────────────────────

#[derive(Deserialize)]
pub struct WsQuery {
    /// VULN V-009: JWT passed in the URL rather than via a header or the
    /// Sec-WebSocket-Protocol mechanism.  This means the token appears in:
    ///   - web-server access logs (nginx, Apache, CDN logs)
    ///   - browser history
    ///   - Referer headers sent to third-party domains
    ///   - proxy / MITM logs
    /// An attacker with read access to any of those can silently hijack sessions.
    pub token: Option<String>,
}

// ── Wire formats ──────────────────────────────────────────────────────────────

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ClientMsg {
    SendMessage {
        conversation_id: String,
        content: String,
    },
    Ping,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ServerMsg {
    Message {
        id: String,
        conversation_id: String,
        sender_id: String,
        sender_username: String,
        content: String,
        created_at: String,
    },
    Pong,
}

// ── Entry point (called from main.rs after WebSocketUpgrade) ──────────────────

pub async fn handle_socket(socket: WebSocket, claims: Option<Claims>, state: WsState) {
    let Some(claims) = claims else {
        // No valid token — close the connection without explanation.
        return;
    };

    let Ok(user_oid) = ObjectId::parse_str(&claims.sub) else {
        return;
    };

    let (mut sink, mut stream) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<String>();

    // Register so other participants can route messages to this connection.
    state.connected.lock().await.insert(user_oid, tx);

    let state_clone = state.clone();
    let username = claims.username.clone();

    // Task A: drain the inbound channel and write to the WebSocket sink.
    let mut forward_task = tokio::spawn(async move {
        while let Some(text) = rx.recv().await {
            if sink.send(Message::Text(text.into())).await.is_err() {
                break;
            }
        }
    });

    // Task B: read frames from the client and dispatch them.
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = stream.next().await {
            match msg {
                Message::Text(text) => {
                    dispatch(text.as_str(), user_oid, &username, &state_clone).await;
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
        // Unregister when the client disconnects.
        state_clone.connected.lock().await.remove(&user_oid);
    });

    // Whichever task exits first, abort the other.
    tokio::select! {
        _ = &mut forward_task => recv_task.abort(),
        _ = &mut recv_task  => forward_task.abort(),
    }
}

// ── Message dispatch ──────────────────────────────────────────────────────────

async fn dispatch(raw: &str, sender_oid: ObjectId, username: &str, state: &WsState) {
    match serde_json::from_str::<ClientMsg>(raw) {
        Ok(ClientMsg::SendMessage { conversation_id, content }) => {
            send_message(sender_oid, username, conversation_id, content, state).await;
        }
        Ok(ClientMsg::Ping) => {
            let pong = serde_json::to_string(&ServerMsg::Pong).unwrap_or_default();
            if let Some(tx) = state.connected.lock().await.get(&sender_oid) {
                let _ = tx.send(pong);
            }
        }
        Err(_) => {} // silently ignore malformed frames
    }
}

// ── Core send logic ───────────────────────────────────────────────────────────

async fn send_message(
    sender_oid: ObjectId,
    sender_username: &str,
    conversation_id: String,
    content: String, // VULN V-011: stored as-is — XSS payloads survive into the DB
    state: &WsState,
) {
    let Ok(conv_oid) = ObjectId::parse_str(&conversation_id) else {
        return;
    };

    // VULN V-012: No check that `sender_oid` is actually a participant of this
    // conversation.  Any authenticated WebSocket client who can guess/enumerate
    // a valid conversation ObjectId can inject messages into it.
    let Ok(Some(conv)) = state
        .db
        .conversations
        .find_one(doc! { "_id": &conv_oid })
        .await
    else {
        return;
    };

    let now = DateTime::now();

    let Ok(result) = state
        .db
        .messages
        .insert_one(MessageDoc {
            id: None,
            conversation_id: conv_oid,
            sender_id: sender_oid,
            content: content.clone(), // VULN V-011
            created_at: now,
        })
        .await
    else {
        return;
    };
    let msg_id = result.inserted_id.as_object_id().unwrap().to_hex();

    // Bump conversation's updated_at for the inbox sort order.
    let _ = state
        .db
        .conversations
        .update_one(
            doc! { "_id": &conv_oid },
            doc! { "$set": { "updated_at": now } },
        )
        .await;

    let created_at = Utc
        .timestamp_millis_opt(now.timestamp_millis())
        .single()
        .unwrap_or_default()
        .to_rfc3339();

    let Ok(outgoing) = serde_json::to_string(&ServerMsg::Message {
        id: msg_id,
        conversation_id,
        sender_id: sender_oid.to_hex(),
        sender_username: sender_username.to_string(),
        content,
        created_at,
    }) else {
        return;
    };

    // Broadcast to every participant who currently has an open WS connection.
    // Simultaneously collect participants who are NOT connected so we can
    // create a bell notification for them.
    let offline: Vec<ObjectId> = {
        let connected = state.connected.lock().await;
        let mut offline = Vec::new();
        for pid in &conv.participant_ids {
            if let Some(tx) = connected.get(pid) {
                let _ = tx.send(outgoing.clone());
            } else if *pid != sender_oid {
                // Participant has no open WS — they'll miss the live message.
                offline.push(*pid);
            }
        }
        offline
        // MutexGuard dropped here before any async work.
    };

    // Create a bell notification for each offline participant.
    // Deduplicated per (recipient, sender, conversation) so the badge increments
    // at most once per unread session — not once per message.
    for pid in offline {
        let already_unread = state
            .db
            .notifications
            .find_one(doc! {
                "recipient_id": &pid,
                "actor_id": &sender_oid,
                "notification_type": "new_message",
                "target_id": &conv_oid,
                "read": false,
            })
            .await
            .ok()
            .flatten()
            .is_some();

        if !already_unread {
            let _ = state
                .db
                .notifications
                .insert_one(NotificationDoc {
                    id: None,
                    recipient_id: pid,
                    actor_id: sender_oid,
                    notification_type: "new_message".into(),
                    target_id: Some(conv_oid),
                    read: false,
                    created_at: now,
                })
                .await;
        }
    }
}
