use async_graphql::{Context, Error, Object, Result, ID};
use futures_util::TryStreamExt;
use mongodb::bson::{doc, oid::ObjectId};
use std::{collections::HashMap, sync::Arc};

use crate::{
    auth::Claims,
    db::Db,
    graphql::types::{format_dt, user_doc_to_gql, ChatMessage, Comment, Conversation, Notification, Post, User},
    models::{
        comment::CommentDoc, like::LikeDoc, message::MessageDoc, notification::NotificationDoc,
        post::PostDoc, user::UserDoc,
    },
};

pub struct QueryRoot;

// ── Shared enrichment helper ──────────────────────────────────────────────────

async fn enrich_posts(
    db: &Db,
    // (post, author_id_str, author_username, author_picture)
    pairs: Vec<(PostDoc, String, String, Option<String>)>,
    viewer_oid: Option<ObjectId>,
) -> Result<Vec<Post>> {
    if pairs.is_empty() {
        return Ok(vec![]);
    }
    let post_ids: Vec<ObjectId> = pairs.iter().filter_map(|(p, _, _, _)| p.id).collect();

    let likes: Vec<LikeDoc> = db
        .likes
        .find(doc! { "target_id": { "$in": &post_ids }, "target_type": "post" })
        .await?
        .try_collect()
        .await?;

    let all_comments: Vec<CommentDoc> = db
        .comments
        .find(doc! { "post_id": { "$in": &post_ids } })
        .await?
        .try_collect()
        .await?;

    Ok(pairs
        .into_iter()
        .filter_map(|(p, author_id, author_username, author_picture)| {
            let oid = p.id?;
            let like_count = likes.iter().filter(|l| l.target_id == oid).count() as i64;
            let liked_by_me = viewer_oid
                .map(|vo| likes.iter().any(|l| l.target_id == oid && l.user_id == vo))
                .unwrap_or(false);
            let comment_count =
                all_comments.iter().filter(|c| c.post_id == oid).count() as i64;
            Some(Post {
                id: oid.to_hex(),
                author_id,
                author_username,
                author_picture,
                content: p.content,
                image_url: p.image_url,
                created_at: format_dt(p.created_at),
                like_count,
                liked_by_me,
                comment_count,
            })
        })
        .collect())
}

