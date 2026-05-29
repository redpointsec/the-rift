// ── URL-manipulation vulnerability handlers ───────────────────────────────────
//
// Intentional vulnerabilities (for pen-test practice):
//
//   V-015 — Open Redirect
//     GET /redirect?to=https://evil.com
//     The destination parameter is passed to a 302 response verbatim with no
//     allowlist check.  An attacker can construct a link under the trusted
//     therift.gg domain that delivers victims to a phishing page.
//
//   V-016 — SSRF via Link Preview
//     GET /api/preview?url=http://localhost:3000/api/v2/debug
//     The server fetches the supplied URL with no SSRF protection.  Reachable
//     targets include localhost services, cloud metadata endpoints (169.254.169.254),
//     and any host on the backend's network.  The V-014 vhost pivot also works if
//     internal.therift.local resolves in the container's DNS (real deployments only).
//
//   V-017 — Path Traversal via File Export
//     GET /api/export?file=../../../etc/passwd
//     The `file` parameter is joined to a base directory without canonicali-
//     sation.  The error response also leaks the resolved path (info disclosure).

use axum::{
    extract::Query,
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use serde::Deserialize;
use serde_json::json;
use std::path::Path;
use tokio::fs;

// ── V-015 — Open Redirect ─────────────────────────────────────────────────────

#[derive(Deserialize)]
pub struct RedirectParams {
    /// Primary destination parameter — used by the "share" and referral features.
    pub to: Option<String>,
    /// Alternate param — used by post-login flows ("redirect after auth").
    pub next: Option<String>,
}

/// VULN V-015
/// Accepts any URL — internal or external — and issues a 302 without
/// validating the destination against an allowlist.
///
/// Phishing chain:
///   1. Attacker crafts:
///      https://therift.gg/redirect?to=https://therift-login.evil.com
///   2. Victim sees a link under the legitimate domain and clicks.
///   3. Browser follows the 302 to the attacker's phishing page.
///   4. Attacker harvests credentials or session tokens.
pub async fn open_redirect(Query(params): Query<RedirectParams>) -> Response {
    let dest = params
        .to
        .or(params.next)
        .unwrap_or_else(|| "/".to_string());

    // VULN V-015: no origin/allowlist check on `dest`
    Redirect::to(&dest).into_response()
}

// ── V-016 — SSRF via Link Preview ────────────────────────────────────────────

#[derive(Deserialize)]
pub struct PreviewParams {
    /// URL the server should fetch to generate a link preview card.
    pub url: Option<String>,
}

/// Extract the contents of the first <title> tag from an HTML body.
fn extract_title(html: &str) -> Option<&str> {
    let lower = html.to_ascii_lowercase();
    let start = lower.find("<title>")? + 7;
    let end = lower[start..].find("</title>")? + start;
    Some(html[start..end].trim())
}

/// VULN V-016
/// The server fetches the caller-supplied URL using reqwest — with no
/// SSRF protection, no IP-range blocklist, and no redirect-chain limit.
///
/// Attack scenarios:
///   • Internal vhost:  /api/preview?url=http://internal.therift.local/internal/config
///   • AWS metadata:    /api/preview?url=http://169.254.169.254/latest/meta-data/iam/
///   • Port scan:       /api/preview?url=http://10.0.0.1:6379  (Redis banner)
///   • Loop via V-015:  /api/preview?url=http://localhost:3000/redirect?to=file:///etc/passwd
pub async fn link_preview(Query(params): Query<PreviewParams>) -> Response {
    let url = match params.url {
        Some(u) if !u.is_empty() => u,
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                [("content-type", "application/json")],
                json!({ "error": "Missing ?url= parameter" }).to_string(),
            )
                .into_response();
        }
    };

    // VULN V-016: fetches any URL, including internal network addresses
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
        .unwrap_or_default();

    match client.get(&url).send().await {
        Ok(resp) => {
            let status = resp.status().as_u16();
            let content_type = resp
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("unknown")
                .to_string();
            let body = resp.text().await.unwrap_or_default();
            let title = extract_title(&body).unwrap_or("").to_string();

            (
                StatusCode::OK,
                [("content-type", "application/json")],
                json!({
                    "url":          url,
                    "status":       status,
                    "content_type": content_type,
                    "title":        title,
                    // Return up to 4 KB so SSRF responses are readable
                    "body_preview": &body[..body.len().min(4096)],
                })
                .to_string(),
            )
                .into_response()
        }
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            [("content-type", "application/json")],
            json!({
                "error":   "Fetch failed",
                // Error message may reveal internal network topology
                "detail":  e.to_string(),
                "url":     url,
            })
            .to_string(),
        )
            .into_response(),
    }
}

