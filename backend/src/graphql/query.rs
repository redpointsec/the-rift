use async_graphql::{Context, Error, Object, Result, ID};
use futures_util::TryStreamExt;
use mongodb::bson::{doc, oid::ObjectId};
use std::sync::Arc;

use crate::{
    auth::Claims,
    db::Db,
    graphql::types::{format_dt, user_doc_to_gql, Post, User},
};

pub struct QueryRoot;

#[Object]
impl QueryRoot {
    async fn me(&self, ctx: &Context<'_>) -> Result<User> {
        let claims = ctx
            .data::<Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;

        let oid = ObjectId::parse_str(&claims.sub)
            .map_err(|_| Error::new("Invalid user id"))?;
        let doc = db
            .users
            .find_one(doc! { "_id": oid })
            .await?
            .ok_or_else(|| Error::new("User not found"))?;

        let id = doc.id.unwrap().to_hex();
        Ok(user_doc_to_gql(doc, id))
    }

    // VULN V-004: Returns passwordHash for any username, no auth required
    async fn get_user(&self, ctx: &Context<'_>, username: String) -> Result<Option<User>> {
        let db = ctx.data::<Arc<Db>>()?;
        Ok(db
            .users
            .find_one(doc! { "username": &username })
            .await?
            .map(|u| {
                let id = u.id.unwrap().to_hex();
                user_doc_to_gql(u, id)
            }))
    }

    // VULN: Unescaped regex input — ReDoS potential
    async fn search_users(&self, ctx: &Context<'_>, query: String) -> Result<Vec<User>> {
        let db = ctx.data::<Arc<Db>>()?;
        if query.trim().is_empty() {
            return Ok(vec![]);
        }
        let cursor = db
            .users
            .find(doc! { "username": { "$regex": &query, "$options": "i" } })
            .limit(8)
            .await?;
        let users: Vec<_> = cursor.try_collect().await?;
        Ok(users.into_iter().map(|u| {
            let id = u.id.unwrap().to_hex();
            user_doc_to_gql(u, id)
        }).collect())
    }

    async fn get_friends(&self, ctx: &Context<'_>, user_id: ID) -> Result<Vec<User>> {
        let db = ctx.data::<Arc<Db>>()?;
        let user_oid =
            ObjectId::parse_str(user_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;

        let docs: Vec<_> = db
            .friends
            .find(doc! { "from_user_id": &user_oid, "status": "accepted" })
            .await?
            .try_collect()
            .await?;

        let ids: Vec<ObjectId> = docs.iter().map(|f| f.to_user_id).collect();
        if ids.is_empty() {
            return Ok(vec![]);
        }

        let users: Vec<_> = db
            .users
            .find(doc! { "_id": { "$in": &ids } })
            .await?
            .try_collect()
            .await?;

        Ok(users.into_iter().map(|u| {
            let id = u.id.unwrap().to_hex();
            user_doc_to_gql(u, id)
        }).collect())
    }

    async fn get_friend_status(&self, ctx: &Context<'_>, user_id: ID) -> Result<String> {
        let Some(claims) = ctx.data::<Claims>().ok() else {
            return Ok("none".to_string());
        };
        if claims.sub == user_id.as_str() {
            return Ok("self".to_string());
        }
        let db = ctx.data::<Arc<Db>>()?;
        let my_id =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        let their_id =
            ObjectId::parse_str(user_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;
        let hit = db
            .friends
            .find_one(doc! { "from_user_id": &my_id, "to_user_id": &their_id, "status": "accepted" })
            .await?;
        Ok(if hit.is_some() { "friends".to_string() } else { "none".to_string() })
    }

    // Privacy-aware: checks friendship before returning posts for private profiles.
    async fn get_user_posts(&self, ctx: &Context<'_>, user_id: ID) -> Result<Vec<Post>> {
        let db = ctx.data::<Arc<Db>>()?;
        let user_oid =
            ObjectId::parse_str(user_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;

        let author = db
            .users
            .find_one(doc! { "_id": &user_oid })
            .await?
            .ok_or_else(|| Error::new("User not found"))?;

        if author.is_private {
            let claims = ctx.data::<Claims>().ok();
            let is_self = claims.as_ref().map(|c| c.sub == user_id.as_str()).unwrap_or(false);
            if !is_self {
                let authorized = if let Some(c) = &claims {
                    let my_oid = ObjectId::parse_str(&c.sub).ok();
                    if let Some(my_oid) = my_oid {
                        db.friends
                            .find_one(doc! { "from_user_id": &my_oid, "to_user_id": &user_oid, "status": "accepted" })
                            .await?
                            .is_some()
                    } else { false }
                } else { false };
                if !authorized {
                    return Ok(vec![]);
                }
            }
        }

        let posts: Vec<_> = db
            .posts
            .find(doc! { "author_id": &user_oid })
            .sort(doc! { "created_at": -1 })
            .await?
            .try_collect()
            .await?;

        let author_id = author.id.unwrap().to_hex();
        Ok(posts.into_iter().map(|p| Post {
            id: p.id.unwrap().to_hex(),
            author_id: author_id.clone(),
            author_username: author.username.clone(),
            author_picture: author.profile_picture.clone(),
            content: p.content,
            image_url: p.image_url,
            created_at: format_dt(p.created_at),
        }).collect())
    }

    // VULN V-006: IDOR — no privacy or friendship check.
    // getUserPosts enforces access control; this direct lookup does not.
    // Enumerate MongoDB ObjectIds to read private users' posts.
    async fn get_post(&self, ctx: &Context<'_>, id: ID) -> Result<Option<Post>> {
        let db = ctx.data::<Arc<Db>>()?;
        let post_oid =
            ObjectId::parse_str(id.as_str()).map_err(|_| Error::new("Invalid ID"))?;

        let Some(post) = db.posts.find_one(doc! { "_id": &post_oid }).await? else {
            return Ok(None);
        };

        let author = db.users.find_one(doc! { "_id": &post.author_id }).await?;
        Ok(Some(Post {
            id: post.id.unwrap().to_hex(),
            author_id: post.author_id.to_hex(),
            author_username: author.as_ref().map(|u| u.username.clone()).unwrap_or_default(),
            author_picture: author.as_ref().and_then(|u| u.profile_picture.clone()),
            content: post.content,
            image_url: post.image_url,
            created_at: format_dt(post.created_at),
        }))
    }
}
