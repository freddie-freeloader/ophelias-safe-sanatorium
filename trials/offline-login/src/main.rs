//! A trial for phase C: how can staff open the ward board's emergency copy while the server is down?
//!
//! Everyone has a key pair that is made anew, each time, from something only they have: the secret their security key gives
//! after its PIN and a touch (WebAuthn's PRF extension), or a code they know. The server keeps the public halves alone and
//! seals each copy to the people of the ward. A staff computer holds the sealed copy and nothing that opens it.
//!
//! offline-login server <folder> <port>            registering, while all is well
//! offline-login copy <folder> <ward> <minutes>    makes the ward's emergency copy
//! offline-login device <folder> <port>            a staff computer without a server: reads <folder>/device alone
//! offline-login guess <folder>                    a thief with the staff computer's disk tries codes

use std::{
    error::Error,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{Json, Router, extract::State, http::StatusCode, response::Html, routing::get};
use jiff::Timestamp;
use kernoid_codec::base64::URL_SAFE_NO_PAD;
use kernoid_crypt::{
    Domain,
    password::{self, Cost},
    pq::{self, HybridKeys, HybridReceivingKey},
    seal::{self, Key},
};
use maud::html;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

type Outcome<T> = Result<T, Box<dyn Error>>;

const DOMAIN: Domain = Domain { label: "sanatorium/emergency", scheme: "sanatorium" };

/// What someone opens copies with.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Way {
    /// The security key's name for its credential.
    Key { credential: String },
    /// Its salt. The code is nowhere.
    Code { salt: String },
}

/// What the server knows of someone's way in: nothing secret.
#[derive(Clone, Serialize, Deserialize)]
struct Person {
    name: String,
    ward: String,
    way: Way,
    receiving: String,
}

#[derive(Serialize, Deserialize)]
struct SealedTo {
    /// Only for codes: a security key finds its own.
    name: Option<String>,
    way: Way,
    /// The name, and the key of the board.
    sealed: String,
}

#[derive(Serialize, Deserialize)]
struct Copy {
    about: About,
    to: Vec<SealedTo>,
    board: String,
}

/// In plain sight, but bound to what is sealed: another time or ward here, and nothing opens.
#[derive(Clone, Serialize, Deserialize)]
struct About {
    ward: String,
    made_at: i64,
    ends_at: i64,
}

impl About {
    fn bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("text and numbers")
    }
}

fn text(bytes: impl AsRef<[u8]>) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

fn bytes(text: &str) -> Outcome<Vec<u8>> {
    URL_SAFE_NO_PAD.decode(text).map_err(|_| "not base64url".into())
}

fn keys(secret: &[u8]) -> Outcome<HybridKeys> {
    Ok(HybridKeys::from_seed(DOMAIN, secret.try_into().map_err(|_| "a secret has 32 bytes")?))
}

fn keys_of_code(code: &str, salt: &str) -> Outcome<HybridKeys> {
    keys(&password::derive(code.as_bytes(), &bytes(salt)?, Cost::PROTECTED_KEY)?[..])
}

fn read<T: for<'a> Deserialize<'a>>(path: impl AsRef<Path>) -> Outcome<T> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

// ---- While all is well ----

fn register(folder: &Path, person: Person) -> Outcome<()> {
    let path = folder.join("server/people.json");
    let mut people: Vec<Person> = read(&path).unwrap_or_default();
    people.push(person);
    fs::create_dir_all(folder.join("server"))?;
    Ok(fs::write(path, serde_json::to_vec_pretty(&people)?)?)
}

#[derive(Deserialize)]
struct Register {
    name: String,
    ward: String,
    credential: Option<String>,
    secret: Option<String>,
    code: Option<String>,
}

