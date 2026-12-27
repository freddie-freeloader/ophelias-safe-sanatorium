//! What runs on every computer and tablet of a ward, beside the browser (`staff-computer <configuration>`). While the server
//! answers, it fetches the ward's sealed copy again and again. When the server is down, the browser finds it at
//! `http://localhost`, and a nurse or doctor of the ward opens the copy with their security key.
//!
//! It keeps the newest copy alone and deletes it when it ends. It notes every look before it shows anything, and hands the
//! notes over when the server is back. What it keeps opens nothing.

use std::{
    error::Error,
    fs,
    io::{self, Write},
    net::SocketAddr,
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use axum::{
    Json, Router,
    extract::{Request, State},
    http::{Method, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use jiff::{Timestamp, tz::TimeZone};
use kernoid_codec::base64::URL_SAFE_NO_PAD;
use kernoid_crypt::secret;
use kernoid_http::Client;
use maud::{Html, html};
use serde::Deserialize;

use crate::{
    computers::NewKey,
    emergency_copy::{self, About, Copy, Note, Opened},
    pages::{clock, day, frame, when},
    patients::number,
    web,
};

/// Clocks differ a little. One that is further behind than this was turned back, and opens nothing.
const CLOCK: i64 = 5 * 60;
/// The largest answer taken from the server.
const LARGEST: usize = 4 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// On this computer alone, `127.0.0.1:8182`.
    pub listen: SocketAddr,
    /// Where the Sanatorium is, `https://sanatorium.example`.
    pub server: String,
    /// What `sanatorium computer` printed.
    pub token_file: PathBuf,
    /// Where the copy and the notes are kept.
    pub folder: PathBuf,
    pub time_zone: String,
    #[serde(default = "default_every_seconds")]
    pub every_seconds: u64,
}

fn default_every_seconds() -> u64 {
    15
}

struct Keeper {
    /// As the browser names this program: security keys work for `localhost` without a certificate.
    host: String,
    server: String,
    token: String,
    folder: PathBuf,
    zone: TimeZone,
    client: Client,
    answers: AtomicBool,
    /// When the copy that is kept came, by a clock nobody can turn back.
    came: Mutex<Option<(i64, Instant)>>,
    /// Held while the file of notes is changed.
    notes: Mutex<()>,
}

/// Written whole or not at all, for this program's user alone.
fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let new = path.with_extension("new");
    let mut file = fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&new)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(new, path)
}

impl Keeper {
    fn copy_file(&self) -> PathBuf {
        self.folder.join("copy.json")
    }

    fn notes_file(&self) -> PathBuf {
        self.folder.join("notes")
    }

    fn forget(&self) {
        if let Err(error) = fs::remove_file(self.copy_file())
            && error.kind() != io::ErrorKind::NotFound
        {
            tracing::error!(%error, "the copy could not be deleted");
        }
    }

    /// The copy, if there is one that may be opened. One that has ended is deleted.
    fn copy(&self) -> Option<Copy> {
        let copy: Copy = serde_json::from_slice(&fs::read(self.copy_file()).ok()?).ok()?;
        let About { made_at, ends_at, .. } = copy.about;
        let now = Timestamp::now().as_second();
        let came = *self.came.lock().ok()?;
        let over =
            came.is_some_and(|(which, came)| which == made_at && came.elapsed().as_secs() as i64 >= ends_at - made_at);
        if now >= ends_at || over {
            self.forget();
            return None;
        }
        (now >= made_at - CLOCK).then_some(copy)
    }

    /// Hands over the notes and fetches a new copy.
    async fn meet(&self) -> Result<(), Box<dyn Error + Send + Sync>> {
        let answer = self.client.get(format!("{}/computer/copy", self.server)).bearer_auth(&self.token).send().await?;
        let status = answer.status().as_u16();
        match status {
            200 => {
                let copy: Copy = answer.json(LARGEST).await?;
                let made_at = copy.about.made_at;
                write(&self.copy_file(), &serde_json::to_vec(&copy)?)?;
                *self.came.lock().map_err(|_| "poisoned")? = Some((made_at, Instant::now()));
            }
            // Lost, or no longer known. The notes are still wanted.
            401 | 410 => {
                tracing::warn!(status, "the server gives this computer no copies");
                self.forget();
            }
            _ => return Err(format!("the server answered {status}").into()),
        }
        self.hand_over().await
    }

