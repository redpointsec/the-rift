mod auth;
mod db;
mod graphql;
mod models;
mod ws;

use async_graphql::http::GraphiQLSource;
use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use axum::{
    extract::{Query, State},
    extract::ws::WebSocketUpgrade,
    http::HeaderMap,
    response::{Html, IntoResponse},
    routing::{get, post},
    Router,
};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::Mutex;
use tower_http::cors::{Any, CorsLayer};

use ws::{ConnectedUsers, WsQuery, WsState};

// ── Combined application state ────────────────────────────────────────────────

#[derive(Clone)]
struct AppState {
    schema: graphql::AppSchema,
    ws_state: WsState,
}

// ── Handlers ──────────────────────────────────────────────────────────────────

async fn graphql_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    req: GraphQLRequest,
) -> GraphQLResponse {
    let mut request = req.into_inner();

    if let Some(auth_header) = headers.get("authorization") {
        if let Ok(val) = auth_header.to_str() {
            if let Some(token) = val.strip_prefix("Bearer ") {
                if let Some(claims) = auth::verify_token(token) {
                    request = request.data(claims);
                }
            }
        }
    }

    state.schema.execute(request).await.into()
}

async fn graphiql() -> impl IntoResponse {
    Html(GraphiQLSource::build().endpoint("/graphql").finish())
}

/// WebSocket upgrade handler.
/// VULN V-009: reads the JWT from the `token` query-parameter rather than a header.
async fn ws_upgrade(
    ws: WebSocketUpgrade,
    Query(params): Query<WsQuery>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    let token = params.token.unwrap_or_default();
    let claims = auth::verify_token(&token);
    let ws_state = state.ws_state.clone();
    ws.on_upgrade(move |socket| ws::handle_socket(socket, claims, ws_state))
}

// ── Entry point ───────────────────────────────────────────────────────────────

#[tokio::main]
async fn main() {
    let database = Arc::new(db::connect().await.expect("Failed to connect to MongoDB"));
    let schema = graphql::build_schema(Arc::clone(&database));

    let connected: ConnectedUsers = Arc::new(Mutex::new(HashMap::new()));
    let ws_state = WsState {
        db: Arc::clone(&database),
        connected,
    };

    let app_state = AppState { schema, ws_state };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/graphql", post(graphql_handler))
        .route("/graphiql", get(graphiql))
        .route("/ws", get(ws_upgrade))
        .with_state(app_state)
        .layer(cors);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("GraphQL  →  http://localhost:3000/graphql");
    println!("GraphiQL →  http://localhost:3000/graphiql");
    println!("WebSocket→  ws://localhost:3000/ws?token=<jwt>");
    axum::serve(listener, app).await.unwrap();
}