/// Stands for a page of the Sanatorium, whose login has said who this is.
async fn registering(State(folder): State<Arc<PathBuf>>, Json(form): Json<Register>) -> StatusCode {
    let person = || -> Outcome<Person> {
        let (way, keys) = match (form.credential, form.secret, form.code) {
            (Some(credential), Some(secret), None) => (Way::Key { credential }, keys(&bytes(&secret)?)?),
            (None, None, Some(code)) => {
                let salt = text(&Key::random()?.as_bytes()[..16]);
                let keys = keys_of_code(&code, &salt)?;
                (Way::Code { salt }, keys)
            }
            _ => return Err("a security key or a code".into()),
        };
        Ok(Person { name: form.name, ward: form.ward, way, receiving: text(&keys.receiving().0) })
    };
    match person().and_then(|person| register(&folder, person)) {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(_) => StatusCode::BAD_REQUEST,
    }
}

fn make_copy(folder: &Path, ward: &str, minutes: i64) -> Outcome<()> {
    let people: Vec<Person> = read(folder.join("server/people.json"))?;
    let made_at = Timestamp::now().as_second();
    let about = About { ward: ward.into(), made_at, ends_at: made_at + minutes * 60 };
    let board = json!([
        { "bed": "Bed 1", "patient": "Bea Buttercup", "born": "1980-05-04" },
        { "bed": "Bed 2", "patient": null },
        { "bed": "Bed 3", "patient": "Tom Thistle", "born": "1971-11-30" },
    ]);
    let key = Key::random()?;
    let mut to = vec![];
    for person in people.into_iter().filter(|person| person.ward == ward) {
        let inside = serde_json::to_vec(&(&person.name, text(key.as_bytes())))?;
        let receiving = HybridReceivingKey(bytes(&person.receiving)?);
        let sealed = text(pq::seal(DOMAIN, &receiving, &about.bytes(), &inside)?);
        let name = matches!(person.way, Way::Code { .. }).then_some(person.name);
        to.push(SealedTo { name, way: person.way, sealed });
    }
    let board = text(seal::seal(&key, &about.bytes(), &serde_json::to_vec(&board)?)?);
    fs::create_dir_all(folder.join("device"))?;
    Ok(fs::write(folder.join("device/copy.json"), serde_json::to_vec(&Copy { about, to, board })?)?)
}

// ---- A staff computer, and no server ----

struct Device {
    folder: PathBuf,
    /// Added to the clock, to try what a wrong one does.
    shift: i64,
}

impl Device {
    fn now(&self) -> i64 {
        Timestamp::now().as_second() + self.shift
    }

    /// The copy, if there is one. One that is too old is deleted.
    fn copy(&self) -> Option<Copy> {
        let path = self.folder.join("copy.json");
        let copy: Copy = read(&path).ok()?;
        if copy.about.ends_at <= self.now() {
            let _ = fs::remove_file(path);
            return None;
        }
        Some(copy)
    }

    /// Notes the look, and only then gives the board.
    fn open(&self, unlock: &Unlock) -> Outcome<(String, About, Value)> {
        let copy = self.copy().ok_or("there is no copy")?;
        for to in &copy.to {
            let keys = match (&to.way, unlock) {
                (Way::Key { credential }, Unlock { credential: Some(used), secret: Some(secret), .. })
                    if credential == used =>
                {
                    keys(&bytes(secret)?)?
                }
                (Way::Code { salt }, Unlock { name: Some(name), code: Some(code), .. })
                    if to.name.as_ref() == Some(name) =>
                {
                    keys_of_code(code, salt)?
                }
                _ => continue,
            };
            let Ok(inside) = keys.open(&copy.about.bytes(), &bytes(&to.sealed)?) else { continue };
            let (name, key): (String, String) = serde_json::from_slice(&inside)?;
            let key = Key::from_slice(&bytes(&key)?).ok_or("a key has 32 bytes")?;
            let board = seal::open(&key, &copy.about.bytes(), &bytes(&copy.board)?)?;
            let mut looks = fs::OpenOptions::new().create(true).append(true).open(self.folder.join("looks"))?;
            writeln!(looks, "{} {name}", self.now())?;
            looks.sync_all()?;
            return Ok((name, copy.about, serde_json::from_slice(&board)?));
        }
        Err("nothing opens".into())
    }
}

