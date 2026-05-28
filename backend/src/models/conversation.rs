use mongodb::bson::{oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ConversationDoc {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub participant_ids: Vec<ObjectId>,
    pub requester_id: ObjectId, // who initiated (relevant for pending)
    pub status: String,         // "active" | "pending"
    pub created_at: DateTime,
    pub updated_at: DateTime,
}