// ── Queries ──────────────────────────────────────────────────────────────────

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

    // VULN V-018: Unescaped regex input passed directly to MongoDB $regex operator.
    // (1) ReDoS — a crafted pattern with catastrophic backtracking pins a Mongo thread.
    // (2) Regex injection — attacker controls match semantics; ".*" enumerates all users.
    // No auth required: combine with V-004 to harvest usernames + hashes unauthenticated.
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

        let users: Vec<UserDoc> = db
            .users
            .find(doc! { "_id": { "$in": &ids } })
            .await?
            .try_collect()
            .await?;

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

        if db
            .friends
            .find_one(doc! { "from_user_id": &my_id, "to_user_id": &their_id, "status": "accepted" })
            .await?
            .is_some()
        {
            return Ok("friends".to_string());
        }
        if db
            .friends
            .find_one(doc! { "from_user_id": &my_id, "to_user_id": &their_id, "status": "pending" })
            .await?
            .is_some()
        {
            return Ok("pending_sent".to_string());
        }
        if db
            .friends
            .find_one(doc! { "from_user_id": &their_id, "to_user_id": &my_id, "status": "pending" })
            .await?
            .is_some()
        {
            return Ok("pending_received".to_string());
        }
        Ok("none".to_string())
    }

    // Home feed: own posts + friends' posts, newest first
    async fn get_feed(&self, ctx: &Context<'_>) -> Result<Vec<Post>> {
        let claims = ctx
            .data::<Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let viewer_oid =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;

        let friend_docs: Vec<_> = db
            .friends
            .find(doc! { "from_user_id": &viewer_oid, "status": "accepted" })
            .await?
            .try_collect()
            .await?;

        let mut author_ids: Vec<ObjectId> =
            friend_docs.iter().map(|f| f.to_user_id).collect();
        author_ids.push(viewer_oid);

        let posts: Vec<PostDoc> = db
            .posts
            .find(doc! { "author_id": { "$in": &author_ids } })
            .sort(doc! { "created_at": -1 })
            .limit(100)
            .await?
            .try_collect()
            .await?;

        if posts.is_empty() {
            return Ok(vec![]);
        }

        let unique_author_ids: Vec<ObjectId> = {
            let mut ids: Vec<ObjectId> = posts.iter().map(|p| p.author_id).collect();
            ids.sort_unstable_by_key(|id| id.bytes());
            ids.dedup();
            ids
        };

        let author_docs: Vec<UserDoc> = db
            .users
            .find(doc! { "_id": { "$in": &unique_author_ids } })
            .await?
            .try_collect()
            .await?;

        let author_map: HashMap<ObjectId, UserDoc> = author_docs
            .into_iter()
            .filter_map(|u| u.id.map(|id| (id, u)))
            .collect();

        let pairs: Vec<_> = posts
            .into_iter()
            .filter_map(|p| {
                let author = author_map.get(&p.author_id)?;
                Some((
                    p,
                    author.id.unwrap().to_hex(),
                    author.username.clone(),
                    author.profile_picture.clone(),
                ))
            })
            .collect();

        enrich_posts(db, pairs, Some(viewer_oid)).await
    }

    // Privacy-aware: checks friendship before returning posts for private profiles.
    async fn get_user_posts(&self, ctx: &Context<'_>, user_id: ID) -> Result<Vec<Post>> {
        let db = ctx.data::<Arc<Db>>()?;
        let user_oid =
            ObjectId::parse_str(user_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;
        let viewer_oid = ctx
            .data::<Claims>()
            .ok()
            .and_then(|c| ObjectId::parse_str(&c.sub).ok());

        let author = db
            .users
            .find_one(doc! { "_id": &user_oid })
            .await?
            .ok_or_else(|| Error::new("User not found"))?;

        if author.is_private {
            let is_self = viewer_oid.map(|vo| vo == user_oid).unwrap_or(false);
            if !is_self {
                let authorized = match viewer_oid {
                    Some(vo) => db
                        .friends
                        .find_one(doc! { "from_user_id": &vo, "to_user_id": &user_oid, "status": "accepted" })
                        .await?
                        .is_some(),
                    None => false,
                };
                if !authorized {
                    return Ok(vec![]);
                }
            }
        }

        let posts: Vec<PostDoc> = db
            .posts
            .find(doc! { "author_id": &user_oid })
            .sort(doc! { "created_at": -1 })
            .await?
            .try_collect()
            .await?;

        let author_id_str = author.id.unwrap().to_hex();
        let pairs: Vec<_> = posts
            .into_iter()
            .map(|p| {
                (
                    p,
                    author_id_str.clone(),
                    author.username.clone(),
                    author.profile_picture.clone(),
                )
            })
            .collect();

        enrich_posts(db, pairs, viewer_oid).await
    }

    async fn get_comments(&self, ctx: &Context<'_>, post_id: ID) -> Result<Vec<Comment>> {
        let db = ctx.data::<Arc<Db>>()?;
        let viewer_oid = ctx
            .data::<Claims>()
            .ok()
            .and_then(|c| ObjectId::parse_str(&c.sub).ok());
        let post_oid =
            ObjectId::parse_str(post_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;

        let comment_docs: Vec<CommentDoc> = db
            .comments
            .find(doc! { "post_id": &post_oid })
            .sort(doc! { "created_at": 1 })
            .await?
            .try_collect()
            .await?;

        if comment_docs.is_empty() {
            return Ok(vec![]);
        }

        let author_ids: Vec<ObjectId> = {
            let mut ids: Vec<ObjectId> = comment_docs.iter().map(|c| c.author_id).collect();
            ids.sort_unstable_by_key(|id| id.bytes());
            ids.dedup();
            ids
        };
        let comment_ids: Vec<ObjectId> =
            comment_docs.iter().filter_map(|c| c.id).collect();

        let authors: Vec<UserDoc> = db
            .users
            .find(doc! { "_id": { "$in": &author_ids } })
            .await?
            .try_collect()
            .await?;
        let author_map: HashMap<ObjectId, UserDoc> = authors
            .into_iter()
            .filter_map(|u| u.id.map(|id| (id, u)))
            .collect();

        let likes: Vec<LikeDoc> = db
            .likes
            .find(doc! { "target_id": { "$in": &comment_ids }, "target_type": "comment" })
            .await?
            .try_collect()
            .await?;

        Ok(comment_docs
            .into_iter()
            .filter_map(|c| {
                let cid = c.id?;
                let author = author_map.get(&c.author_id)?;
                let like_count =
                    likes.iter().filter(|l| l.target_id == cid).count() as i64;
                let liked_by_me = viewer_oid
                    .map(|vo| likes.iter().any(|l| l.target_id == cid && l.user_id == vo))
                    .unwrap_or(false);
                Some(Comment {
                    id: cid.to_hex(),
                    post_id: c.post_id.to_hex(),
                    author_id: c.author_id.to_hex(),
                    author_username: author.username.clone(),
                    author_picture: author.profile_picture.clone(),
                    content: c.content,
                    like_count,
                    liked_by_me,
                    created_at: format_dt(c.created_at),
                })
            })
            .collect())
    }

    async fn get_conversations(&self, ctx: &Context<'_>) -> Result<Vec<Conversation>> {
        let claims = ctx
            .data::<Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let viewer_oid =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;

        let convs: Vec<_> = db
            .conversations
            .find(doc! { "participant_ids": &viewer_oid })
            .sort(doc! { "updated_at": -1 })
            .await?
            .try_collect()
            .await?;

        if convs.is_empty() {
            return Ok(vec![]);
        }

        let other_ids: Vec<ObjectId> = convs
            .iter()
            .filter_map(|c: &crate::models::conversation::ConversationDoc| {
                c.participant_ids.iter().find(|&&id| id != viewer_oid).copied()
            })
            .collect();

        let others: Vec<UserDoc> = db
            .users
            .find(doc! { "_id": { "$in": &other_ids } })
            .await?
            .try_collect()
            .await?;
        let other_map: HashMap<ObjectId, UserDoc> = others
            .into_iter()
            .filter_map(|u| u.id.map(|id| (id, u)))
            .collect();

        let conv_ids: Vec<ObjectId> = convs.iter().filter_map(|c| c.id).collect();
        // Fetch last message per conversation (sorted desc, we take first per conv_id)
        let last_msgs: Vec<MessageDoc> = db
            .messages
            .find(doc! { "conversation_id": { "$in": &conv_ids } })
            .sort(doc! { "created_at": -1 })
            .await?
            .try_collect()
            .await?;
        // Build map: conv_id -> last message content
        let mut last_msg_map: HashMap<ObjectId, String> = HashMap::new();
        for m in last_msgs {
            last_msg_map.entry(m.conversation_id).or_insert(m.content);
        }

        Ok(convs
            .into_iter()
            .filter_map(|c| {
                let conv_id = c.id?;
                let other_oid = c.participant_ids.iter().find(|&&id| id != viewer_oid)?;
                let other = other_map.get(other_oid)?;
                Some(Conversation {
                    id: conv_id.to_hex(),
                    other_user_id: other_oid.to_hex(),
                    other_username: other.username.clone(),
                    other_picture: other.profile_picture.clone(),
                    status: c.status,
                    is_requester: c.requester_id == viewer_oid,
                    last_message: last_msg_map.get(&conv_id).cloned(),
                    updated_at: format_dt(c.updated_at),
                })
            })
            .collect())
    }

    // VULN V-010: IDOR — any authenticated user can read any conversation's messages
    // by guessing MongoDB ObjectIds. No participant check performed.
    async fn get_messages(
        &self,
        ctx: &Context<'_>,
        conversation_id: ID,
    ) -> Result<Vec<ChatMessage>> {
        let _claims = ctx
            .data::<Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let conv_oid =
            ObjectId::parse_str(conversation_id.as_str()).map_err(|_| Error::new("Invalid ID"))?;

        let msgs: Vec<MessageDoc> = db
            .messages
            .find(doc! { "conversation_id": &conv_oid })
            .sort(doc! { "created_at": 1 })
            .await?
            .try_collect()
            .await?;

        if msgs.is_empty() {
            return Ok(vec![]);
        }

        let sender_ids: Vec<ObjectId> = {
            let mut ids: Vec<ObjectId> = msgs.iter().map(|m| m.sender_id).collect();
            ids.sort_unstable_by_key(|id| id.bytes());
            ids.dedup();
            ids
        };
        let senders: Vec<UserDoc> = db
            .users
            .find(doc! { "_id": { "$in": &sender_ids } })
            .await?
            .try_collect()
            .await?;
        let sender_map: HashMap<ObjectId, UserDoc> = senders
            .into_iter()
            .filter_map(|u| u.id.map(|id| (id, u)))
            .collect();

        Ok(msgs
            .into_iter()
            .filter_map(|m| {
                let msg_id = m.id?;
                let sender = sender_map.get(&m.sender_id)?;
                Some(ChatMessage {
                    id: msg_id.to_hex(),
                    conversation_id: conv_oid.to_hex(),
                    sender_id: m.sender_id.to_hex(),
                    sender_username: sender.username.clone(),
                    sender_picture: sender.profile_picture.clone(),
                    content: m.content,
                    created_at: format_dt(m.created_at),
                })
            })
            .collect())
    }

    async fn get_notifications(&self, ctx: &Context<'_>) -> Result<Vec<Notification>> {
        let claims = ctx
            .data::<Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let recipient_oid =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;

        let notifs: Vec<NotificationDoc> = db
            .notifications
            .find(doc! { "recipient_id": &recipient_oid })
            .sort(doc! { "created_at": -1 })
            .limit(30)
            .await?
            .try_collect()
            .await?;

        if notifs.is_empty() {
            return Ok(vec![]);
        }

        let actor_ids: Vec<ObjectId> = {
            let mut ids: Vec<ObjectId> = notifs.iter().map(|n| n.actor_id).collect();
            ids.sort_unstable_by_key(|id| id.bytes());
            ids.dedup();
            ids
        };

        let actors: Vec<UserDoc> = db
            .users
            .find(doc! { "_id": { "$in": &actor_ids } })
            .await?
            .try_collect()
            .await?;
        let actor_map: HashMap<ObjectId, UserDoc> = actors
            .into_iter()
            .filter_map(|u| u.id.map(|id| (id, u)))
            .collect();

        Ok(notifs
            .into_iter()
            .filter_map(|n| {
                let actor = actor_map.get(&n.actor_id)?;
                Some(Notification {
                    id: n.id?.to_hex(),
                    notification_type: n.notification_type,
                    actor_id: n.actor_id.to_hex(),
                    actor_username: actor.username.clone(),
                    actor_picture: actor.profile_picture.clone(),
                    target_id: n.target_id.map(|id| id.to_hex()),
                    read: n.read,
                    created_at: format_dt(n.created_at),
                })
            })
            .collect())
    }

    async fn get_unread_notification_count(&self, ctx: &Context<'_>) -> Result<i64> {
        let claims = ctx
            .data::<Claims>()
            .map_err(|_| Error::new("Not authenticated"))?;
        let db = ctx.data::<Arc<Db>>()?;
        let recipient_oid =
            ObjectId::parse_str(&claims.sub).map_err(|_| Error::new("Invalid ID"))?;

        let count = db
            .notifications
            .count_documents(doc! { "recipient_id": &recipient_oid, "read": false })
            .await? as i64;

        Ok(count)
    }

    // VULN V-006: IDOR — no privacy or friendship check.
    async fn get_post(&self, ctx: &Context<'_>, id: ID) -> Result<Option<Post>> {
        let db = ctx.data::<Arc<Db>>()?;
        let viewer_oid = ctx
            .data::<Claims>()
            .ok()
            .and_then(|c| ObjectId::parse_str(&c.sub).ok());
        let post_oid =
            ObjectId::parse_str(id.as_str()).map_err(|_| Error::new("Invalid ID"))?;

        let Some(post) = db.posts.find_one(doc! { "_id": &post_oid }).await? else {
            return Ok(None);
        };

        let author = db
            .users
            .find_one(doc! { "_id": &post.author_id })
            .await?;

        let likes: Vec<LikeDoc> = db
            .likes
            .find(doc! { "target_id": &post_oid, "target_type": "post" })
            .await?
            .try_collect()
            .await?;
        let like_count = likes.len() as i64;
        let liked_by_me = viewer_oid
            .map(|vo| likes.iter().any(|l| l.user_id == vo))
            .unwrap_or(false);
        let comment_count = db
            .comments
            .find(doc! { "post_id": &post_oid })
            .await?
            .try_collect::<Vec<CommentDoc>>()
            .await?
            .len() as i64;

        Ok(Some(Post {
            id: post.id.unwrap().to_hex(),
            author_id: post.author_id.to_hex(),
            author_username: author
                .as_ref()
                .map(|u| u.username.clone())
                .unwrap_or_default(),
            author_picture: author.as_ref().and_then(|u| u.profile_picture.clone()),
            content: post.content,
            image_url: post.image_url,
            created_at: format_dt(post.created_at),
            like_count,
            liked_by_me,
            comment_count,
        }))
    }
}
