use async_graphql::{Context, Error, InputObject, Object, Result, ID};
use mongodb::bson::{doc, DateTime, oid::ObjectId};
use std::sync::Arc;

use crate::{
    auth,
    db::Db,
    graphql::types::{format_dt, user_doc_to_gql, AuthPayload, Post, User},
    models::{friend::FriendDoc, post::PostDoc, user::UserDoc},
};

#[derive(InputObject)]
pub struct RegisterInput {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(InputObject)]
pub struct LoginInput {
    pub username: String,
    pub password: String,
}

pub struct MutationRoot;

#[Object]
impl MutationRoot {
    async fn register(&self, ctx: &Context<'_>, input: RegisterInput) -> Result<AuthPayload> {
        let db = ctx.data::<Arc<Db>>()?;
        if db.users.find_one(doc! { "username": &input.username }).await?.is_some() {
            return Err(Error::new("Username already taken"));
        }
        // VULN V-005: bcrypt cost 4
        let password_hash = bcrypt::hash(&input.password, 4).map_err(|e| Error::new(e.to_string()))?;
        let user_doc = UserDoc {
            id: None,
            username: input.username.clone(),
            email: input.email,
            password_hash,
            profile_picture: None,
            bio: None,
            is_private: true,
            is_admin: false,
            created_at: DateTime::now(),
        };
        let result = db.users.insert_one(&user_doc).await?;
        let user_id = result.inserted_id.as_object_id().unwrap().to_hex();
        let token = auth::create_token(&user_id, &input.username, false);
        Ok(AuthPayload { token, user: user_doc_to_gql(user_doc, user_id) })
    }

    async fn login(&self, ctx: &Context<'_>, input: LoginInput) -> Result<AuthPayload> {
        let db = ctx.data::<Arc<Db>>()?;
        let user_doc = db.users.find_one(doc! { "username": &input.username }).await?
            .ok_or_else(|| Error::new("Invalid credentials"))?;
        if !bcrypt::verify(&input.password, &user_doc.password_hash).map_err(|e| Error::new(e.to_string()))? {
            return Err(Error::new("Invalid credentials"));
        }
        let user_id = user_doc.id.unwrap().to_hex();
        let token = auth::create_token(&user_id, &user_doc.username, user_doc.is_admin);
        Ok(AuthPayload { token, user: user_doc_to_gql(user_doc, user_id) })
    }

    async fn update_bio(&self, ctx: &Context<'_>, bio: String) -> Result<User> {
        let claims = ctx.data::<crate::auth::Claims>().map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let uid = ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        db.users.update_one(doc! { "_id": &uid }, doc! { "$set": { "bio": &bio } }).await?;
        let updated = db.users.find_one(doc! { "_id": &uid }).await?.ok_or_else(|| Error::new("Not found"))?;
        let id = updated.id.unwrap().to_hex();
        Ok(user_doc_to_gql(updated, id))
    }

    async fn create_post(&self, ctx: &Context<'_>, content: String) -> Result<Post> {
        let claims = ctx.data::<crate::auth::Claims>().map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let author_oid = ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        let now = DateTime::now();
        let post_doc = PostDoc { id: None, author_id: author_oid, content: content.clone(), image_url: None, created_at: now };
        let result = db.posts.insert_one(&post_doc).await?;
        let post_id = result.inserted_id.as_object_id().unwrap().to_hex();
        let author = db.users.find_one(doc! { "_id": &author_oid }).await?.ok_or_else(|| Error::new("Not found"))?;
        Ok(Post {
            id: post_id,
            author_id: claims.sub.clone(),
            author_username: author.username,
            author_picture: author.profile_picture,
            content,
            image_url: None,
            created_at: format_dt(now),
        })
    }

    async fn add_friend(&self, ctx: &Context<'_>, user_id: ID) -> Result<bool> {
        let claims = ctx.data::<crate::auth::Claims>().map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let my_id = ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        let their_id = ObjectId::parse_str(user_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;
        if my_id == their_id { return Err(Error::new("Cannot add yourself")); }
        if db.friends.find_one(doc! { "from_user_id": &my_id, "to_user_id": &their_id }).await?.is_some() {
            return Ok(true);
        }
        let now = DateTime::now();
        db.friends.insert_many(vec![
            FriendDoc { id: None, from_user_id: my_id, to_user_id: their_id, status: "accepted".into(), created_at: now },
            FriendDoc { id: None, from_user_id: their_id, to_user_id: my_id, status: "accepted".into(), created_at: now },
        ]).await?;
        Ok(true)
    }

    async fn remove_friend(&self, ctx: &Context<'_>, user_id: ID) -> Result<bool> {
        let claims = ctx.data::<crate::auth::Claims>().map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let my_id = ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        let their_id = ObjectId::parse_str(user_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;
        db.friends.delete_many(doc! { "$or": [
            { "from_user_id": &my_id, "to_user_id": &their_id },
            { "from_user_id": &their_id, "to_user_id": &my_id },
        ]}).await?;
        Ok(true)
    }
}
