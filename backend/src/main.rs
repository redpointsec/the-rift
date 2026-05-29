mod auth;
mod db;
mod graphql;
mod hidden;
mod internal;
mod models;
mod url_vulns;
mod ws;

use async_graphql::http::GraphiQLSource;
use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use axum::{
    extract::{Query, State},
    extract::ws::WebSocketUpgrade,
    http::HeaderMap,
    middleware,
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
pub struct AppState {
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
    // Seed fake report files for the path-traversal demo endpoint (V-017)
    url_vulns::seed_report_files().await;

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

    // ── Internal vhost sub-router (VULN V-014) ─────────────────────────────
    // These routes are "guarded" by checking the Host header for
    // internal.therift.local — bypassable by any HTTP client that can set
    // headers, which is every HTTP client that exists.
    let internal_router = Router::new()
        .route("/internal/users",       get(internal::dump_users_handler))
        .route("/internal/config",      get(internal::dump_config_handler))
        .route("/internal/admin/exec",  post(internal::exec_handler))
        .route_layer(middleware::from_fn(internal::vhost_guard));

    let app = Router::new()
        // ── Normal application routes ──────────────────────────────────────
        .route("/graphql",  post(graphql_handler))
        .route("/graphiql", get(graphiql))
        .route("/ws",       get(ws_upgrade))
        // ── URL manipulation routes (VULN V-015 / V-016 / V-017) ──────────
        .route("/redirect",     get(url_vulns::open_redirect))
        .route("/api/preview",  get(url_vulns::link_preview))
        .route("/api/export",   get(url_vulns::file_export))
        // ── Hidden / exposed-file routes (VULN V-013) ─────────────────────
        .route("/.env",              get(hidden::env_handler))
        .route("/.git/config",       get(hidden::git_config_handler))
        .route("/.git/HEAD",         get(hidden::git_head_handler))
        .route("/backup.sql",        get(hidden::backup_sql_handler))
        .route("/admin",             get(hidden::admin_panel_handler))
        .route("/admin/dashboard",   get(hidden::admin_dashboard_handler))
        .route("/api/v2/debug",      get(hidden::debug_handler))
        // ── Internal vhost routes ──────────────────────────────────────────
        .merge(internal_router)
        .with_state(app_state)
        .layer(cors);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("GraphQL      →  http://localhost:3000/graphql");
    println!("GraphiQL     →  http://localhost:3000/graphiql");
    println!("WebSocket    →  ws://localhost:3000/ws?token=<jwt>");
    println!("--- Intentional vulns ---");
    println!("VULN V-013   →  /.env  /.git/config  /backup.sql  /admin  /api/v2/debug");
    println!("VULN V-014   →  /internal/* (Host: internal.therift.local)");
    println!("VULN V-015   →  /redirect?to=  /redirect?next=");
    println!("VULN V-016   →  /api/preview?url=");
    println!("VULN V-017   →  /api/export?file=");
    axum::serve(listener, app).await.unwrap();
}
