use async_graphql::SimpleObject;

use crate::models::user::UserDoc;

#[derive(SimpleObject, Clone)]
pub struct User {
    pub id: String,
    pub username: String,
    pub email: String,
    // VULN V-004: Hash exposed in schema — any caller can harvest and crack offline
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
        created_at: doc.created_at.to_rfc3339(),
    }
}