// ── V-017 — Path Traversal ────────────────────────────────────────────────────

/// Directory that the export endpoint is supposed to be confined to.
pub const REPORTS_DIR: &str = "/tmp/rift-reports";

/// Create a handful of plausible report files so the endpoint looks legitimate.
pub async fn seed_report_files() {
    let _ = fs::create_dir_all(REPORTS_DIR).await;

    let files: &[(&str, &str)] = &[
        (
            "q3-2024-summary.txt",
            "The Rift — Q3 2024 Platform Summary\n\
             ====================================\n\
             DAU (peak):        8,421\n\
             MAU:              31,200\n\
             New signups:       4,873\n\
             Churned accounts:    612\n\
             Avg. session:     22 min\n\
             Top champion:     Jinx (4,102 mentions)\n",
        ),
        (
            "user-growth.csv",
            "month,new_users,churned,net\n\
             2024-08,1842,201,1641\n\
             2024-09,2018,187,1831\n\
             2024-10,1955,213,1742\n",
        ),
        (
            "moderation-log.txt",
            "2024-10-14 03:12 UTC  [WARN]  Post 674a... flagged for harassment\n\
             2024-10-15 09:44 UTC  [BAN]   User 'xXFlamer' permanently banned\n\
             2024-10-17 18:01 UTC  [WARN]  DM thread 674b... flagged for spam\n",
        ),
    ];

    for (name, content) in files {
        let path = format!("{}/{}", REPORTS_DIR, name);
        // Only write if the file doesn't already exist
        if fs::metadata(&path).await.is_err() {
            let _ = fs::write(&path, content).await;
        }
    }
}

#[derive(Deserialize)]
pub struct ExportParams {
    /// Filename (relative to the reports directory) to download.
    pub file: Option<String>,
}

/// VULN V-017
/// Joins the caller-supplied `file` parameter to REPORTS_DIR without
/// canonicalising the path.  A `../` sequence escapes the base directory.
///
/// Attack:
///   /api/export?file=../../../etc/passwd
///   /api/export?file=../../../proc/self/environ
///   /api/export?file=../../backend/src/main.rs   (source disclosure)
///
/// Secondary info-disclosure: the error path includes the resolved absolute
/// path, leaking the server's directory structure on any 404.
pub async fn file_export(Query(params): Query<ExportParams>) -> Response {
    let requested = params
        .file
        .as_deref()
        .unwrap_or("q3-2024-summary.txt");

    // VULN V-017: Path::join does not strip leading components — traversal
    // sequences like `../../etc/passwd` resolve relative to REPORTS_DIR.
    let resolved = Path::new(REPORTS_DIR).join(requested);

    match fs::read_to_string(&resolved).await {
        Ok(content) => (
            StatusCode::OK,
            [("content-type", "text/plain; charset=utf-8")],
            content,
        )
            .into_response(),
        Err(_) => (
            StatusCode::NOT_FOUND,
            [("content-type", "application/json")],
            // Info-disclosure: leaks the fully-resolved path on the server
            json!({
                "error":    "File not found",
                "resolved": resolved.display().to_string(),
            })
            .to_string(),
        )
            .into_response(),
    }
}
