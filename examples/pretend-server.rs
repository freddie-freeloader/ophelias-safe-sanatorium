//! A server that only pretends to be the Sanatorium, for testing the image of staff computers (`image/test.nix`): no
//! database, no login, one invented patient, and a key whose secret everyone knows. `pretend-server <address>`

use axum::{
    Json, Router,
    routing::{get, post},
};
use jiff::Timestamp;
use maud::{Html, html};
use sanatorium::emergency_copy::{About, Bed, Copy, Lying, Note, Reader, make, receiving};

async fn copy() -> Json<Copy> {
    let now = Timestamp::now().as_second();
    let about =
        About { copy: 1, computer: "Test".into(), ward: "Moonflower".into(), made_at: now, ends_at: now + 8 * 60 * 60 };
    let nell = Reader {
        subject: "nell".into(),
        name: "Nell Nightlight".into(),
        credential: "bmVsbA".into(),
        receiving: receiving([7; 32]),
    };
    let billie = Lying { id: 1001, name: "Billie Bluebell".into(), born: "1990-01-02".into(), admitted: now - 60 * 60 };
    let beds = [Bed { name: "Bed 1".into(), patient: Some(billie) }, Bed { name: "Bed 2".into(), patient: None }];
    Json(make(about, &[nell], &beds).unwrap_or_else(|_| panic!("the copy could not be sealed")))
}

async fn looks(Json(notes): Json<Vec<Note>>) -> Json<Vec<String>> {
    for note in &notes {
        println!("a look by {}", note.subject);
    }
    Json(notes.into_iter().map(|note| note.id).collect())
}

async fn page() -> Html {
    html! {
        title { "The pretend Sanatorium" }
        // The test knows the page by its colour.
        style { "body { background: rgb(255, 170, 210) }" }
        h1 { "The pretend Sanatorium 🌸" }
        p { a href="/again" { "Again" } }
        p { a href="https://example.com/" { "Away" } }
        p { a href="/again" target="_blank" { "In a new window" } }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address = std::env::args().nth(1).ok_or("usage: pretend-server <address>")?;
    let app = Router::new()
        .route("/", get(page))
        .route("/again", get(page))
        .route("/readyz", get(async || "ready"))
        .route("/computer/copy", get(copy))
        .route("/computer/looks", post(looks));
    Ok(axum::serve(tokio::net::TcpListener::bind(address).await?, app).await?)
}
