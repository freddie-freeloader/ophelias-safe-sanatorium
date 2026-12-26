//! The program without a kernoid: sessions made by hand, the way kernoid-auth keeps them, and a database of its own for each
//! test (dev/with-database.sh). As in real use, the program works as `sanatorium_app`.

use std::{collections::BTreeMap, sync::Arc};

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use jiff::{SignedDuration, Timestamp, tz::TimeZone};
use kernoid_auth::{
    relying::{Principal, Settings},
    sessions::{MemorySessions, Session, Sessions},
};
use kernoid_codec::base64::URL_SAFE_NO_PAD;
use sanatorium::{
    computers::{self, NewKey},
    emergency_copy::{self, Copy, Note},
    house::House,
    parts::Edition,
    web,
};
use sqlx::{Executor, PgPool, postgres::PgPoolOptions};
use tower::ServiceExt;

const ORIGIN: &str = "http://sanatorium.test";

/// A house with two wards of two beds, and its staff: the name is the cookie and the account's id.
struct Opened {
    app: Router,
    /// As the owner of the database, to look behind the pages.
    db: PgPool,
}

struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: String,
}

impl Answer {
    fn location(&self) -> &str {
        assert_eq!(self.status, StatusCode::SEE_OTHER, "{}", self.body);
        self.headers[header::LOCATION].to_str().unwrap()
    }
}

async fn open(db: PgPool, edition: Edition) -> Opened {
    let house = r#"
        [[ward]]
        name = "Moonflower"
        beds = ["Bed 1", "Bed 2"]
        staff = ["nell", "dahlia"]
        [[ward]]
        name = "Starlight"
        beds = ["Bed 1", "Bed 2"]
        staff = ["nico", "dahlia"]"#;
    toml::from_str::<House>(house).unwrap().write(&db).await.unwrap();

    let sessions = MemorySessions::default();
    for (who, roles) in [
        ("nell", &["nurse"][..]),
        ("nico", &["nurse"]),
        ("dahlia", &["doctor"]),
        ("fern", &["front_desk"]),
        ("nobody", &["nurse"]),
        ("vera", &[]),
        ("librarian", &["librarian"]),
        ("<img src=x>", &["doctor"]),
    ] {
        let principal = Principal {
            subject: who.into(),
            tenant: None,
            roles: roles.iter().map(|role| role.to_string()).collect(),
            name: Some(who.into()),
            email: None,
            session: None,
            service: false,
        };
        let expires_at = Timestamp::now() + SignedDuration::from_hours(1);
        let cookie = if who.starts_with('<') { "strange" } else { who };
        sessions.put(cookie, Session { principal, id_token: "token".into(), expires_at }).await.unwrap();
    }
    let login = Settings {
        issuer: "http://login.test".into(),
        client_id: "sanatorium".into(),
        client_secret: None,
        redirect_uri: format!("{ORIGIN}/auth/callback"),
        scopes: vec![],
        roles_claim: None,
        allow_private: true,
        trust_proxy: false,
    };
    let few_rights = PgPoolOptions::new()
        .max_connections(4)
        .after_connect(|connection, _| {
            Box::pin(async move { connection.execute("SET ROLE sanatorium_app").await.map(drop) })
        })
        .connect_with((*db.connect_options()).clone())
        .await
        .unwrap();
    let parts = edition.with(&BTreeMap::new()).unwrap();
    let app = web::app(login, Arc::new(sessions), edition, parts, TimeZone::UTC, 8182, few_rights).unwrap();
    Opened { app, db }
}

impl Opened {
    async fn ask(&self, request: Request<Body>) -> Answer {
        let (head, body) = self.app.clone().oneshot(request).await.unwrap().into_parts();
        let body = body.collect().await.unwrap().to_bytes();
        Answer { status: head.status, headers: head.headers, body: String::from_utf8_lossy(&body).into_owned() }
    }

    async fn get(&self, who: &str, path: &str) -> Answer {
        let request = Request::get(path).header(header::COOKIE, format!("kernoid-auth={who}"));
        self.ask(request.body(Body::empty()).unwrap()).await
    }

    async fn post(&self, who: &str, path: &str, form: &str) -> Answer {
        let request = Request::post(path)
            .header(header::COOKIE, format!("kernoid-auth={who}"))
            .header(header::ORIGIN, ORIGIN)
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
        self.ask(request.body(Body::from(form.to_owned())).unwrap()).await
    }

