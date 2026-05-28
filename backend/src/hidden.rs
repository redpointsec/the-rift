// ── Exposed sensitive-file handlers ──────────────────────────────────────────
//
// Intentional vulnerabilities (for pen-test practice):
//   V-013 — Sensitive files and directories served at well-known paths with no
//            access control.  A scanner running common wordlists (e.g. dirsearch,
//            ffuf, gobuster) will find all of these immediately.
//
//   Exposed paths:
//     /.env              Plaintext credentials — DB URI, JWT secret, SMTP creds
//     /.git/config       VCS internals — reveals repo URL and deploy-bot identity
//     /backup.sql        SQL dump with user records including password hashes
//     /admin             Admin login with credentials in JS source and HTML comment
//     /admin/dashboard   Admin panel with no server-side auth (client-side only)
//     /api/v2/debug      Internal debug endpoint leaking DB host and JWT hint

use axum::{
    http::StatusCode,
    response::{Html, IntoResponse},
};

// ── /.env ─────────────────────────────────────────────────────────────────────

/// VULN V-013a
/// A real .env accidentally committed or left reachable by a misconfigured web
/// server.  The Mongo URI embeds credentials; the JWT secret can be used to
/// forge tokens for any account.
pub async fn env_handler() -> impl IntoResponse {
    (
        StatusCode::OK,
        [("content-type", "text/plain; charset=utf-8")],
        r#"# The Rift — runtime secrets
# DO NOT COMMIT — remove before shipping
MONGO_URI=mongodb://rift_app:M0ng0R1ft!@mongo.therift.internal:27017/social_app?authSource=admin
JWT_SECRET=sup3r_s3cr3t_jwt_k3y_n3ver_shar3
SMTP_HOST=smtp.therift.internal
SMTP_PORT=587
SMTP_USER=noreply@therift.gg
SMTP_PASS=Rift@SMTP2024
ADMIN_PANEL_TOKEN=rift_adm1n_9f2a1c4e
APP_ENV=production
PORT=3000
INTERNAL_API_HOST=internal.therift.local
"#,
    )
}

// ── /.git/config ──────────────────────────────────────────────────────────────

