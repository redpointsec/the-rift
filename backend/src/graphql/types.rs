use async_graphql::SimpleObject;
use chrono::{TimeZone, Utc};
use mongodb::bson::DateTime as BsonDateTime;

use crate::models::user::UserDoc;

pub fn format_dt(dt: BsonDateTime) -> String {
    Utc.timestamp_millis_opt(dt.timestamp_millis())
        .single()
        .unwrap_or_default()
        .to_rfc3339()
}

// ── User ─────────────────────────────────────────────────────────────────────

#[derive(SimpleObject, Clone)]
pub struct User {
    pub id: String,
    pub username: String,
    pub email: String,
    // VULN V-004: password hash exposed in schema
    pub password_hash: String,
    pub profile_picture: Option<String>,
    pub bio: Option<String>,
    pub is_private: bool,
    pub is_admin: bool,
    pub created_at: String,
}

#[derive(SimpleObject)]
pub struct AuthPayload {
    pub token: String,
    pub user: User,
}

pub fn user_doc_to_gql(doc: UserDoc, id: String) -> User {
    User {
        id,
        username: doc.username,
        email: doc.email,
        password_hash: doc.password_hash,
        profile_picture: doc.profile_picture,
        bio: doc.bio,
        is_private: doc.is_private,
        is_admin: doc.is_admin,
        created_at: format_dt(doc.created_at),
    }
}

// ── Post ─────────────────────────────────────────────────────────────────────

#[derive(SimpleObject, Clone)]
pub struct Post {
    pub id: String,
    pub author_id: String,
    pub author_username: String,
    pub author_picture: Option<String>,
    pub content: String,
    pub image_url: Option<String>,
    pub created_at: String,
    pub like_count: i64,
    pub liked_by_me: bool,
    pub comment_count: i64,
}

// ── Comment ──────────────────────────────────────────────────────────────────

#[derive(SimpleObject, Clone)]
pub struct Comment {
    pub id: String,
    pub post_id: String,
    pub author_id: String,
    pub author_username: String,
    pub author_picture: Option<String>,
    pub content: String,
    pub like_count: i64,
    pub liked_by_me: bool,
    pub created_at: String,
}

// ── Conversation ─────────────────────────────────────────────────────────────

#[derive(SimpleObject, Clone)]
pub struct Conversation {
    pub id: String,
    pub other_user_id: String,
    pub other_username: String,
    pub other_picture: Option<String>,
    pub status: String, // "active" | "pending"
    pub is_requester: bool,
    pub last_message: Option<String>,
    pub updated_at: String,
}

// ── ChatMessage ───────────────────────────────────────────────────────────────

#[derive(SimpleObject, Clone)]
pub struct ChatMessage {
    pub id: String,
    pub conversation_id: String,
    pub sender_id: String,
    pub sender_username: String,
    pub sender_picture: Option<String>,
    pub content: String,
    pub created_at: String,
}

// ── Notification ─────────────────────────────────────────────────────────────

#[derive(SimpleObject, Clone)]
pub struct Notification {
    pub id: String,
    pub notification_type: String,
    pub actor_id: String,
    pub actor_username: String,
    pub actor_picture: Option<String>,
    pub target_id: Option<String>,
    pub read: bool,
    pub created_at: String,
}
