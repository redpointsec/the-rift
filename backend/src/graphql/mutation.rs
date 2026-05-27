use async_graphql::{Context, Error, InputObject, Object, Result, ID};
use futures_util::TryStreamExt;
use mongodb::bson::{doc, DateTime, oid::ObjectId};
use std::sync::Arc;

use crate::{
    auth,
    db::Db,
    graphql::types::{format_dt, user_doc_to_gql, AuthPayload, Comment, Post, User},
    models::{
        comment::CommentDoc, friend::FriendDoc, like::LikeDoc, notification::NotificationDoc,
        post::PostDoc, user::UserDoc,
    },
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

// ── Notification helper ───────────────────────────────────────────────────────

async fn create_notification(
    db: &Db,
    recipient_id: ObjectId,
    actor_id: ObjectId,
    notification_type: &str,
    target_id: Option<ObjectId>,
) -> Result<()> {
    // Deduplicate: one notification per (recipient, actor, type, target)
    let mut filter = doc! {
        "recipient_id": &recipient_id,
        "actor_id": &actor_id,
        "notification_type": notification_type,
    };
    if let Some(tid) = &target_id {
        filter.insert("target_id", tid);
    }
    if db.notifications.find_one(filter).await?.is_some() {
        return Ok(());
    }
    db.notifications
        .insert_one(NotificationDoc {
            id: None,
            recipient_id,
            actor_id,
            notification_type: notification_type.into(),
            target_id,
            read: false,
            created_at: DateTime::now(),
        })
        .await?;
    Ok(())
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
        // VULN V-005: bcrypt cost 4
        let password_hash =
            bcrypt::hash(&input.password, 4).map_err(|e| Error::new(e.to_string()))?;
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
        Ok(AuthPayload {
            token,
            user: user_doc_to_gql(user_doc, user_id),
        })
    }

    async fn login(&self, ctx: &Context<'_>, input: LoginInput) -> Result<AuthPayload> {
        let db = ctx.data::<Arc<Db>>()?;
        let user_doc = db
            .users
            .find_one(doc! { "username": &input.username })
            .await?
            .ok_or_else(|| Error::new("Invalid credentials"))?;
        if !bcrypt::verify(&input.password, &user_doc.password_hash)
            .map_err(|e| Error::new(e.to_string()))?
        {
            return Err(Error::new("Invalid credentials"));
        }
        let user_id = user_doc.id.unwrap().to_hex();
        let token = auth::create_token(&user_id, &user_doc.username, user_doc.is_admin);
        Ok(AuthPayload {
            token,
            user: user_doc_to_gql(user_doc, user_id),
        })
    }

    async fn update_bio(&self, ctx: &Context<'_>, bio: String) -> Result<User> {
        let claims = ctx
            .data::<crate::auth::Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let uid = ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        db.users
            .update_one(doc! { "_id": &uid }, doc! { "$set": { "bio": &bio } })
            .await?;
        let updated = db
            .users
            .find_one(doc! { "_id": &uid })
            .await?
            .ok_or_else(|| Error::new("Not found"))?;
        let id = updated.id.unwrap().to_hex();
        Ok(user_doc_to_gql(updated, id))
    }

    async fn create_post(&self, ctx: &Context<'_>, content: String) -> Result<Post> {
        let claims = ctx
            .data::<crate::auth::Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let author_oid =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        let now = DateTime::now();
        let post_doc = PostDoc {
            id: None,
            author_id: author_oid,
            content: content.clone(),
            image_url: None,
            created_at: now,
        };
        let result = db.posts.insert_one(&post_doc).await?;
        let post_id = result.inserted_id.as_object_id().unwrap().to_hex();
        let author = db
            .users
            .find_one(doc! { "_id": &author_oid })
            .await?
            .ok_or_else(|| Error::new("Not found"))?;
        Ok(Post {
            id: post_id,
            author_id: claims.sub.clone(),
            author_username: author.username,
            author_picture: author.profile_picture,
            content,
            image_url: None,
            created_at: format_dt(now),
            like_count: 0,
            liked_by_me: false,
            comment_count: 0,
        })
    }

    async fn delete_post(&self, ctx: &Context<'_>, post_id: ID) -> Result<bool> {
        let claims = ctx
            .data::<crate::auth::Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let user_oid =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        let post_oid =
            ObjectId::parse_str(post_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;

        let post = db
            .posts
            .find_one(doc! { "_id": &post_oid })
            .await?
            .ok_or_else(|| Error::new("Post not found"))?;
        if post.author_id != user_oid {
            return Err(Error::new("Not authorized"));
        }

        let comment_ids: Vec<ObjectId> = db
            .comments
            .find(doc! { "post_id": &post_oid })
            .await?
            .try_collect::<Vec<CommentDoc>>()
            .await?
            .into_iter()
            .filter_map(|c| c.id)
            .collect();

        db.posts.delete_one(doc! { "_id": &post_oid }).await?;
        db.comments.delete_many(doc! { "post_id": &post_oid }).await?;
        db.likes
            .delete_many(doc! { "target_id": &post_oid, "target_type": "post" })
            .await?;
        db.notifications
            .delete_many(doc! { "target_id": &post_oid })
            .await?;
        if !comment_ids.is_empty() {
            db.likes
                .delete_many(
                    doc! { "target_id": { "$in": &comment_ids }, "target_type": "comment" },
                )
                .await?;
            db.notifications
                .delete_many(doc! { "target_id": { "$in": &comment_ids } })
                .await?;
        }

        Ok(true)
    }

    // Sends a friend request (pending — not auto-accepted)
    async fn add_friend(&self, ctx: &Context<'_>, user_id: ID) -> Result<bool> {
        let claims = ctx
            .data::<crate::auth::Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let my_id =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        let their_id =
            ObjectId::parse_str(user_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;
        if my_id == their_id {
            return Err(Error::new("Cannot add yourself"));
        }
        if db
            .friends
            .find_one(doc! { "from_user_id": &my_id, "to_user_id": &their_id })
            .await?
            .is_some()
        {
            return Ok(true);
        }
        db.friends
            .insert_one(FriendDoc {
                id: None,
                from_user_id: my_id,
                to_user_id: their_id,
                status: "pending".into(),
                created_at: DateTime::now(),
            })
            .await?;

        create_notification(&db, their_id, my_id, "friend_request", None).await?;

        Ok(true)
    }

    async fn accept_friend_request(&self, ctx: &Context<'_>, user_id: ID) -> Result<bool> {
        let claims = ctx
            .data::<crate::auth::Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let my_id =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        let their_id =
            ObjectId::parse_str(user_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;

        let result = db
            .friends
            .update_one(
                doc! { "from_user_id": &their_id, "to_user_id": &my_id, "status": "pending" },
                doc! { "$set": { "status": "accepted" } },
            )
            .await?;

        if result.matched_count == 0 {
            return Err(Error::new("No pending request found"));
        }

        db.friends
            .insert_one(FriendDoc {
                id: None,
                from_user_id: my_id,
                to_user_id: their_id,
                status: "accepted".into(),
                created_at: DateTime::now(),
            })
            .await?;

        // Dismiss the friend_request notification
        db.notifications
            .delete_one(
                doc! { "recipient_id": &my_id, "actor_id": &their_id, "notification_type": "friend_request" },
            )
            .await?;

        Ok(true)
    }

    async fn decline_friend_request(&self, ctx: &Context<'_>, user_id: ID) -> Result<bool> {
        let claims = ctx
            .data::<crate::auth::Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let my_id =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        let their_id =
            ObjectId::parse_str(user_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;

        db.friends
            .delete_one(
                doc! { "from_user_id": &their_id, "to_user_id": &my_id, "status": "pending" },
            )
            .await?;

        // Dismiss the friend_request notification
        db.notifications
            .delete_one(
                doc! { "recipient_id": &my_id, "actor_id": &their_id, "notification_type": "friend_request" },
            )
            .await?;

        Ok(true)
    }

    async fn remove_friend(&self, ctx: &Context<'_>, user_id: ID) -> Result<bool> {
        let claims = ctx
            .data::<crate::auth::Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let my_id =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        let their_id =
            ObjectId::parse_str(user_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;
        db.friends
            .delete_many(doc! { "$or": [
                { "from_user_id": &my_id, "to_user_id": &their_id },
                { "from_user_id": &their_id, "to_user_id": &my_id },
            ]})
            .await?;
        Ok(true)
    }

    async fn mark_notifications_read(&self, ctx: &Context<'_>) -> Result<bool> {
        let claims = ctx
            .data::<crate::auth::Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let recipient_oid =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;

        db.notifications
            .update_many(
                doc! { "recipient_id": &recipient_oid, "read": false },
                doc! { "$set": { "read": true } },
            )
            .await?;
        Ok(true)
    }

    async fn like_post(&self, ctx: &Context<'_>, post_id: ID) -> Result<bool> {
        let claims = ctx
            .data::<crate::auth::Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let user_oid =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        let post_oid =
            ObjectId::parse_str(post_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;

        if db
            .likes
            .find_one(
                doc! { "user_id": &user_oid, "target_id": &post_oid, "target_type": "post" },
            )
            .await?
            .is_some()
        {
            return Ok(true);
        }

        let post = db
            .posts
            .find_one(doc! { "_id": &post_oid })
            .await?
            .ok_or_else(|| Error::new("Post not found"))?;

        db.likes
            .insert_one(LikeDoc {
                id: None,
                user_id: user_oid,
                target_id: post_oid,
                target_type: "post".into(),
                created_at: DateTime::now(),
            })
            .await?;

        if post.author_id != user_oid {
            create_notification(&db, post.author_id, user_oid, "post_like", Some(post_oid))
                .await?;
        }

        Ok(true)
    }

    async fn unlike_post(&self, ctx: &Context<'_>, post_id: ID) -> Result<bool> {
        let claims = ctx
            .data::<crate::auth::Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let user_oid =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        let post_oid =
            ObjectId::parse_str(post_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;

        db.likes
            .delete_one(
                doc! { "user_id": &user_oid, "target_id": &post_oid, "target_type": "post" },
            )
            .await?;
        Ok(true)
    }

    async fn add_comment(
        &self,
        ctx: &Context<'_>,
        post_id: ID,
        content: String,
    ) -> Result<Comment> {
        let claims = ctx
            .data::<crate::auth::Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let author_oid =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        let post_oid =
            ObjectId::parse_str(post_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;

        let post = db
            .posts
            .find_one(doc! { "_id": &post_oid })
            .await?
            .ok_or_else(|| Error::new("Post not found"))?;

        let now = DateTime::now();
        let comment_doc = CommentDoc {
            id: None,
            post_id: post_oid,
            author_id: author_oid,
            content: content.clone(),
            created_at: now,
        };
        let result = db.comments.insert_one(&comment_doc).await?;
        let comment_id = result.inserted_id.as_object_id().unwrap().to_hex();

        let author = db
            .users
            .find_one(doc! { "_id": &author_oid })
            .await?
            .ok_or_else(|| Error::new("Not found"))?;

        if post.author_id != author_oid {
            create_notification(&db, post.author_id, author_oid, "comment", Some(post_oid))
                .await?;
        }

        Ok(Comment {
            id: comment_id,
            post_id: post_oid.to_hex(),
            author_id: author_oid.to_hex(),
            author_username: author.username,
            author_picture: author.profile_picture,
            content,
            like_count: 0,
            liked_by_me: false,
            created_at: format_dt(now),
        })
    }

    async fn delete_comment(&self, ctx: &Context<'_>, comment_id: ID) -> Result<bool> {
        let claims = ctx
            .data::<crate::auth::Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let user_oid =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        let comment_oid =
            ObjectId::parse_str(comment_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;

        let comment = db
            .comments
            .find_one(doc! { "_id": &comment_oid })
            .await?
            .ok_or_else(|| Error::new("Comment not found"))?;
        if comment.author_id != user_oid {
            return Err(Error::new("Not authorized"));
        }

        db.comments.delete_one(doc! { "_id": &comment_oid }).await?;
        db.likes
            .delete_many(doc! { "target_id": &comment_oid, "target_type": "comment" })
            .await?;
        db.notifications
            .delete_many(doc! { "target_id": &comment_oid })
            .await?;
        Ok(true)
    }

    async fn like_comment(&self, ctx: &Context<'_>, comment_id: ID) -> Result<bool> {
        let claims = ctx
            .data::<crate::auth::Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let user_oid =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        let comment_oid =
            ObjectId::parse_str(comment_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;

        if db
            .likes
            .find_one(
                doc! { "user_id": &user_oid, "target_id": &comment_oid, "target_type": "comment" },
            )
            .await?
            .is_some()
        {
            return Ok(true);
        }

        let comment = db
            .comments
            .find_one(doc! { "_id": &comment_oid })
            .await?
            .ok_or_else(|| Error::new("Comment not found"))?;

        db.likes
            .insert_one(LikeDoc {
                id: None,
                user_id: user_oid,
                target_id: comment_oid,
                target_type: "comment".into(),
                created_at: DateTime::now(),
            })
            .await?;

        if comment.author_id != user_oid {
            // Store post_id so the notification can link directly to the post
            create_notification(
                &db,
                comment.author_id,
                user_oid,
                "comment_like",
                Some(comment.post_id),
            )
            .await?;
        }

        Ok(true)
    }

    async fn unlike_comment(&self, ctx: &Context<'_>, comment_id: ID) -> Result<bool> {
        let claims = ctx
            .data::<crate::auth::Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let user_oid =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;
        let comment_oid =
            ObjectId::parse_str(comment_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;

        db.likes
            .delete_one(
                doc! { "user_id": &user_oid, "target_id": &comment_oid, "target_type": "comment" },
            )
            .await?;
        Ok(true)
    }
}