    async fn bed(&self, ward: &str, bed: &str) -> i64 {
        sqlx::query_scalar("SELECT b.id FROM beds b JOIN wards w ON w.id = b.ward WHERE w.name = $1 AND b.name = $2")
            .bind(ward)
            .bind(bed)
            .fetch_one(&self.db)
            .await
            .unwrap()
    }

    /// Bea Buttercup, admitted by Nell to the first bed of Moonflower. Gives her id.
    async fn bea(&self) -> i64 {
        let bed = self.bed("Moonflower", "Bed 1").await;
        let answer = self.post("nell", "/patients/new", &format!("{BEA}&bed={bed}")).await;
        answer.location().strip_prefix("/patients/").unwrap().parse().unwrap()
    }

    async fn place(&self, patient: i64) -> i64 {
        sqlx::query_scalar("SELECT place FROM patient_now WHERE id = $1")
            .bind(patient)
            .fetch_one(&self.db)
            .await
            .unwrap()
    }

    /// The log about a patient, the oldest first: who, what and why.
    async fn log(&self, patient: i64) -> Vec<String> {
        sqlx::query_scalar(
            "SELECT name || ' ' || what || ' ' || why FROM looks WHERE patients @> ARRAY[$1] ORDER BY id",
        )
        .bind(patient)
        .fetch_all(&self.db)
        .await
        .unwrap()
    }
}

const BEA: &str = "given_name=Bea&family_name=Buttercup&born=1980-05-04&contact=";

#[sqlx::test]
async fn without_a_login_every_page_leads_to_the_welcome(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    let pages = [
        "/",
        "/patients",
        "/patients/new",
        "/patients/1001",
        "/patients/1001/looks",
        "/wards",
        "/emergency",
        "/key",
        "/computers",
        "/x",
    ];
    for path in pages {
        assert_eq!(house.get("made-up", path).await.location(), "/welcome", "{path}");
        let request = Request::get(path).body(Body::empty()).unwrap();
        assert_eq!(house.ask(request).await.location(), "/welcome", "{path}");
    }
    assert_eq!(house.post("made-up", "/patients/new", BEA).await.location(), "/welcome");
    assert_eq!(house.get("made-up", "/welcome").await.status, StatusCode::OK);
}

#[sqlx::test]
async fn a_role_is_needed_and_must_be_one_of_ours(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    for who in ["vera", "librarian"] {
        for path in ["/", "/patients", "/wards", "/emergency"] {
            let answer = house.get(who, path).await;
            assert_eq!(answer.status, StatusCode::FORBIDDEN);
            assert!(answer.body.contains("No role yet"));
        }
    }
}

#[sqlx::test]
async fn each_edition_has_its_own_parts(db: PgPool) {
    let hospital = open(db.clone(), Edition::Hospital).await;
    let practice = open(db, Edition::Practice).await;
    for (path, in_hospital, in_practice) in [
        ("/patients", 200, 200),
        ("/wards", 200, 404),
        ("/emergency", 200, 404),
        ("/operations", 200, 404),
        ("/waiting-room", 404, 200),
    ] {
        assert_eq!(hospital.get("nell", path).await.status, in_hospital, "{path} in the hospital");
        assert_eq!(practice.get("nell", path).await.status, in_practice, "{path} in the practice");
    }
    let home = practice.get("nell", "/").await.body;
    assert!(home.contains("Practice edition") && home.contains("Waiting room") && !home.contains("Operations"));
}

#[sqlx::test]
async fn a_name_is_text_and_never_html(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    assert!(!house.get("strange", "/").await.body.contains("<img"));
    let form = "given_name=%3Cimg+src%3Dx%3E&family_name=%22%3E%3Cb%3E&born=1980-05-04&contact=%3Cscript%3E&bed=";
    let at = house.post("fern", "/patients/new", form).await.location().to_owned();
    for path in [at.clone(), format!("{at}/correct"), "/patients".into()] {
        let body = house.get("fern", &path).await.body;
        assert!(body.contains("&lt;img src=x&gt;"), "{path}");
        assert!(!body.contains("<img") && !body.contains("<b>") && !body.contains("<script>"), "{path}");
    }
}

