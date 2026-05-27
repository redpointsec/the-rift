use async_graphql::{Context, Error, Object, Result, ID};
use futures_util::TryStreamExt;
use mongodb::bson::{doc, oid::ObjectId};
use std::sync::Arc;

use crate::{
    auth::Claims,
    db::Db,
    graphql::types::{user_doc_to_gql, User},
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

    // VULN V-004: Returns passwordHash for any username — no auth required
    async fn get_user(&self, ctx: &Context<'_>, username: String) -> Result<Option<User>> {
        let db = ctx.data::<Arc<Db>>()?;

        let result = db
            .users
            .find_one(doc! { "username": &username })
            .await?;

        Ok(result.map(|u| {
            let id = u.id.unwrap().to_hex();
            user_doc_to_gql(u, id)
        }))
    }

    // VULN: Unescaped regex from user input — potential ReDoS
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
        Ok(users
            .into_iter()
            .map(|u| {
                let id = u.id.unwrap().to_hex();
                user_doc_to_gql(u, id)
            })
            .collect())
    }

    async fn get_friends(&self, ctx: &Context<'_>, user_id: ID) -> Result<Vec<User>> {
        let db = ctx.data::<Arc<Db>>()?;
        let user_oid =
            ObjectId::parse_str(user_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;

        let friend_cursor = db
            .friends
            .find(doc! { "from_user_id": &user_oid, "status": "accepted" })
            .await?;

        let friend_docs: Vec<_> = friend_cursor.try_collect().await?;
        let friend_ids: Vec<ObjectId> = friend_docs.iter().map(|f| f.to_user_id).collect();

        if friend_ids.is_empty() {
            return Ok(vec![]);
        }

        let user_cursor = db
            .users
            .find(doc! { "_id": { "$in": &friend_ids } })
            .await?;

        let users: Vec<_> = user_cursor.try_collect().await?;
        Ok(users
            .into_iter()
            .map(|u| {
                let id = u.id.unwrap().to_hex();
                user_doc_to_gql(u, id)
            })
            .collect())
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

        let existing = db
            .friends
            .find_one(doc! {
                "from_user_id": &my_id,
                "to_user_id": &their_id,
                "status": "accepted",
            })
            .await?;

        Ok(if existing.is_some() {
            "friends".to_string()
        } else {
            "none".to_string()
        })
    }
}
