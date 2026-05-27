use mongodb::bson::{oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NotificationDoc {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub recipient_id: ObjectId,
    pub actor_id: ObjectId,
    pub notification_type: String, // "friend_request" | "post_like" | "comment" | "comment_like"
    pub target_id: Option<ObjectId>,
    pub read: bool,
    pub created_at: DateTime,
}