#[sqlx::test]
async fn pages_are_not_kept_and_load_nothing_from_elsewhere(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    let record = format!("/patients/{}", house.bea().await);
    for path in ["/", "/welcome", "/patients", "/wards", "/emergency", &record, "/static/style.css", "/static/app.js"] {
        let answer = house.get("nell", path).await;
        assert_eq!(answer.status, StatusCode::OK, "{path}");
        assert!(answer.headers[header::CONTENT_SECURITY_POLICY].to_str().unwrap().starts_with("default-src 'none'"));
        for elsewhere in ["http://", "https://", "url(//"] {
            // This computer itself is not elsewhere: the way to the emergency copy.
            assert!(!answer.body.replace("http://localhost:", "").contains(elsewhere), "{path}");
        }
        if !path.starts_with("/static") {
            assert_eq!(answer.headers[header::CACHE_CONTROL], "no-store", "{path}");
        }
        if let Some((_, rest)) = answer.body.split_once("<title>") {
            assert!(!rest.split_once("</title>").unwrap().0.contains("Bea"), "{path}: browsers keep titles");
        }
    }
}

#[sqlx::test]
async fn other_sites_cannot_change_anything(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    for origin in [None, Some("null"), Some("http://login.sanatorium.test"), Some("https://sanatorium.test")] {
        let mut request = Request::post("/patients/new")
            .header(header::COOKIE, "kernoid-auth=fern")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
        if let Some(origin) = origin {
            request = request.header(header::ORIGIN, origin);
        }
        let answer = house.ask(request.body(Body::from(BEA)).unwrap()).await;
        assert_eq!(answer.status, StatusCode::FORBIDDEN, "{origin:?}");
    }
    let patients: i64 = sqlx::query_scalar("SELECT count(*) FROM patients").fetch_one(&house.db).await.unwrap();
    assert_eq!(patients, 0);
}

#[sqlx::test]
async fn from_admission_to_discharge_and_every_look_is_logged(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    let bea = house.bea().await;
    let at = format!("/patients/{bea}");
    assert!(house.get("nell", "/wards").await.body.contains("Bea Buttercup"));
    assert!(house.get("nell", &at).await.body.contains("Moonflower, Bed 1"));

    // Another bed of the ward.
    let (place, bed) = (house.place(bea).await, house.bed("Moonflower", "Bed 2").await);
    let moved = house.post("nell", &format!("{at}/bed"), &format!("bed={bed}&place={place}")).await;
    assert_eq!(moved.location(), at);
    assert!(house.get("dahlia", &at).await.body.contains("Moved to <strong>Moonflower, Bed 2</strong>"));

    let looks = house.get("nell", &format!("{at}/looks")).await.body;
    assert!(looks.contains("dahlia") && looks.contains("Own ward"));

    // Home. The bed is free, and the ward no longer sees her; the front desk does.
    let home = house.post("nell", &format!("{at}/discharge"), &format!("place={}", house.place(bea).await)).await;
    assert_eq!(home.location(), "/wards?done=discharged");
    assert_eq!(house.get("nell", &at).await.status, StatusCode::FORBIDDEN);
    assert!(!house.get("nell", "/wards").await.body.contains("Bea"));
    let record = house.get("fern", &at).await.body;
    assert!(record.contains("Discharged") && record.contains("Admitted to <strong>Moonflower, Bed 1</strong>"));

    assert_eq!(
        house.log(bea).await,
        [
            "nell board own_ward",
            "nell record own_ward",
            "dahlia record own_ward",
            "nell looks own_ward",
            "fern record front_desk",
        ]
    );
}

#[sqlx::test]
async fn staff_see_their_own_ward_only(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    let bea = house.bea().await;
    let place = house.place(bea).await;
    for who in ["nico", "nobody"] {
        for path in ["", "/correct", "/looks"] {
            let answer = house.get(who, &format!("/patients/{bea}{path}")).await;
            assert_eq!(answer.status, StatusCode::FORBIDDEN);
            assert!(!answer.body.contains("Bea"));
            // The same answer for someone who does not exist, so that nobody can try numbers.
            let nobody = house.get(who, &format!("/patients/9999{path}")).await;
            assert_eq!((nobody.status, nobody.body), (answer.status, answer.body));
        }
        for (path, form) in [
            ("correct", format!("{BEA}&version=1")),
            ("bed", format!("bed=1&place={place}")),
            ("bed", "bed=2&place=".into()),
            ("discharge", format!("place={place}")),
        ] {
            let answer = house.post(who, &format!("/patients/{bea}/{path}"), &form).await;
            assert_eq!(answer.status, StatusCode::FORBIDDEN, "{who} {path}");
        }
        assert!(!house.get(who, "/wards").await.body.contains("Bea"));
        assert!(!house.get(who, "/patients").await.body.contains("Bea"));
        assert!(!house.post(who, "/patients", "q=buttercup").await.body.contains("Bea"));
    }
    assert_eq!(house.place(bea).await, place);
    assert_eq!(house.log(bea).await, [""; 0]);

    // On the move to the other ward, the right to see her moves along.
    let bed = house.bed("Starlight", "Bed 1").await;
    let moved = house.post("nell", &format!("/patients/{bea}/bed"), &format!("bed={bed}&place={place}")).await;
    assert_eq!(moved.location(), "/wards?done=moved");
    assert_eq!(house.get("nell", &format!("/patients/{bea}")).await.status, StatusCode::FORBIDDEN);
    assert_eq!(house.get("nico", &format!("/patients/{bea}")).await.status, StatusCode::OK);
}

