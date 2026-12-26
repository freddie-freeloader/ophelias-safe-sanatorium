//! The pages without a kernoid: sessions made by hand, the way kernoid-auth keeps them.

use std::{collections::BTreeMap, sync::Arc};

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use jiff::{SignedDuration, Timestamp};
use kernoid_auth::{
    relying::{Principal, Settings},
    sessions::{MemorySessions, Session, Sessions},
};
use sanatorium::{parts::Edition, web};
use tower::ServiceExt;

async fn sanatorium(edition: Edition, name: &str, roles: &[&str]) -> Router {
    let sessions = MemorySessions::default();
    let principal = Principal {
        subject: "someone".into(),
        tenant: None,
        roles: roles.iter().map(|role| role.to_string()).collect(),
        name: Some(name.into()),
        email: None,
        session: None,
        service: false,
    };
    let expires_at = Timestamp::now() + SignedDuration::from_hours(1);
    sessions.put("cookie", Session { principal, id_token: "token".into(), expires_at }).await.unwrap();
    let login = Settings {
        issuer: "http://login.test".into(),
        client_id: "sanatorium".into(),
        client_secret: None,
        redirect_uri: "http://sanatorium.test/auth/callback".into(),
        scopes: vec![],
        roles_claim: None,
        allow_private: true,
        trust_proxy: false,
    };
    web::app(login, Arc::new(sessions), edition, edition.with(&BTreeMap::new()).unwrap(), None).unwrap()
}

async fn get(app: &Router, path: &str, cookie: Option<&str>) -> (StatusCode, header::HeaderMap, String) {
    let mut request = Request::get(path);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, format!("kernoid-auth={cookie}"));
    }
    let answer = app.clone().oneshot(request.body(Body::empty()).unwrap()).await.unwrap();
    let (head, body) = answer.into_parts();
    let body = body.collect().await.unwrap().to_bytes();
    (head.status, head.headers, String::from_utf8_lossy(&body).into_owned())
}

#[tokio::test]
async fn without_a_login_every_page_leads_to_the_welcome() {
    let app = sanatorium(Edition::Hospital, "Nell", &["nurse"]).await;
    for path in ["/", "/patients", "/waiting-room", "/nothing"] {
        for cookie in [None, Some("made-up")] {
            let (status, headers, _) = get(&app, path, cookie).await;
            assert_eq!(status, StatusCode::SEE_OTHER, "{path}");
            assert_eq!(headers[header::LOCATION], "/welcome", "{path}");
        }
    }
    assert_eq!(get(&app, "/welcome", None).await.0, StatusCode::OK);
}

#[tokio::test]
async fn a_role_is_needed_and_must_be_one_of_ours() {
    for roles in [&[][..], &["librarian"][..]] {
        let app = sanatorium(Edition::Hospital, "Vera", roles).await;
        let (status, _, body) = get(&app, "/", Some("cookie")).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert!(body.contains("No role yet"));
        assert_eq!(get(&app, "/patients", Some("cookie")).await.0, StatusCode::FORBIDDEN);
    }
}

#[tokio::test]
async fn each_edition_has_its_own_parts() {
    let hospital = sanatorium(Edition::Hospital, "Nell", &["nurse"]).await;
    let practice = sanatorium(Edition::Practice, "Nell", &["nurse"]).await;
    for (path, in_hospital, in_practice) in
        [("/patients", 200, 200), ("/wards", 200, 404), ("/operations", 200, 404), ("/waiting-room", 404, 200)]
    {
        assert_eq!(get(&hospital, path, Some("cookie")).await.0, in_hospital, "{path} in the hospital");
        assert_eq!(get(&practice, path, Some("cookie")).await.0, in_practice, "{path} in the practice");
    }
    let (_, _, home) = get(&practice, "/", Some("cookie")).await;
    assert!(home.contains("Practice edition") && home.contains("Waiting room") && !home.contains("Operations"));
}

#[tokio::test]
async fn a_name_is_text_and_never_html() {
    let app = sanatorium(Edition::Hospital, "<img src=x>", &["doctor"]).await;
    let (_, _, body) = get(&app, "/", Some("cookie")).await;
    assert!(body.contains("&lt;img src=x&gt;") && !body.contains("<img"));
}

#[tokio::test]
async fn pages_are_not_kept_and_load_nothing_from_elsewhere() {
    let app = sanatorium(Edition::Hospital, "Nell", &["nurse"]).await;
    for path in ["/", "/welcome", "/static/style.css", "/static/app.js"] {
        let (status, headers, body) = get(&app, path, Some("cookie")).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert!(headers[header::CONTENT_SECURITY_POLICY].to_str().unwrap().starts_with("default-src 'none'"));
        assert!(!body.contains("http://") && !body.contains("https://") && !body.contains("url(//"), "{path}");
    }
    assert_eq!(get(&app, "/", Some("cookie")).await.1[header::CACHE_CONTROL], "no-store");
}
