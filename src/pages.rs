//! The pages, as HTML from the server. They work with the keyboard and by touch, and say calmly what is going on.

use std::collections::BTreeSet;

use axum::response::Html;

use crate::{
    parts::{Edition, Part},
    roles::Role,
    web::Staff,
};

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

fn page(title: &str, body: &str) -> Html<String> {
    Html(format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="dark light">
<title>{title} · Ophelia’s Safe Sanatorium</title>
<link rel="stylesheet" href="/static/style.css">
<script src="/static/app.js" defer></script>
</head>
<body>
{body}
</body>
</html>
"#
    ))
}

/// A page with one quiet card in the middle.
fn card(title: &str, icon: &str, body: &str) -> Html<String> {
    page(
        title,
        &format!(
            r#"<main class="alone"><div class="card"><p class="icon" aria-hidden="true">{icon}</p><h1>{title}</h1>{body}</div></main>"#
        ),
    )
}

fn header(staff: &Staff) -> String {
    let roles: Vec<&str> = staff.roles.iter().map(|role: &Role| role.name()).collect();
    format!(
        r#"<header><a class="house" href="/"><span aria-hidden="true">🏥</span> Sanatorium</a>
<p class="who"><strong>{}</strong> <span class="role">{}</span></p>
<button type="button" data-logout>Log out</button></header>
<p class="notice" role="alert" data-notice hidden>Logging out did not work. Please try again.</p>"#,
        escape(&staff.name),
        roles.join(", "),
    )
}

pub fn home(staff: &Staff, edition: Edition, parts: &BTreeSet<Part>) -> Html<String> {
    let tiles: String = parts
        .iter()
        .map(|part| {
            format!(
                r#"<li><a href="/{}"><span class="icon" aria-hidden="true">{}</span><span>{}</span><small>Not built yet</small></a></li>"#,
                part.path(),
                part.icon(),
                part.name()
            )
        })
        .collect();
    page(
        "Home",
        &format!(
            r#"{}<main><h1>Hello, {} 🌷</h1><p class="soft">{} edition · for trying out, with invented patients only</p><ul class="tiles">{tiles}</ul></main>"#,
            header(staff),
            escape(&staff.name),
            edition.name()
        ),
    )
}

pub fn empty_part(staff: &Staff, part: Part) -> Html<String> {
    page(
        part.name(),
        &format!(
            r#"{}<main><h1><span aria-hidden="true">{}</span> {}</h1><p>This part is not built yet.</p><p><a href="/">Back to the start</a></p></main>"#,
            header(staff),
            part.icon(),
            part.name()
        ),
    )
}

pub fn welcome(error: Option<&str>) -> Html<String> {
    let notice = match error {
        None => "",
        Some("access_denied") => "The login was cancelled, or this account may not use the Sanatorium.",
        Some("temporarily_unavailable") => "Logging in is not possible right now. Please try again in a moment.",
        Some(_) => "The login took too long or did not start here. Please try again.",
    };
    let notice =
        if notice.is_empty() { String::new() } else { format!(r#"<p class="notice" role="alert">{notice}</p>"#) };
    card(
        "Welcome",
        "🏥",
        &format!(
            r#"<p>Ophelia’s Safe Sanatorium</p>{notice}<p><a class="button" href="/auth/login?next=/">Log in</a></p>"#
        ),
    )
}

pub fn goodbye() -> Html<String> {
    card("Goodbye", "🌙", r#"<p>You are logged out. Rest well.</p><p><a href="/welcome">Log in again</a></p>"#)
}

pub fn no_role() -> Html<String> {
    card(
        "No role yet",
        "🌱",
        r#"<p>Your account has no role in the Sanatorium. An administrator can give you one.</p><p><button type="button" data-logout>Log out</button></p><p class="notice" role="alert" data-notice hidden>Logging out did not work. Please try again.</p>"#,
    )
}

pub fn missing() -> Html<String> {
    card("Nothing here", "🍃", r#"<p>This page does not exist.</p><p><a href="/">Back to the start</a></p>"#)
}

pub fn trouble() -> Html<String> {
    card(
        "One moment",
        "🫖",
        r#"<p>The Sanatorium cannot check your login right now. Please try again soon.</p><p><a href="/">Try again</a></p>"#,
    )
}