#[sqlx::test]
async fn who_leaves_a_ward_stops_seeing_it(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    let bea = house.bea().await;
    let without_nell = "[[ward]]\nname = \"Moonflower\"\nbeds = []\nstaff = [\"dahlia\"]";
    let file = toml::from_str::<House>(without_nell).unwrap();
    file.write(&house.db).await.unwrap();
    file.write(&house.db).await.unwrap();
    assert_eq!(house.get("nell", &format!("/patients/{bea}")).await.status, StatusCode::FORBIDDEN);
    assert_eq!(house.get("dahlia", &format!("/patients/{bea}")).await.status, StatusCode::OK);
}

#[sqlx::test]
async fn emergency_access_needs_a_reason_is_logged_and_ends_by_itself(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    let bea = house.bea().await;
    let at = format!("/patients/{bea}");
    let who = "given_name=bea&family_name=BUTTERCUP&born=1980-05-04";

    for reason in ["", "++", "help"] {
        let answer = house.post("nico", "/emergency", &format!("number=&{who}&reason={reason}")).await;
        assert_eq!(answer.status, StatusCode::UNPROCESSABLE_ENTITY);
    }
    let wrong = "number=&given_name=Bea&family_name=Buttercup&born=1980-05-05&reason=She+fainted+here";
    assert_eq!(house.post("nico", "/emergency", wrong).await.status, StatusCode::NOT_FOUND);
    assert_eq!(house.get("nico", &at).await.status, StatusCode::FORBIDDEN);

    let answer = house.post("nico", "/emergency", &format!("number=&{who}&reason=She+fainted+here")).await;
    assert_eq!(answer.location(), at);
    let record = house.get("nico", &at).await;
    assert!(record.body.contains("Emergency access until") && record.body.contains("Bea Buttercup"));
    // For reading, by the one who asked.
    assert!(!record.body.contains("Discharge"));
    let place = house.place(bea).await;
    for (path, form) in [("correct", format!("{BEA}&version=1")), ("discharge", format!("place={place}"))] {
        let answer = house.post("nico", &format!("{at}/{path}"), &form).await;
        assert_eq!(answer.status, StatusCode::FORBIDDEN);
    }
    assert_eq!(house.get("nobody", &at).await.status, StatusCode::FORBIDDEN);

    // Her ward sees it.
    let looks = house.get("nell", &format!("{at}/looks")).await.body;
    assert!(looks.contains("nico") && looks.contains("“She fainted here”") && looks.contains("🚨 Emergency"));
    assert_eq!(house.log(bea).await, ["nico emergency emergency", "nico record emergency", "nell looks own_ward"]);
    let in_vain: i64 = sqlx::query_scalar("SELECT count(*) FROM looks WHERE what = 'emergency_in_vain'")
        .fetch_one(&house.db)
        .await
        .unwrap();
    assert_eq!(in_vain, 1);

    // An hour later.
    let minutes: i64 = sqlx::query_scalar("SELECT extract(epoch FROM until - since)::bigint / 60 FROM emergencies")
        .fetch_one(&house.db)
        .await
        .unwrap();
    assert_eq!(minutes, 60);
    sqlx::query("UPDATE emergencies SET since = since - interval '60 minutes', until = until - interval '60 minutes'")
        .execute(&house.db)
        .await
        .unwrap();
    assert_eq!(house.get("nico", &at).await.status, StatusCode::FORBIDDEN);
}

