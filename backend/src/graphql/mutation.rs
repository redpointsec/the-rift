use async_graphql::{Context, Error, InputObject, Object, Result};
use mongodb::bson::{doc, DateTime};
use std::sync::Arc;

use crate::{
    auth,
    db::Db,
    graphql::types::{user_doc_to_gql, AuthPayload},
    models::user::UserDoc,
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

        if db
            .users
            .find_one(doc! { "username": &input.username })
            .await?
            .is_some()
        {
            return Err(Error::new("Username already taken"));
        }

        // VULN V-005: Cost factor 4 — minimum allowed, ~64x faster to crack than cost 10
        let password_hash = bcrypt::hash(&input.password, 4)
            .map_err(|e| Error::new(e.to_string()))?;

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
        let user_id = result
            .inserted_id
            .as_object_id()
            .unwrap()
            .to_hex();

        // VULN V-001/V-002: is_admin ends up signed into a JWT with a weak secret
        let token = auth::create_token(&user_id, &input.username, false);
        let user = user_doc_to_gql(user_doc, user_id);

        Ok(AuthPayload { token, user })
    }

    async fn login(&self, ctx: &Context<'_>, input: LoginInput) -> Result<AuthPayload> {
        let db = ctx.data::<Arc<Db>>()?;

        let user_doc = db
            .users
            .find_one(doc! { "username": &input.username })
            .await?
            .ok_or_else(|| Error::new("Invalid credentials"))?;

        let valid = bcrypt::verify(&input.password, &user_doc.password_hash)
            .map_err(|e| Error::new(e.to_string()))?;

        if !valid {
            return Err(Error::new("Invalid credentials"));
        }

        let user_id = user_doc.id.unwrap().to_hex();
        let token = auth::create_token(&user_id, &user_doc.username, user_doc.is_admin);
        let user = user_doc_to_gql(user_doc, user_id);

        Ok(AuthPayload { token, user })
    }
}
