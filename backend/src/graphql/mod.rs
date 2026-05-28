use async_graphql::{EmptySubscription, Schema};
use std::sync::Arc;

use crate::db::Db;

pub mod mutation;
pub mod query;
pub mod types;

pub type AppSchema = Schema<query::QueryRoot, mutation::MutationRoot, EmptySubscription>;

pub fn build_schema(db: Arc<Db>) -> AppSchema {
    // VULN V-007: Introspection enabled with no auth guard
    Schema::build(query::QueryRoot, mutation::MutationRoot, EmptySubscription)
        .data(db)
        .finish()
}