#[sqlx::test]
async fn a_correction_keeps_the_old_values(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    let bea = house.bea().await;
    let at = format!("/patients/{bea}");
    let corrected = "given_name=Bea&family_name=Butterblume&born=1980-05-04&contact=";
    assert_eq!(house.post("nell", &format!("{at}/correct"), &format!("{corrected}&version=1")).await.location(), at);
    let record = house.get("nell", &at).await.body;
    assert!(record.contains("<h1>Bea Butterblume</h1>"));
    assert!(record.contains("<del>Buttercup</del>") && record.contains("<ins>Butterblume</ins>"));

    // From a page that is older than that: refused, and nothing is lost.
    let late = house.post("dahlia", &format!("{at}/correct"), &format!("{BEA}&version=1")).await;
    assert_eq!(late.status, StatusCode::CONFLICT);
    // Nothing new is no correction.
    house.post("nell", &format!("{at}/correct"), &format!("{corrected}&version=2")).await.location();
    let wrong =
        house.post("nell", &format!("{at}/correct"), "given_name=&family_name=X&born=&contact=&version=2").await;
    assert_eq!(wrong.status, StatusCode::UNPROCESSABLE_ENTITY);
    let versions: i64 = sqlx::query_scalar("SELECT count(*) FROM patient_versions").fetch_one(&house.db).await.unwrap();
    assert_eq!(versions, 2);
}

#[sqlx::test]
async fn a_bed_holds_one_patient(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    let bea = house.bea().await;
    let taken = house.bed("Moonflower", "Bed 1").await;
    let form = "given_name=Tom&family_name=Thistle&born=1970-01-01&contact=";
    let answer = house.post("nell", "/patients/new", &format!("{form}&bed={taken}")).await;
    assert_eq!(answer.status, StatusCode::UNPROCESSABLE_ENTITY);

    // Two at the same moment: one gets the bed, the other is told, and nothing is half done.
    let tom = house.post("fern", "/patients/new", &format!("{form}&bed=")).await.location().to_owned();
    let bed = house.bed("Moonflower", "Bed 2").await;
    let (move_bea, admit_tom) = (format!("bed={bed}&place={}", house.place(bea).await), format!("bed={bed}&place="));
    let (bea_at, tom_at) = (format!("/patients/{bea}/bed"), format!("{tom}/bed"));
    let (one, other) = tokio::join!(house.post("nell", &bea_at, &move_bea), house.post("fern", &tom_at, &admit_tom));
    let mut answers = [one.status, other.status];
    answers.sort();
    assert_eq!(answers, [StatusCode::SEE_OTHER, StatusCode::CONFLICT]);
    let (in_bed, stays): (i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM places WHERE bed = $1 AND until IS NULL), (SELECT count(*) FROM patient_now WHERE stay IS NOT NULL AND place IS NULL)",
    )
    .bind(bed)
    .fetch_one(&house.db)
    .await
    .unwrap();
    assert_eq!((in_bed, stays), (1, 0));
    assert!(house.place(bea).await > 0);
}

#[sqlx::test]
async fn the_same_person_is_not_added_twice_by_accident(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    let bea = house.bea().await;
    let bed = house.bed("Starlight", "Bed 1").await;
    let again = format!("given_name=BEA&family_name=buttercup&born=1980-05-04&contact=secret&bed={bed}");

    // Nico learns that she is known, and her number; no more.
    let answer = house.post("nico", "/patients/new", &again).await;
    assert_eq!(answer.status, StatusCode::OK);
    assert!(answer.body.contains("Is it the same person?") && answer.body.contains(&format!("P-{bea}")));
    assert!(!answer.body.contains("Moonflower"));
    assert_eq!(house.log(bea).await, ["nico known arrival"]);
    // She is in a bed: that is not his to change.
    let answer = house.post("nico", "/patients/new", &format!("{again}&same={bea}")).await;
    assert_eq!(answer.status, StatusCode::CONFLICT);

    // Once home, she can come back, to his ward, as the same person.
    house.post("nell", &format!("/patients/{bea}/discharge"), &format!("place={}", house.place(bea).await)).await;
    let answer = house.post("nico", "/patients/new", &format!("{again}&same={bea}")).await;
    assert_eq!(answer.location(), format!("/patients/{bea}"));
    let record = house.get("nico", &format!("/patients/{bea}")).await.body;
    assert!(record.contains("Starlight, Bed 1") && !record.contains("secret"));

    // An id that does not fit the name opens nobody's record: it asks again.
    let other = "given_name=Tom&family_name=Thistle&born=1970-01-01&contact=";
    let tom = house.post("fern", "/patients/new", &format!("{other}&bed=")).await.location().to_owned();
    let tom = tom.strip_prefix("/patients/").unwrap();
    let bed = house.bed("Starlight", "Bed 2").await;
    let forged = format!("{BEA}&bed={bed}&same={tom}");
    assert!(house.post("nico", "/patients/new", &forged).await.body.contains("Is it the same person?"));
    assert_eq!(house.get("nico", &format!("/patients/{tom}")).await.status, StatusCode::FORBIDDEN);
    // And someone else may have the same name.
    let new = house.post("fern", "/patients/new", &format!("{BEA}&bed=&same=new")).await;
    assert_ne!(new.location(), format!("/patients/{bea}"));
}

