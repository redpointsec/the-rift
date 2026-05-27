use async_graphql::{Context, Error, Object, Result};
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
}