    fn read_notes(&self) -> Vec<Note> {
        let text = fs::read_to_string(self.notes_file()).unwrap_or_default();
        text.lines().filter_map(|line| serde_json::from_str(line).ok()).collect()
    }

    async fn hand_over(&self) -> Result<(), Box<dyn Error + Send + Sync>> {
        let notes = self.read_notes();
        if notes.is_empty() {
            return Ok(());
        }
        let url = format!("{}/computer/looks", self.server);
        let answer = self.client.post(url).bearer_auth(&self.token).json(&notes).send().await?.error_for_status()?;
        let taken: Vec<String> = answer.json(LARGEST).await?;
        let _held = self.notes.lock().map_err(|_| "poisoned")?;
        // Read again: someone may have looked meanwhile.
        let mut left = vec![];
        for note in self.read_notes().iter().filter(|note| !taken.contains(&note.id)) {
            serde_json::to_writer(&mut left, note)?;
            left.push(b'\n');
        }
        Ok(write(&self.notes_file(), &left)?)
    }

    fn note(&self, about: &About, subject: &str) -> Result<(), Box<dyn Error>> {
        let at = Timestamp::now().as_second();
        let note = Note { id: secret::token_of(16)?, copy: about.copy, subject: subject.into(), at };
        let mut line = serde_json::to_vec(&note)?;
        line.push(b'\n');
        let _held = self.notes.lock().map_err(|_| "poisoned")?;
        let mut file = fs::OpenOptions::new().append(true).create(true).mode(0o600).open(self.notes_file())?;
        file.write_all(&line)?;
        Ok(file.sync_all()?)
    }

    fn state(&self, copy: Option<&Copy>) -> String {
        let answers = if self.answers.load(Ordering::Relaxed) { "answers" } else { "silent" };
        // Not when it was made: the page would load anew with every copy.
        let keys = copy.map_or("no copy".into(), |copy| copy.credentials().join(" "));
        format!("{answers} {}", &URL_SAFE_NO_PAD.encode(secret::lookup_hash(keys))[..12])
    }

    fn sanatorium(&self) -> String {
        let port = self.host.rsplit(':').next().unwrap_or_default();
        format!("{}/#staff-computer={port}", self.server)
    }
}

/// Meets the server again and again, for ever.
async fn keep(keeper: Arc<Keeper>, every: Duration) {
    loop {
        let met = keeper.meet().await;
        if keeper.answers.swap(met.is_ok(), Ordering::Relaxed) != met.is_ok() {
            match met {
                Ok(()) => tracing::info!("the server answers"),
                Err(error) => tracing::warn!(%error, "the server does not answer"),
            }
        }
        // Deletes it when it has ended, even if nobody asks.
        keeper.copy();
        tokio::time::sleep(every).await;
    }
}

pub async fn run(config: Config) -> Result<(), Box<dyn Error>> {
    if !config.listen.ip().is_loopback() {
        return Err("listen must be an address of this computer alone".into());
    }
    fs::create_dir_all(&config.folder)?;
    let keeper = Arc::new(Keeper {
        host: format!("localhost:{}", config.listen.port()),
        server: config.server.trim_end_matches('/').into(),
        token: fs::read_to_string(&config.token_file)?.trim().into(),
        folder: config.folder,
        zone: TimeZone::get(&config.time_zone)?,
        client: Client::builder().connect_timeout(Duration::from_secs(4)).timeout(Duration::from_secs(10)).build()?,
        answers: AtomicBool::new(false),
        came: Mutex::new(None),
        notes: Mutex::new(()),
    });
    let listener = tokio::net::TcpListener::bind(config.listen).await?;
    tokio::spawn(keep(keeper.clone(), Duration::from_secs(config.every_seconds.max(1))));
    Ok(axum::serve(listener, app(keeper)).await?)
}

fn app(keeper: Arc<Keeper>) -> Router {
    Router::new()
        .route("/", get(start))
        .route("/start", get(begin))
        .route("/state", get(async |State(keeper): State<Arc<Keeper>>| keeper.state(keeper.copy().as_ref())))
        .route("/open", post(open))
        .route("/add", get(async |State(keeper): State<Arc<Keeper>>| add_page(&keeper)))
        .route("/key", post(add_key))
        .route("/static/{file}", get(web::file))
        .layer(middleware::from_fn_with_state(keeper.clone(), only_here))
        .layer(middleware::from_fn(web::protect))
        .with_state(keeper)
}