#[sqlx::test]
async fn a_nurse_needs_a_bed_of_their_own_ward(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    let elsewhere = house.bed("Starlight", "Bed 1").await.to_string();
    for bed in ["", &elsewhere, "999", "x"] {
        let answer = house.post("nell", "/patients/new", &format!("{BEA}&bed={bed}")).await;
        assert_eq!(answer.status, StatusCode::UNPROCESSABLE_ENTITY, "{bed}");
    }
    assert_eq!(
        house.post("fern", "/patients/new", &format!("{BEA}&bed={elsewhere}")).await.status,
        StatusCode::SEE_OTHER
    );
}

#[sqlx::test]
async fn people_are_found_by_name_birth_date_and_number(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    let bea = house.bea().await;
    let number = bea.to_string();
    for (search, found) in [
        ("butter", true),
        ("BEA+buttercup", true),
        ("cup+1980-05-04", true),
        ("P-{}", true),
        ("{}", true),
        ("tom", false),
        ("bea+tom", false),
        ("%25", false),
        ("_", false),
    ] {
        let search = search.replace("{}", &number);
        let answer = house.post("fern", "/patients", &format!("q={search}")).await;
        assert_eq!(answer.body.contains("Bea Buttercup"), found, "{search}");
    }
}

#[sqlx::test]
async fn in_a_practice_the_small_team_sees_everyone_and_it_is_logged(db: PgPool) {
    let house = open(db, Edition::Practice).await;
    let at = house.post("fern", "/patients/new", BEA).await.location().to_owned();
    let record = house.get("nobody", &at).await;
    assert!(record.body.contains("Bea Buttercup") && !record.body.contains("Bed"));
    assert_eq!(house.log(at.strip_prefix("/patients/").unwrap().parse().unwrap()).await, ["nobody record small_team"]);
}

#[sqlx::test]
async fn the_program_cannot_change_what_was_written(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    let bea = house.bea().await;
    house.get("nell", &format!("/patients/{bea}")).await;
    house.post("nell", &format!("/patients/{bea}/discharge"), &format!("place={}", house.place(bea).await)).await;

    let mut app = house.db.acquire().await.unwrap();
    app.execute("SET ROLE sanatorium_app").await.unwrap();
    for table in [
        "computers",
        "security_keys",
        "copies",
        "looks",
        "patient_versions",
        "patients",
        "emergencies",
        "stays",
        "places",
        "wards",
        "beds",
        "ward_staff",
    ] {
        for sql in [format!("DELETE FROM {table}"), format!("TRUNCATE {table} CASCADE")] {
            assert!(app.execute(sqlx::AssertSqlSafe(sql.clone())).await.is_err(), "{sql}");
        }
    }
    for sql in [
        "UPDATE looks SET name = 'x'",
        "UPDATE security_keys SET receiving = ''",
        "UPDATE copies SET patients = '{}'",
        "INSERT INTO computers (name, ward, tablet, token_hash) VALUES ('x', 1, false, '')",
        "UPDATE patient_versions SET given_name = 'x'",
        "UPDATE emergencies SET until = now()",
        "UPDATE stays SET since = now()",
        "UPDATE places SET bed = 1",
        "UPDATE stays SET until = now()",
        "UPDATE places SET until = NULL",
        "INSERT INTO ward_staff (ward, subject) VALUES (1, 'x')",
    ] {
        assert!(app.execute(sql).await.is_err(), "{sql}");
    }
}

#[sqlx::test]
async fn what_cannot_be_logged_is_not_shown(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    let bea = house.bea().await;
    house.db.execute("REVOKE INSERT ON looks FROM sanatorium_app").await.unwrap();
    for path in [format!("/patients/{bea}"), format!("/patients/{bea}/looks"), "/wards".into(), "/patients".into()] {
        let answer = house.get("nell", &path).await;
        assert_eq!(answer.status, StatusCode::SERVICE_UNAVAILABLE, "{path}");
        assert!(!answer.body.contains("Bea"), "{path}");
    }
}

