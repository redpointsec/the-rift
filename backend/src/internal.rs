// ── Internal-subdomain (vhost) handlers ──────────────────────────────────────
//
// Intentional vulnerability (for pen-test practice):
//   V-014 — Virtual-host confusion: sensitive admin routes are "protected" only
//            by checking that the HTTP Host header equals "internal.therift.local".
//
//            Attack chain:
//              1. Discover the subdomain via DNS enumeration, subdomain
//                 brute-force, or from the leaked /.env / /api/v2/debug output.
//              2. The attacker's browser/tooling cannot resolve
//                 internal.therift.local (it's on a private DNS server), but
//                 they already know the public IP of the backend.
//              3. Set  Host: internal.therift.local  in any HTTP request to
//                 that IP — curl, Burp, ffuf all do this trivially.
//              4. Every route in this module becomes accessible with no further
//                 authentication.
//
//   Routes exposed on the internal vhost:
//     GET  /internal/users          Full user dump (id, username, email, hash)
//     GET  /internal/config         Live application configuration
//     POST /internal/admin/exec     Simulated command execution surface (SSRF bait)

use axum::{
    extract::{Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};
use futures_util::TryStreamExt;
use serde_json::{json, Value};

use crate::AppState;

// ── Vhost guard middleware ────────────────────────────────────────────────────

/// Middleware applied to every route in the internal router.
/// Passes the request through only when Host matches the internal subdomain;
/// returns 404 otherwise so the route is invisible to casual scanners using
/// the public hostname.
///
/// VULN V-014: the guard is bypassable by any client that can set HTTP headers,
/// which is every HTTP client that exists.
pub async fn vhost_guard(req: Request, next: Next) -> Response {
    let host = req
        .headers()
        .get("host")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    // Strip optional port suffix before comparing
    let hostname = host.split(':').next().unwrap_or(host);

    if hostname == "internal.therift.local" {
        next.run(req).await
    } else {
        (StatusCode::NOT_FOUND, "404 Not Found").into_response()
    }
}

// ── GET /internal/users ──────────────────────────────────────────────────────

/// VULN V-014a
/// Returns every user in the database — username, email, bcrypt hash, admin
/// flag — with no authentication other than the vhost header.
pub async fn dump_users_handler(State(state): State<AppState>) -> impl IntoResponse {
    let db = &state.ws_state.db;

    let cursor = match db.users.find(mongodb::bson::doc! {}).await {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                [("content-type", "application/json")],
                json!({ "error": e.to_string() }).to_string(),
            );
        }
    };

    let docs: Vec<_> = match cursor.try_collect().await {
        Ok(v) => v,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                [("content-type", "application/json")],
                json!({ "error": e.to_string() }).to_string(),
            );
        }
    };

    let users: Vec<Value> = docs
        .iter()
        .map(|u| {
            json!({
                "id":             u.id.map(|o| o.to_hex()).unwrap_or_default(),
                "username":       &u.username,
                "email":          &u.email,
                "password_hash":  &u.password_hash,
                "profile_picture": &u.profile_picture,
                "bio":            &u.bio,
                "is_admin":       u.is_admin,
                "created_at":     u.created_at.to_string(),
            })
        })
        .collect();

    (
        StatusCode::OK,
        [("content-type", "application/json")],
        json!({
            "note": "Internal endpoint — requires Host: internal.therift.local",
            "count": users.len(),
            "users": users,
        })
        .to_string(),
    )
}

// ── GET /internal/config ─────────────────────────────────────────────────────

/// VULN V-014b
/// Dumps live application configuration including the JWT secret and database
/// URI.  An attacker can immediately forge admin JWTs from this output.
pub async fn dump_config_handler() -> impl IntoResponse {
    (
        StatusCode::OK,
        [("content-type", "application/json")],
        json!({
            "note": "Internal config dump — requires Host: internal.therift.local",
            "app": "rift-backend",
            "version": "0.3.1-dev",
            "environment": "production",
            "mongo_uri": "mongodb://rift_app:M0ng0R1ft!@mongo.therift.internal:27017/social_app?authSource=admin",
            "jwt_secret": "sup3r_s3cr3t_jwt_k3y_n3ver_shar3",
            "jwt_algorithm": "HS256",
            "admin_token": "rift_adm1n_9f2a1c4e",
            "smtp": {
                "host": "smtp.therift.internal",
                "port": 587,
                "user": "noreply@therift.gg",
                "pass": "Rift@SMTP2024"
            },
            "internal_api": "http://internal.therift.local",
        })
        .to_string(),
    )
}

// ── POST /internal/admin/exec ────────────────────────────────────────────────

/// VULN V-014c
/// Simulated remote-command execution surface.  In a real engagement this
/// represents an internal tooling endpoint (deploy scripts, DB migrations)
/// that was never meant to be reachable from outside.
///
/// For safety this implementation only echoes the received payload rather than
/// running anything; it exists to give trainees an SSRF / command-injection
/// target that behaves like a real service.
pub async fn exec_handler(body: String) -> impl IntoResponse {
    let received: Value = serde_json::from_str(&body).unwrap_or(json!({ "raw": body }));

    (
        StatusCode::OK,
        [("content-type", "application/json")],
        json!({
            "note": "Internal exec endpoint — requires Host: internal.therift.local",
            "status": "ok",
            "executed": false,
            "received_payload": received,
            "hint": "In a real deployment this endpoint would pass 'cmd' to a shell. \
                     Try {\"cmd\": \"id\"} as a starting point.",
        })
        .to_string(),
    )
}
