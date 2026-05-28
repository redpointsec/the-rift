use mongodb::{Collection, Database};

use crate::models::{
    comment::CommentDoc, conversation::ConversationDoc, friend::FriendDoc, like::LikeDoc,
    message::MessageDoc, notification::NotificationDoc, post::PostDoc, user::UserDoc,
};

pub struct Db {
    pub users: Collection<UserDoc>,
    pub posts: Collection<PostDoc>,
    pub friends: Collection<FriendDoc>,
    pub comments: Collection<CommentDoc>,
    pub likes: Collection<LikeDoc>,
    pub notifications: Collection<NotificationDoc>,
    pub conversations: Collection<ConversationDoc>,
    pub messages: Collection<MessageDoc>,
}

pub async fn connect() -> Result<Db, mongodb::error::Error> {
    let uri = std::env::var("MONGODB_URI")
        .unwrap_or_else(|_| "mongodb://localhost:27017".to_string());

    let client = mongodb::Client::with_uri_str(&uri).await?;
    let db: Database = client.database("social_app");

    Ok(Db {
        users: db.collection("users"),
        posts: db.collection("posts"),
        friends: db.collection("friends"),
        comments: db.collection("comments"),
        likes: db.collection("likes"),
        notifications: db.collection("notifications"),
        conversations: db.collection("conversations"),
        messages: db.collection("messages"),
    })
}