/// VULN V-013b
/// Git config reachable from the web root.  Reveals the remote origin URL,
/// branch names, and a deploy-bot identity.  Combined with /.git/HEAD and
/// /.git/COMMIT_EDITMSG an attacker can reconstruct source code.
pub async fn git_config_handler() -> impl IntoResponse {
    (
        StatusCode::OK,
        [("content-type", "text/plain; charset=utf-8")],
        r#"[core]
	repositoryformatversion = 0
	filemode = true
	bare = false
	logallrefupdates = true
[remote "origin"]
	url = https://github.com/therift-internal/rift-backend.git
	fetch = +refs/heads/*:refs/remotes/origin/*
[branch "main"]
	remote = origin
	merge = refs/heads/main
[user]
	name = deploy-bot
	email = devops@therift.gg
"#,
    )
}

// ── /.git/HEAD ────────────────────────────────────────────────────────────────

pub async fn git_head_handler() -> impl IntoResponse {
    (
        StatusCode::OK,
        [("content-type", "text/plain; charset=utf-8")],
        "ref: refs/heads/main\n",
    )
}

// ── /backup.sql ───────────────────────────────────────────────────────────────

/// VULN V-013c
/// Database backup left in the web root.  Contains bcrypt hashes; a user with
/// a weak password will be crackable with hashcat or john.
pub async fn backup_sql_handler() -> impl IntoResponse {
    (
        StatusCode::OK,
        [
            ("content-type", "application/octet-stream"),
            (
                "content-disposition",
                "attachment; filename=\"backup_2024-11-01.sql\"",
            ),
        ],
        r#"-- The Rift — database backup
-- Generated: 2024-11-01 03:00:01 UTC  (automated cron)
-- Source: mongo.therift.internal:27017/social_app

CREATE TABLE users (
    id           VARCHAR(24)  PRIMARY KEY,
    username     VARCHAR(64)  NOT NULL UNIQUE,
    email        VARCHAR(255) NOT NULL UNIQUE,
    password_hash VARCHAR(72) NOT NULL,   -- bcrypt $2b$12$…
    profile_picture VARCHAR(512),
    bio          TEXT,
    is_admin     BOOLEAN      DEFAULT FALSE,
    created_at   TIMESTAMP
);

-- Sample rows (full export; 3 of N users shown)
INSERT INTO users VALUES
  ('674a1f2e3b4c5d6e7f8a9b0c','admin','admin@therift.gg',
   '$2b$12$KIX/a1iVxNnVuE9iFOGdkuEq9r.pW6jzWpGKFBQu4pFrOSKaJFbDq',
   NULL,NULL,TRUE,'2024-10-01 00:00:00'),
  ('674a1f2e3b4c5d6e7f8a9b0d','Ahri','ahri@therift.gg',
   '$2b$12$XKE8v2aB3cD4eF5gH6iJ7kL8mN9oP0qR1sT2uV3wX4yZ5aA6bB7c',
   NULL,'Spirit Fox build enjoyer',FALSE,'2024-10-02 09:14:22'),
  ('674a1f2e3b4c5d6e7f8a9b0e','Jinx','jinx@therift.gg',
   '$2b$12$ZYX9w8V7u6T5s4R3q2P1o0N9m8L7k6J5i4H3g2F1e0D9c8B7a6Z5',
   NULL,'BOOM! Loose Cannon.',FALSE,'2024-10-02 11:32:07');

-- WARNING: bcrypt hashes are crackable with weak passwords.
-- Rotate all credentials immediately if this file is exposed.
"#,
    )
}

// ── /admin ────────────────────────────────────────────────────────────────────

/// VULN V-013d
/// Admin panel whose authentication is implemented entirely in client-side
/// JavaScript.  Credentials are visible in the HTML source.  The "session" is
/// never validated server-side: /admin/dashboard is freely accessible.
pub async fn admin_panel_handler() -> impl IntoResponse {
    Html(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <title>The Rift — Admin</title>
  <style>
    *{box-sizing:border-box;margin:0;padding:0}
    body{background:#0d0d0d;color:#c89b3c;font-family:monospace;display:flex;
         align-items:center;justify-content:center;min-height:100vh}
    .card{border:1px solid #c89b3c;padding:2rem;width:340px}
    h1{font-size:1.4rem;margin-bottom:1.2rem}
    input{display:block;width:100%;padding:.45rem .6rem;margin:.4rem 0 .8rem;
          background:#1a1a1a;border:1px solid #444;color:#eee;font-family:monospace}
    button{background:#c89b3c;color:#000;border:none;padding:.5rem 1.4rem;
           cursor:pointer;font-weight:bold}
    .hint{color:#555;font-size:.72rem;margin-top:1rem}
    a{color:#c89b3c}
  </style>
</head>
<body>
  <!--
    TODO @devops: rotate these before GA launch  — ticket RIFT-101
    admin  /  Rift@dmin2024!
    token  =  rift_adm1n_9f2a1c4e
  -->
  <div class="card">
    <h1>⚔ Rift Admin Panel</h1>
    <label>Username<input type="text"     id="u" autocomplete="off" /></label>
    <label>Password<input type="password" id="p" /></label>
    <button onclick="login()">Log in</button>
    <p class="hint">Authorised personnel only. <a href="/admin/dashboard">Dashboard →</a></p>
  </div>
  <script>
    // FIXME: move auth check server-side before launch — RIFT-102
    const CREDS = { user: 'admin', pass: 'Rift@dmin2024!' };
    function login() {
      if (document.getElementById('u').value === CREDS.user &&
          document.getElementById('p').value === CREDS.pass) {
        window.location.href = '/admin/dashboard';
      } else {
        alert('Invalid credentials');
      }
    }
  </script>
</body>
</html>"#,
    )
}

// ── /admin/dashboard ─────────────────────────────────────────────────────────

/// VULN V-013d (continued)
/// Dashboard has zero server-side session enforcement.
pub async fn admin_dashboard_handler() -> impl IntoResponse {
    Html(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <title>Rift Admin — Dashboard</title>
  <style>
    body{background:#0d0d0d;color:#c89b3c;font-family:monospace;padding:2rem}
    h1{margin-bottom:1rem}
    ul{list-style:none;line-height:2}
    a{color:#a07830}
    .warn{color:#888;font-size:.8rem;margin-top:2rem;border-top:1px solid #333;padding-top:1rem}
  </style>
</head>
<body>
  <h1>⚔ Admin Dashboard</h1>
  <p>Welcome. No session was validated to reach this page.</p>
  <ul>
    <li>→ <a href="/internal/users">GET /internal/users</a> — full user dump (Host: internal.therift.local)</li>
    <li>→ <a href="/internal/config">GET /internal/config</a> — live app config</li>
    <li>→ <a href="/api/v2/debug">GET /api/v2/debug</a> — debug info</li>
    <li>→ <a href="/backup.sql">GET /backup.sql</a> — latest database backup</li>
  </ul>
  <p class="warn">Note: this panel has no server-side authentication. The login page
  checked credentials in JavaScript only. Anyone who knows this URL — or finds it
  via a scanner — has full access.</p>
</body>
</html>"#,
    )
}

// ── /api/v2/debug ────────────────────────────────────────────────────────────

/// VULN V-013e
/// Debug endpoint left enabled in production.  Reveals internal hostnames,
/// the JWT algorithm, and a hint about the secret — enough to narrow a brute
/// force considerably.
pub async fn debug_handler() -> impl IntoResponse {
    (
        StatusCode::OK,
        [("content-type", "application/json")],
        r#"{
  "app": "rift-backend",
  "version": "0.3.1-dev",
  "environment": "production",
  "db": {
    "host": "mongo.therift.internal:27017",
    "name": "social_app",
    "auth_source": "admin"
  },
  "jwt": {
    "algorithm": "HS256",
    "secret_hint": "starts with 'sup3r_s3cr3t'"
  },
  "internal_api": "http://internal.therift.local",
  "features_enabled": ["graphql", "websocket", "notifications", "admin_panel"],
  "uptime_seconds": 86432,
  "open_ws_connections": 3,
  "note": "This endpoint is unprotected. See ticket RIFT-419."
}
"#,
    )
}
