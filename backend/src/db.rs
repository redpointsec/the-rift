use mongodb::{Collection, Database};

use crate::models::{friend::FriendDoc, post::PostDoc, user::UserDoc};

pub struct Db {
    pub users: Collection<UserDoc>,
    pub posts: Collection<PostDoc>,
    pub friends: Collection<FriendDoc>,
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
    })
}