// ---- Phase C: the emergency copy ----

const DESK: &str = "Moonflower desk";

impl Opened {
    async fn computer(&self, name: &str, tablet: bool) -> String {
        computers::add(&self.db, name, "Moonflower", tablet).await.unwrap()
    }

    /// As a staff computer asks.
    async fn device(&self, token: &str, method: &str, path: &str, body: &impl serde::Serialize) -> Answer {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header(header::CONTENT_TYPE, "application/json");
        self.ask(request.body(Body::from(serde_json::to_vec(body).unwrap())).unwrap()).await
    }

    async fn copy(&self, token: &str) -> Copy {
        let answer = self.device(token, "GET", "/computer/copy", &()).await;
        assert_eq!(answer.status, StatusCode::OK);
        serde_json::from_str(&answer.body).unwrap()
    }

    async fn ticket(&self, who: &str) -> String {
        let page = self.post(who, "/key", "").await.body;
        page.split_once("/add#").unwrap().1.split_once('"').unwrap().0.to_owned()
    }

    /// Adds a key whose secret is `secret`, with the credential's name `credential`.
    async fn add_key(&self, token: &str, ticket: &str, credential: &str, secret: [u8; 32]) -> StatusCode {
        let receiving = URL_SAFE_NO_PAD.encode(emergency_copy::receiving(secret));
        let key = NewKey { ticket: ticket.into(), credential: credential.into(), receiving };
        self.device(token, "POST", "/computer/keys", &key).await.status
    }
}

#[sqlx::test]
async fn a_copy_opens_for_the_nurses_and_doctors_of_the_ward_alone(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    let desk = house.computer(DESK, false).await;
    for (who, credential, secret) in [("nell", "bmVsbA", 1), ("nico", "bmljbw", 2), ("dahlia", "ZGFobGlh", 3)] {
        let ticket = house.ticket(who).await;
        assert_eq!(house.add_key(&desk, &ticket, credential, [secret; 32]).await, StatusCode::NO_CONTENT);
        // Each ticket works once.
        assert_eq!(house.add_key(&desk, &ticket, credential, [secret; 32]).await, StatusCode::FORBIDDEN);
    }
    house.bea().await;
    let copy = house.copy(&desk).await;
    let opened = copy.open("bmVsbA", [1; 32]).unwrap();
    assert_eq!((opened.subject.as_str(), opened.beds.len()), ("nell", 2));
    assert_eq!(opened.beds[0].patient.as_ref().unwrap().name, "Bea Buttercup");
    assert!(copy.open("ZGFobGlh", [3; 32]).is_some());
    assert!(copy.open("bmljbw", [2; 32]).is_none(), "nico works on Starlight");
    assert_eq!(copy.about.ends_at - copy.about.made_at, 8 * 3600);
    let tablet = house.computer("Moonflower tablet", true).await;
    let about = house.copy(&tablet).await.about;
    assert_eq!(about.ends_at - about.made_at, 2 * 3600);

    // Off the ward, or the key removed or replaced: not in the next copy.
    toml::from_str::<House>("[[ward]]\nname = \"Moonflower\"\nbeds = []\nstaff = [\"nell\"]")
        .unwrap()
        .write(&house.db)
        .await
        .unwrap();
    assert!(house.copy(&desk).await.open("ZGFobGlh", [3; 32]).is_none());
    let ticket = house.ticket("nell").await;
    house.add_key(&desk, &ticket, "bmV3", [4; 32]).await;
    let copy = house.copy(&desk).await;
    assert!(copy.open("bmVsbA", [1; 32]).is_none() && copy.open("bmV3", [4; 32]).is_some());
    house.post("nell", "/key/remove", "").await;
    assert!(house.copy(&desk).await.credentials().is_empty());
}