/// Only for this computer's browser on this program's own pages: not for a site that points its name here, nor for a form
/// on one.
async fn only_here(State(keeper): State<Arc<Keeper>>, request: Request, next: Next) -> Response {
    let ours = {
        let is = |name, value: &str| request.headers().get(name).is_some_and(|it| it.as_bytes() == value.as_bytes());
        is(header::HOST, &keeper.host)
            && (request.method() == Method::GET || is(header::ORIGIN, &format!("http://{}", keeper.host)))
    };
    if ours { next.run(request).await } else { StatusCode::FORBIDDEN.into_response() }
}

/// A frame whose script asks from time to time whether anything has changed.
fn page(title: &str, state: Option<&str>, body: Html) -> Html {
    frame(title, "/static/staff-computer.js", html! { div data-state=[state] { (body) } })
}

fn notice() -> Html {
    html! { p.notice role="alert" data-notice hidden {} }
}

/// Where the browser begins: straight into the Sanatorium. Just after the start the network may need a moment.
async fn begin(State(keeper): State<Arc<Keeper>>) -> Redirect {
    for _ in 0..40 {
        if keeper.answers.load(Ordering::Relaxed) {
            return Redirect::to(&keeper.sanatorium());
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    Redirect::to("/")
}

async fn start(State(keeper): State<Arc<Keeper>>) -> Html {
    let copy = keeper.copy();
    let answers = keeper.answers.load(Ordering::Relaxed);
    let unlock = copy.as_ref().map(|copy| {
        let About { ward, made_at, .. } = &copy.about;
        let credentials = copy.credentials();
        html! {
            p { "Here is a copy of the board of " strong { (ward) } ", made at " (clock(&keeper.zone, *made_at)) " (" (ago(*made_at)) ")." }
            @if credentials.is_empty() {
                p { "Nobody of this ward has added a security key yet, so nobody can open it." }
            } @else {
                p { button type="button" data-unlock=(credentials.join(" ")) disabled { "🔑 Open with my key" } }
                p.soft { "Plug in your key, type its PIN and touch it. For reading only. Your look joins the log later." }
                p.soft { "Forgotten your key? Please ask a colleague." }
            }
        }
    });
    let state = keeper.state(copy.as_ref());
    page(
        "Staff computer",
        Some(&state),
        html! {
            main.alone { div.card {
                @if answers {
                    p.icon aria-hidden="true" { "🏥" }
                    h1 { "The Sanatorium is there" }
                    p { a.button href=(keeper.sanatorium()) { "Go on" } }
                    @if let Some(unlock) = unlock { details { summary { "Something is wrong with it" } (unlock) } }
                } @else {
                    p.icon aria-hidden="true" { "🕯️" }
                    h1 { "The server does not answer" }
                    @if let Some(unlock) = unlock { (unlock) } @else {
                        p { "There is no copy on this computer. None was made yet, or it was too old and has deleted itself." }
                        p { "Please use the paper list." }
                    }
                }
                (notice())
            } }
        },
    )
}

fn ago(at: i64) -> String {
    match (Timestamp::now().as_second() - at).max(0) / 60 {
        0 => "just now".into(),
        1 => "1 minute ago".into(),
        minutes @ 2..120 => format!("{minutes} minutes ago"),
        minutes => format!("{} hours ago", minutes / 60),
    }
}

#[derive(Deserialize)]
struct Unlock {
    credential: String,
    secret: String,
}

fn secret_of(text: &str) -> Option<[u8; 32]> {
    URL_SAFE_NO_PAD.decode(text).ok()?.try_into().ok()
}

/// Notes the look, and only then shows the board.
async fn open(State(keeper): State<Arc<Keeper>>, Json(unlock): Json<Unlock>) -> Response {
    let copy = keeper.copy();
    let opened = copy.as_ref().and_then(|copy| copy.open(&unlock.credential, secret_of(&unlock.secret)?));
    let (Some(copy), Some(opened)) = (copy, opened) else { return StatusCode::FORBIDDEN.into_response() };
    if let Err(error) = keeper.note(&copy.about, &opened.subject) {
        tracing::error!(%error, "a look could not be noted, so nothing is shown");
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    board(&keeper, &copy.about, &opened).into_response()
}

fn board(keeper: &Keeper, about: &About, opened: &Opened) -> Html {
    html! {
        main data-left=(about.ends_at - Timestamp::now().as_second()) {
            p.notice role="status" {
                @if !keeper.answers.load(Ordering::Relaxed) { "The server does not answer. " }
                "This is a copy from " (clock(&keeper.zone, about.made_at)) " (" (ago(about.made_at))
                "), for reading only. Things may have changed since."
            }
            p.notice.good role="status" data-back hidden { "The server is back. " a href=(keeper.sanatorium()) { "Go on" } }
            div.top { h1 { (about.ward) } button type="button" data-lock { "Lock" } }
            p.soft { "Opened by " (opened.name) ". It locks itself after two quiet minutes." }
            ul.beds {
                @for bed in &opened.beds {
                    li.free[bed.patient.is_none()] {
                        span.soft { (bed.name) }
                        @if let Some(patient) = &bed.patient {
                            strong { (patient.name) }
                            span { "born " (day(&patient.born)) }
                            span.soft { (number(patient.id)) " · since " (when(&keeper.zone, patient.admitted)) }
                        } @else { span { "free" } }
                    }
                }
            }
        }
    }
}

fn add_page(keeper: &Keeper) -> Html {
    page(
        "Add my key",
        None,
        html! {
            main.alone { div.card {
                p.icon aria-hidden="true" { "🔑" }
                div data-before {
                    h1 { "Add my key" }
                    p { "Your browser now asks for the key’s PIN and a touch, twice." }
                    p { button type="button" data-add disabled { "Begin" } }
                }
                div data-after hidden {
                    h1 { "Your key is ready" }
                    p { "It opens the ward’s copy when the server is down." }
                    p { a.button href={ (keeper.server) "/key" } { "Back to the Sanatorium" } }
                }
                (notice())
            } }
        },
    )
}

#[derive(Deserialize)]
struct Add {
    ticket: String,
    credential: String,
    secret: String,
}

/// The secret ends here: the server gets the public half.
async fn add_key(State(keeper): State<Arc<Keeper>>, Json(add): Json<Add>) -> StatusCode {
    let Some(secret) = secret_of(&add.secret) else { return StatusCode::BAD_REQUEST };
    let receiving = URL_SAFE_NO_PAD.encode(emergency_copy::receiving(secret));
    let key = NewKey { ticket: add.ticket, credential: add.credential, receiving };
    let url = format!("{}/computer/keys", keeper.server);
    match keeper.client.post(url).bearer_auth(&keeper.token).json(&key).send().await {
        Ok(answer) if answer.status().is_success() => {
            // So that the key opens the copy from now on, not only from the next one.
            let _ = keeper.meet().await;
            StatusCode::NO_CONTENT
        }
        Ok(_) => StatusCode::FORBIDDEN,
        Err(_) => StatusCode::BAD_GATEWAY,
    }
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    use super::*;
    use crate::emergency_copy::{Bed, Lying, Reader, make, receiving};

    const HOST: &str = "localhost:8182";
    const SECRET: [u8; 32] = [1; 32];

    struct Desk {
        folder: PathBuf,
        keeper: Arc<Keeper>,
    }

    impl Drop for Desk {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.folder);
        }
    }

    /// A staff computer whose copy was made `age` seconds ago, for an hour.
    fn desk(age: i64) -> Desk {
        let folder = std::env::temp_dir().join(format!("staff-computer-{}", secret::token_of(9).unwrap()));
        fs::create_dir_all(&folder).unwrap();
        let made_at = Timestamp::now().as_second() - age;
        let about =
            About { copy: 7, computer: "Desk".into(), ward: "Moonflower".into(), made_at, ends_at: made_at + 3600 };
        let (subject, name, credential) = ("nell-id".into(), "Nell".into(), "bmVsbA".into());
        let nell = Reader { subject, name, credential, receiving: receiving(SECRET) };
        let bea = Lying { id: 1001, name: "Bea Buttercup".into(), born: "1980-05-04".into(), admitted: made_at };
        let copy = make(about, &[nell], &[Bed { name: "Bed 1".into(), patient: Some(bea) }]).unwrap();
        let keeper = Arc::new(Keeper {
            host: HOST.into(),
            server: "http://sanatorium.test".into(),
            token: String::new(),
            folder: folder.clone(),
            zone: TimeZone::UTC,
            client: Client::builder().build().unwrap(),
            answers: AtomicBool::new(false),
            came: Mutex::new(None),
            notes: Mutex::new(()),
        });
        write(&keeper.copy_file(), &serde_json::to_vec(&copy).unwrap()).unwrap();
        Desk { folder, keeper }
    }

    impl Desk {
        async fn ask(
            &self,
            method: Method,
            path: &str,
            host: &str,
            origin: Option<&str>,
            body: String,
        ) -> (u16, String) {
            let mut request = Request::builder()
                .method(method)
                .uri(path)
                .header(header::HOST, host)
                .header(header::CONTENT_TYPE, "application/json");
            if let Some(origin) = origin {
                request = request.header(header::ORIGIN, origin);
            }
            let answer = app(self.keeper.clone()).oneshot(request.body(Body::from(body)).unwrap()).await.unwrap();
            let status = answer.status().as_u16();
            (status, String::from_utf8(answer.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap())
        }

        async fn open(&self, secret: [u8; 32]) -> (u16, String) {
            let body = format!(r#"{{"credential":"bmVsbA","secret":"{}"}}"#, URL_SAFE_NO_PAD.encode(secret));
            self.ask(Method::POST, "/open", HOST, Some("http://localhost:8182"), body).await
        }
    }

    #[tokio::test]
    async fn a_look_is_noted_and_then_shown() {
        let desk = desk(60);
        assert!(desk.ask(Method::GET, "/", HOST, None, String::new()).await.1.contains("1 minute ago"));
        assert_eq!(desk.open([2; 32]).await, (403, String::new()));
        assert!(desk.keeper.read_notes().is_empty());
        let (status, board) = desk.open(SECRET).await;
        assert!(status == 200 && board.contains("Bea Buttercup"));
        let notes = desk.keeper.read_notes();
        assert_eq!((notes.len(), notes[0].copy, notes[0].subject.as_str()), (1, 7, "nell-id"));
    }

    #[tokio::test]
    async fn what_cannot_be_noted_is_not_shown() {
        let desk = desk(60);
        // A folder where the notes should be.
        fs::create_dir(desk.keeper.notes_file()).unwrap();
        assert_eq!(desk.open(SECRET).await, (503, String::new()));
    }

    #[tokio::test]
    async fn an_old_copy_is_deleted_and_a_clock_turned_back_opens_nothing() {
        let old = desk(3600);
        assert_eq!(old.open(SECRET).await.0, 403);
        assert!(!old.keeper.copy_file().exists());

        let ahead = desk(-CLOCK - 60);
        assert_eq!(ahead.open(SECRET).await.0, 403);
        assert_eq!(desk(-60).open(SECRET).await.0, 200, "clocks differ a little");

        // The clock says it is fresh, but the time since it came says otherwise.
        let turned = desk(0);
        let made_at = turned.keeper.copy().unwrap().about.made_at;
        if let Some(long_ago) = Instant::now().checked_sub(Duration::from_secs(3600)) {
            *turned.keeper.came.lock().unwrap() = Some((made_at, long_ago));
            assert_eq!(turned.open(SECRET).await.0, 403);
            assert!(!turned.keeper.copy_file().exists());
        }
    }

    #[tokio::test]
    async fn the_browser_begins_in_the_sanatorium() {
        let desk = desk(60);
        desk.keeper.answers.store(true, Ordering::Relaxed);
        let request = Request::get("/start").header(header::HOST, HOST).body(Body::empty()).unwrap();
        let answer = app(desk.keeper.clone()).oneshot(request).await.unwrap();
        assert_eq!(answer.headers()[header::LOCATION], "http://sanatorium.test/#staff-computer=8182");
    }

    #[tokio::test]
    async fn only_this_computers_own_pages_are_answered() {
        let desk = desk(60);
        let body = format!(r#"{{"credential":"bmVsbA","secret":"{}"}}"#, URL_SAFE_NO_PAD.encode(SECRET));
        for (host, origin) in [
            (HOST, None),
            (HOST, Some("null")),
            (HOST, Some("https://elsewhere.test")),
            (HOST, Some("http://localhost:8181")),
            ("elsewhere.test:8182", Some("http://localhost:8182")),
        ] {
            let answer = desk.ask(Method::POST, "/open", host, origin, body.clone()).await;
            assert_eq!(answer, (403, String::new()), "{host} {origin:?}");
        }
        assert_eq!(desk.ask(Method::GET, "/", "elsewhere.test:8182", None, String::new()).await.0, 403);
        assert!(desk.keeper.read_notes().is_empty());
    }
}