#[derive(Deserialize)]
struct Unlock {
    credential: Option<String>,
    secret: Option<String>,
    name: Option<String>,
    code: Option<String>,
}

async fn opening(State(device): State<Arc<Device>>, Json(unlock): Json<Unlock>) -> (StatusCode, Html<String>) {
    match device.open(&unlock) {
        Ok((name, about, board)) => {
            let minutes = (device.now() - about.made_at) / 60;
            let page = html! {
                h1 { "Who lies where" }
                p role="status" { "The server is down. This copy is " (minutes) " minutes old, for reading only." }
                p { "Opened by " strong { (name) } }
                h2 { (about.ward) }
                ul { @for line in board.as_array().into_iter().flatten() {
                    li { (line["bed"].as_str().unwrap_or("?")) ": " (line["patient"].as_str().unwrap_or("free")) }
                } }
            };
            (StatusCode::OK, Html(page.into_string()))
        }
        Err(_) => {
            (StatusCode::FORBIDDEN, Html(html! { p role="alert" { "This does not open the copy." } }.into_string()))
        }
    }
}

/// Which security keys and names there are: what the browser needs to ask.
async fn ways(State(device): State<Arc<Device>>) -> Json<Value> {
    let to = device.copy().map(|copy| copy.to).unwrap_or_default();
    let credentials: Vec<_> = to
        .iter()
        .filter_map(|to| if let Way::Key { credential } = &to.way { Some(credential) } else { None })
        .collect();
    let names: Vec<_> = to.iter().filter_map(|to| to.name.as_ref()).collect();
    Json(json!({ "credentials": credentials, "names": names }))
}

async fn listen(port: &str, app: Router) -> Outcome<()> {
    let page = || async { Html(include_str!("page.html")) };
    let app = app.route("/", get(page));
    Ok(axum::serve(tokio::net::TcpListener::bind(format!("127.0.0.1:{port}")).await?, app).await?)
}

// ---- A thief ----

/// Tries codes of digits against a stolen copy, the shortest first, on one processor core.
fn guess(folder: &Path) -> Outcome<()> {
    let copy: Copy = read(folder.join("device/copy.json"))?;
    for to in &copy.to {
        let Way::Code { salt } = &to.way else { continue };
        let name = to.name.as_deref().unwrap_or("?");
        let start = Instant::now();
        let mut tries = 0u32;
        let mut found = None;
        'all: for digits in 1..=9usize {
            for number in 0..10u64.pow(digits as u32) {
                if start.elapsed() > Duration::from_secs(5) {
                    break 'all;
                }
                let code = format!("{number:0digits$}");
                tries += 1;
                if keys_of_code(&code, salt)?.open(&copy.about.bytes(), &bytes(&to.sealed)?).is_ok() {
                    found = Some(code);
                    break 'all;
                }
            }
        }
        let each = start.elapsed().as_secs_f64() / f64::from(tries);
        println!("{}", json!({ "name": name, "found": found, "tries": tries, "ms_each": each * 1000.0 }));
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Outcome<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["server", folder, port] => {
            let app = Router::new().route("/register", axum::routing::post(registering));
            listen(port, app.with_state(Arc::new(folder.into()))).await
        }
        ["copy", folder, ward, minutes] => make_copy(Path::new(folder), ward, minutes.parse()?),
        ["device", folder, port] => {
            let shift = std::env::var("TRIAL_CLOCK_SHIFT").map_or(Ok(0), |shift| shift.parse())?;
            let device = Device { folder: Path::new(folder).join("device"), shift };
            let app = Router::new().route("/ways", get(ways)).route("/open", axum::routing::post(opening));
            listen(port, app.with_state(Arc::new(device))).await
        }
        ["guess", folder] => guess(Path::new(folder)),
        _ => Err("offline-login server|copy|device|guess <folder> …".into()),
    }
}