#[sqlx::test]
async fn only_staff_computers_get_copies_and_a_lost_one_gets_none(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    let desk = house.computer(DESK, false).await;
    for token in ["", "made-up"] {
        assert_eq!(house.device(token, "GET", "/computer/copy", &()).await.status, StatusCode::UNAUTHORIZED);
    }
    // Being logged in is not enough.
    assert_eq!(house.get("nell", "/computer/copy").await.status, StatusCode::UNAUTHORIZED);
    // A new token ends the old one.
    let newer = house.computer(DESK, false).await;
    assert_eq!(house.device(&desk, "GET", "/computer/copy", &()).await.status, StatusCode::UNAUTHORIZED);
    house.copy(&newer).await;

    let id: i64 = sqlx::query_scalar("SELECT id FROM computers").fetch_one(&house.db).await.unwrap();
    let lost = format!("/computers/{id}/lost");
    assert_eq!(house.post("nico", &lost, "").await.status, StatusCode::NOT_FOUND);
    assert!(!house.get("nico", "/computers").await.body.contains(DESK));
    house.copy(&newer).await;
    let ticket = house.ticket("nell").await;
    assert_eq!(house.post("nell", &lost, "").await.location(), "/computers?done=lost");
    assert_eq!(house.device(&newer, "GET", "/computer/copy", &()).await.status, StatusCode::GONE);
    assert_eq!(house.add_key(&newer, &ticket, "bmVsbA", [1; 32]).await, StatusCode::GONE);
    assert!(house.get("nell", "/computers").await.body.contains("Reported lost"));
}

#[sqlx::test]
async fn looks_without_the_server_join_the_log_once(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    let (desk, other) = (house.computer(DESK, false).await, house.computer("Another desk", false).await);
    let ticket = house.ticket("nell").await;
    house.add_key(&desk, &ticket, "bmVsbA", [1; 32]).await;
    let bea = house.bea().await;
    let copy = house.copy(&desk).await.about.copy;
    // The same people and patients: the same row. Others: a new one.
    assert_eq!(house.copy(&desk).await.about.copy, copy);
    house.post("nell", &format!("/patients/{bea}/discharge"), &format!("place={}", house.place(bea).await)).await;
    assert_ne!(house.copy(&desk).await.about.copy, copy);

    let now = Timestamp::now().as_second();
    let note = |id: &str, copy, subject: &str, at| Note { id: id.into(), copy, subject: subject.into(), at };
    let notes = [note("a", copy, "nell", now - 600), note("b", copy, "nell", now + 9999), note("c", copy, "nico", now)];
    for _ in 0..2 {
        let answer = house.device(&desk, "POST", "/computer/looks", &notes).await;
        assert_eq!(serde_json::from_str::<Vec<String>>(&answer.body).unwrap(), ["a", "b"], "nico was not in it");
    }
    let answer = house.device(&other, "POST", "/computer/looks", &[note("d", copy, "nell", now)]).await;
    assert_eq!(answer.body, "[]", "not a copy of this computer");
    assert_eq!(house.log(bea).await, ["nell copy own_ward", "nell copy own_ward"]);
    let (early, future): (i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE at < now() - interval '9 minutes'), count(*) FILTER (WHERE at > now()) FROM looks",
    )
    .fetch_one(&house.db)
    .await
    .unwrap();
    assert_eq!((early, future), (1, 0));
    assert!(house.get("fern", &format!("/patients/{bea}/looks")).await.body.contains("on Moonflower desk"));
}

#[sqlx::test]
async fn keys_are_for_nurses_and_doctors_and_must_be_real(db: PgPool) {
    let house = open(db, Edition::Hospital).await;
    let desk = house.computer(DESK, false).await;
    for answer in [house.get("fern", "/key").await, house.post("fern", "/key", "").await] {
        assert_eq!(answer.status, StatusCode::FORBIDDEN);
    }
    let ticket = house.ticket("nell").await;
    for (credential, receiving) in [("", "AAAA"), ("bmVsbA", "AAAA"), ("bmVsbA", "?")] {
        let key = NewKey { ticket: ticket.clone(), credential: credential.into(), receiving: receiving.into() };
        assert_eq!(house.device(&desk, "POST", "/computer/keys", &key).await.status, StatusCode::BAD_REQUEST);
    }
    assert_eq!(house.add_key(&desk, "made-up", "bmVsbA", [1; 32]).await, StatusCode::FORBIDDEN);
    // An older ticket ends with a newer one.
    let newer = house.ticket("nell").await;
    assert_eq!(house.add_key(&desk, &ticket, "bmVsbA", [1; 32]).await, StatusCode::FORBIDDEN);
    assert_eq!(house.add_key(&desk, &newer, "bmVsbA", [1; 32]).await, StatusCode::NO_CONTENT);
    let practice = open(house.db.clone(), Edition::Practice).await;
    assert_eq!(practice.get("nell", "/key").await.status, StatusCode::NOT_FOUND);
}
