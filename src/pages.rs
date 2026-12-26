//! The pages, as HTML from the server. They work with the keyboard, by touch and without scripts, and say calmly what is
//! going on. maud writes every value as text, so that a name can never become HTML. No page's title names a patient:
//! browsers keep titles.

use jiff::{Timestamp, civil::Date, tz::TimeZone};
use maud::{DOCTYPE, Html, html};

use crate::{
    access::{EMERGENCY_MINUTES, Look, Noted, Why, sees_everyone},
    computers::Listed,
    emergency_copy,
    parts::Part,
    patients::{Correction, Details, Patient, Problems, number},
    tiny_ward::Ask,
    wards::{Bed, Line, Step},
    web::{App, Staff},
};

fn page(title: &str, body: Html) -> Html {
    // On a staff computer the script shows this when the server stops answering.
    let outage = html! {
        p.notice role="alert" data-outage hidden {
            "The server does not answer. What you write now would be lost. "
            a href="/" { "Open the emergency copy" }
        }
    };
    frame(title, "/static/app.js", html! { (outage) (body) })
}

/// What all pages have, those of a staff computer too (`staff_computer`).
pub fn frame(title: &str, script: &str, body: Html) -> Html {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                meta name="color-scheme" content="dark light";
                title { (title) " · Ophelia’s Safe Sanatorium" }
                link rel="stylesheet" href="/static/style.css";
                script src=(script) defer {}
            }
            body { (body) }
        }
    }
}

/// A page with one quiet card in the middle.
fn card(title: &str, icon: &str, body: Html) -> Html {
    page(
        title,
        html! {
            main.alone { div.card { p.icon aria-hidden="true" { (icon) } h1 { (title) } (body) } }
        },
    )
}

const LOGOUT_FAILED: &str = "Logging out did not work. Please try again.";

/// Emergency access is for nurses and doctors who do not see everyone anyway.
fn has_emergency(app: &App, who: &Staff) -> bool {
    app.wards() && sees_everyone(who, true).is_none()
}

/// A page of the house: who is logged in, the way around, and `body`.
fn inside(app: &App, who: &Staff, title: &str, body: Html) -> Html {
    let roles: Vec<&str> = who.roles.iter().map(|role| role.name()).collect();
    page(
        title,
        html! {
            header {
                a.house href="/" { span aria-hidden="true" { "🏥" } " Sanatorium" }
                nav aria-label="Main" {
                    @if app.wards() { a href="/wards" { "Wards" } }
                    a href="/patients" { "Patients" }
                    @if has_emergency(app, who) { a href="/emergency" { "Emergency" } }
                    @if app.wards() && who.clinical() { a href="/key" { "My key" } }
                }
                p.who { strong { (who.name) } " " span.role { (roles.join(", ")) } }
                button type="button" data-logout { "Log out" }
            }
            p.notice role="alert" data-notice hidden { (LOGOUT_FAILED) }
            main { (body) }
        },
    )
}

/// A page of the house that says one thing.
fn message(app: &App, who: &Staff, title: &str, text: &str, link: (&str, &str)) -> Html {
    inside(app, who, title, html! { h1 { (title) } p { (text) } p { a href=(link.0) { (link.1) } } })
}

/// `26 Dec 2026, 20:51`
pub fn when(zone: &TimeZone, seconds: i64) -> String {
    match Timestamp::from_second(seconds) {
        Ok(at) => at.to_zoned_datetime(zone.clone()).strftime("%-d %b %Y, %H:%M").to_string(),
        Err(_) => "?".into(),
    }
}

pub fn clock(zone: &TimeZone, seconds: i64) -> String {
    Timestamp::from_second(seconds)
        .map(|at| at.to_zoned_datetime(zone.clone()).strftime("%H:%M").to_string())
        .unwrap_or_default()
}

/// `26 Dec 2026`
pub fn day(text: &str) -> String {
    text.parse::<Date>().map(|day| day.strftime("%-d %b %Y").to_string()).unwrap_or_else(|_| text.into())
}

pub fn home(app: &App, who: &Staff) -> Html {
    inside(
        app,
        who,
        "Home",
        html! {
            h1 { "Hello, " (who.name) " 🌷" }
            p.soft { (app.edition.name()) " edition · for trying out, with invented patients only" }
            ul.tiles {
                @for part in app.parts.iter() {
                    li { a href={ "/" (part.path()) } {
                        span.icon aria-hidden="true" { (part.icon()) }
                        span { (part.name()) }
                        @if !part.built() { small { "Not built yet" } }
                    } }
                }
            }
        },
    )
}

pub fn empty_part(app: &App, who: &Staff, part: Part) -> Html {
    message(app, who, part.name(), "This part is not built yet.", ("/", "Back to the start"))
}

/// The field's problem, if it has one.
fn problem(problems: &Problems, name: &str) -> Option<&'static str> {
    problems.iter().find(|(field, _)| *field == name).map(|(_, text)| *text)
}

struct Field<'a> {
    name: &'static str,
    label: &'static str,
    kind: &'static str,
    value: &'a str,
    hint: &'static str,
}

fn field(field: Field, problems: &Problems) -> Html {
    let Field { name, label, kind, value, hint } = field;
    let wrong = problem(problems, name);
    let about = format!("{name}-about");
    html! {
        div.field {
            label for=(name) { (label) }
            // Shared computers should not remember who was typed in.
            input #(name) name=(name) type=(kind) value=(value) autocomplete="off"
                aria-invalid=[wrong.map(|_| "true")] aria-describedby=(about);
            p.about #(about) .wrong[wrong.is_some()] { (wrong.unwrap_or(hint)) }
        }
    }
}

fn details_fields(details: &Details, problems: &Problems) -> Html {
    html! {
        (field(Field { name: "given_name", label: "Given name", kind: "text", value: &details.given_name, hint: "" }, problems))
        (field(Field { name: "family_name", label: "Family name", kind: "text", value: &details.family_name, hint: "" }, problems))
        (field(Field { name: "born", label: "Born", kind: "date", value: &details.born, hint: "" }, problems))
        (field(Field { name: "contact", label: "Contact", kind: "text", value: &details.contact,
            hint: "If you like: a phone number, or someone to call." }, problems))
    }
}

fn some_problem(problems: &Problems) -> Html {
    html! { @if !problems.is_empty() { p.notice role="alert" { "Nothing is saved yet. Please look at the marked fields." } } }
}

fn bed_options(beds: &[Bed], chosen: &str) -> Html {
    html! {
        @for bed in beds {
            option value=(bed.id) selected[bed.id.to_string() == chosen] { (bed.ward) ", " (bed.name) }
        }
    }
}

fn name_of(patient: &Patient) -> String {
    format!("{} {}", patient.given_name, patient.family_name)
}

fn place_of(patient: &Patient) -> Option<String> {
    Some(format!("{}, {}", patient.ward_name.as_ref()?, patient.bed_name.as_ref()?))
}

pub fn list(app: &App, who: &Staff, search: &str, found: &[Patient], more: bool) -> Html {
    let everyone = sees_everyone(who, app.wards()).is_some();
    inside(
        app,
        who,
        "Patients",
        html! {
            div.top { h1 { "Patients" } a.button href="/patients/new" { "Someone arrives" } }
            @if !everyone { p.soft { "You see the patients of your own wards." } }
            form.search method="post" action="/patients" role="search" {
                label for="q" { "Find by name, birth date or number" }
                div.row {
                    input #q name="q" type="search" value=(search) autocomplete="off";
                    button { "Find" }
                }
            }
            @if found.is_empty() {
                p { @if search.is_empty() { "Nobody is here yet." } @else { "Nobody fits this." } }
            } @else {
                ul.people {
                    @for patient in found {
                        li { a href={ "/patients/" (patient.id) } {
                            strong { (name_of(patient)) }
                            span { "born " (day(&patient.born)) }
                            span.soft { (number(patient.id)) @if let Some(place) = place_of(patient) { " · " (place) } }
                        } }
                    }
                }
                @if more { p.soft { "There are more. Please search to find them." } }
            }
        },
    )
}

pub fn arrival(app: &App, who: &Staff, details: &Details, bed: &str, beds: &[Bed], problems: &Problems) -> Html {
    let everyone = sees_everyone(who, app.wards()).is_some();
    let wrong = problem(problems, "bed");
    inside(
        app,
        who,
        "Someone arrives",
        html! {
            h1 { "Someone arrives" }
            p.soft { "Invented people only, please." }
            (some_problem(problems))
            form.fields method="post" action="/patients/new" {
                (details_fields(details, problems))
                @if app.wards() {
                    div.field {
                        label for="bed" { "Bed" }
                        select #bed name="bed" aria-invalid=[wrong.map(|_| "true")] aria-describedby="bed-about" {
                            option value="" { @if everyone { "No bed yet" } @else { "Please choose" } }
                            (bed_options(beds, bed))
                        }
                        p.about #bed-about .wrong[wrong.is_some()] {
                            @if let Some(wrong) = wrong { (wrong) }
                            @else if beds.is_empty() { "No bed is free on your wards." }
                        }
                    }
                }
                p.actions { button { "Save" } " " a href="/patients" { "Cancel" } }
            }
        },
    )
}

/// The form again, unseen, with the answer to "is it one of these?".
fn arrive_as(details: &Details, bed: &str, same: &str, label: &str, class: &str) -> Html {
    html! {
        form method="post" action="/patients/new" {
            input type="hidden" name="given_name" value=(details.given_name);
            input type="hidden" name="family_name" value=(details.family_name);
            input type="hidden" name="born" value=(details.born);
            input type="hidden" name="contact" value=(details.contact);
            input type="hidden" name="bed" value=(bed);
            input type="hidden" name="same" value=(same);
            button class=(class) { (label) }
        }
    }
}

/// Only what was typed and the number: more would show a stranger's record.
pub fn known(app: &App, who: &Staff, details: &Details, bed: &str, known: &[Patient]) -> Html {
    inside(
        app,
        who,
        "Already known?",
        html! {
            h1 { "Is it the same person?" }
            p { "Someone called " strong { (details.given_name) " " (details.family_name) } ", born " (day(&details.born)) ", has been here before." }
            div.choices {
                @for patient in known {
                    (arrive_as(details, bed, &patient.id.to_string(), &format!("Yes, it is {}", number(patient.id)), ""))
                }
                (arrive_as(details, bed, "new", "No, someone new", "quiet"))
            }
            p.soft { "With “yes”, the record from before is used, and its contact stays as it is." }
        },
    )
}

pub fn in_a_bed_already(app: &App, who: &Staff, patient: i64) -> Html {
    message(
        app,
        who,
        "Already in a bed",
        &format!(
            "{} lies in a bed of this house already. Nothing was changed. The ward or the front desk can move them.",
            number(patient)
        ),
        ("/patients", "Back to the patients"),
    )
}

#[allow(clippy::too_many_arguments, reason = "one page, and each is a thing it shows")]
pub fn record(
    app: &App,
    who: &Staff,
    why: &Why,
    patient: &Patient,
    added: &(String, i64),
    corrections: &[Correction],
    way: &[Step],
    beds: &[Bed],
) -> Html {
    let zone = &app.zone;
    let at = format!("/patients/{}", patient.id);
    let place = place_of(patient);
    inside(
        app,
        who,
        &number(patient.id),
        html! {
            @if let Why::Emergency { until } = why {
                p.notice role="status" { "Emergency access until " (clock(zone, *until)) ". It ends by itself, and everything you open is logged." }
            }
            div.top {
                h1 { (name_of(patient)) }
                @if why.may_change() { a.button.quiet href={ (at) "/correct" } { "Correct" } }
            }
            dl.facts {
                div { dt { "Number" } dd { (number(patient.id)) } }
                div { dt { "Born" } dd { (day(&patient.born)) } }
                div { dt { "Contact" } dd { @if patient.contact.is_empty() { "–" } @else { (patient.contact) } } }
                @if app.wards() {
                    div { dt { "Bed" } dd { (place.as_deref().unwrap_or("none")) } }
                }
                @if let Some(admitted) = patient.admitted {
                    div { dt { "Here since" } dd { (when(zone, admitted)) } }
                }
            }
            @if app.wards() && why.may_change() {
                section.sheet {
                    h2 { @if patient.place.is_some() { "Another bed, or home" } @else { "Give a bed" } }
                    @if beds.is_empty() { p { "No other bed is free." } } @else {
                        form.row method="post" action={ (at) "/bed" } {
                            input type="hidden" name="place" value=[patient.place];
                            label.hidden for="bed" { "Bed" }
                            select #bed name="bed" required { option value="" { "Choose a bed" } (bed_options(beds, "")) }
                            button { @if patient.place.is_some() { "Move" } @else { "Admit" } }
                        }
                    }
                    @if let Some(place) = patient.place {
                        details {
                            summary { "Discharge" }
                            form method="post" action={ (at) "/discharge" } {
                                input type="hidden" name="place" value=(place);
                                p { "The bed becomes free, and the ward no longer sees the record." }
                                button { "Yes, discharge" }
                            }
                        }
                    }
                }
            }
            h2 { "What happened" }
            ol.happened {
                @for step in way {
                    li {
                        @match (&step.bed, step.first) {
                            (Some(bed), true) => { "Admitted to " strong { (bed) } }
                            (Some(bed), false) => { "Moved to " strong { (bed) } }
                            (None, _) => { "Discharged" }
                        }
                        (by(zone, &step.name, step.at))
                    }
                }
                @if way.is_empty() { li { "No stay yet" } }
            }
            h2 { "Corrections" }
            ol.happened {
                @for correction in corrections {
                    li {
                        @for (field, old, new) in &correction.changes {
                            div { (field) ": " del { (shown(field, old)) } " → " ins { (shown(field, new)) } }
                        }
                        (by(zone, &correction.name, correction.at))
                    }
                }
                li { "Added" (by(zone, &added.0, added.1)) }
            }
            p { a href={ (at) "/looks" } { "👀 Who has looked at this record" } }
        },
    )
}

fn by(zone: &TimeZone, name: &str, at: i64) -> Html {
    html! { div.soft { (when(zone, at)) " · " (name) } }
}

fn shown(field: &str, value: &str) -> String {
    match (field, value) {
        (_, "") => "nothing".into(),
        ("Born", value) => day(value),
        (_, value) => value.into(),
    }
}

pub fn correction(app: &App, who: &Staff, patient: i64, version: i32, details: &Details, problems: &Problems) -> Html {
    let at = format!("/patients/{patient}");
    inside(
        app,
        who,
        "Correct",
        html! {
            h1 { "Correct " span.whole { (number(patient)) } }
            p.soft { "The old values stay visible on the record." }
            (some_problem(problems))
            form.fields method="post" action={ (at) "/correct" } {
                input type="hidden" name="version" value=(version);
                (details_fields(details, problems))
                p.actions { button { "Save" } " " a href=(at) { "Cancel" } }
            }
        },
    )
}

pub fn changed_meanwhile(app: &App, who: &Staff, patient: i64) -> Html {
    message(
        app,
        who,
        "Changed meanwhile",
        "Someone else changed this patient a moment ago, so nothing was saved. Please look again.",
        (&format!("/patients/{patient}"), "Open the record"),
    )
}

pub fn bed_taken(app: &App, who: &Staff, patient: Option<i64>) -> Html {
    let back = patient.map_or("/patients/new".into(), |patient| format!("/patients/{patient}"));
    message(
        app,
        who,
        "The bed is taken",
        "Someone else got this bed a moment ago. Nothing was changed.",
        (&back, "Choose another bed"),
    )
}

/// The same for a patient of another ward and for one who does not exist.
pub fn not_yours(app: &App, who: &Staff) -> Html {
    inside(
        app,
        who,
        "Not on your ward",
        html! {
            h1 { "Not on your ward" }
            p { "You see the patients of your own wards. There may also be nobody with this number." }
            @if has_emergency(app, who) { p { a href="/emergency" { "It is an emergency" } } }
            p { a href="/patients" { "Back to the patients" } }
        },
    )
}

pub fn reading_only(app: &App, who: &Staff, patient: i64) -> Html {
    message(
        app,
        who,
        "For reading only",
        "With emergency access you can read this record, but not change it.",
        (&format!("/patients/{patient}"), "Back to the record"),
    )
}

pub fn looks(app: &App, who: &Staff, patient: i64, looks: &[Noted], lists: bool, more: bool) -> Html {
    let at = format!("/patients/{patient}");
    inside(
        app,
        who,
        "Who has looked",
        html! {
            h1 { "Who has looked at " span.whole { (number(patient)) } }
            p {
                @if lists { a href={ (at) "/looks" } { "Only the record itself" } }
                @else { a href={ (at) "/looks?lists=yes" } { "Also show ward boards and lists" } }
            }
            // With roles, because on a phone the style takes the table apart, and screen readers would lose it.
            div.wide {
                table role="table" {
                    thead role="rowgroup" { tr role="row" {
                        @for title in ["When", "Who", "What", "Allowed by"] { th role="columnheader" { (title) } }
                    } }
                    tbody role="rowgroup" {
                        @for look in looks {
                            tr.urgent[look.what == Look::Emergency.key() || look.why == "emergency"] role="row" {
                                td role="cell" { (when(&app.zone, look.at)) }
                                td role="cell" { (look.name) div.soft { (look.roles) } }
                                td role="cell" { (what(&look.what)) @if let Some(detail) = &look.detail {
                                        @if look.what == Look::Copy.key() { div.soft { "on " (detail) } } @else { div { "“" (detail) "”" } }
                                    } }
                                td role="cell" { (allowed_by(&look.why)) }
                            }
                        }
                    }
                }
            }
            @if more { p.soft { "These are the newest " (looks.len()) "." } }
            p { a href=(at) { "Back to the record" } }
        },
    )
}

fn what(key: &str) -> &str {
    match Look::ALL.into_iter().find(|look| look.key() == key) {
        Some(Look::Record) => "Opened the record",
        Some(Look::Correction) => "Opened it to correct",
        Some(Look::Looks) => "Looked at this log",
        Some(Look::Board) => "Saw them on the ward board",
        Some(Look::List) => "Saw them in a list",
        Some(Look::Known) => "Saw that this person is known",
        Some(Look::Emergency) => "Asked for emergency access",
        Some(Look::Copy) => "Opened the ward’s copy without the server",
        Some(Look::EmergencyInVain) | None => key,
    }
}

fn allowed_by(key: &str) -> &str {
    match key {
        "own_ward" => "Own ward",
        "front_desk" => "Front desk",
        "small_team" => "Practice team",
        "emergency" => "🚨 Emergency",
        "arrival" => "Arrival",
        other => other,
    }
}

pub fn board(app: &App, who: &Staff, lines: &[Line], done: Option<&str>) -> Html {
    inside(
        app,
        who,
        "Wards",
        html! {
            div.top { h1 { "Who lies where" } a.button href="/patients/new" { "Someone arrives" } }
            @match done {
                Some("moved") => { p.notice.good role="status" { "Moved to another ward, which sees the record now." } }
                Some("discharged") => { p.notice.good role="status" { "Discharged. The bed is free." } }
                _ => {}
            }
            @if lines.is_empty() { p { "You are not on a ward yet. An administrator can add you to one." } }
            @for ward in lines.chunk_by(|one, next| one.ward == next.ward) {
                @let taken = ward.iter().filter(|line| line.patient.is_some()).count();
                section {
                    h2 { (ward[0].ward) " " small.soft { (taken) " of " (ward.len()) " beds taken" } }
                    ul.beds {
                        @for line in ward {
                            li.free[line.patient.is_none()] {
                                span.soft { (line.bed) }
                                @if let Some(patient) = line.patient {
                                    a href={ "/patients/" (patient) } {
                                        (line.given_name.as_deref().unwrap_or_default()) " "
                                        (line.family_name.as_deref().unwrap_or_default())
                                    }
                                    span { "born " (day(line.born.as_deref().unwrap_or_default())) }
                                    @if let Some(admitted) = line.admitted { span.soft { "since " (when(&app.zone, admitted)) } }
                                } @else { span { "free" } }
                            }
                        }
                    }
                }
            }
            p { a href="/computers" { "💻 Staff computers of the ward" } }
        },
    )
}

pub fn no_key_needed(app: &App, who: &Staff) -> Html {
    message(
        app,
        who,
        "Not needed",
        "The emergency copy is for the nurses and doctors of a ward.",
        ("/", "Back to the start"),
    )
}

pub fn my_key(app: &App, who: &Staff, key: Option<&(i64, String)>) -> Html {
    inside(
        app,
        who,
        "My security key",
        html! {
            h1 { "My security key" }
            p { "If the server is down, your key opens a copy of your ward’s board on the ward’s computers and tablets." }
            @if let Some((since, computer)) = key {
                p.notice.good role="status" { "🔑 Your key is ready. Added on " (when(&app.zone, *since)) ", at " (computer) "." }
                p.soft { "If it is lost, remove it here. Copies made after that no longer open with it." }
            } @else {
                p { "You have not added a key yet." }
            }
            ul { li { "Do this at a staff computer of your ward" } li { "Plug your key in" } li { "You need its PIN. If it has none yet, you choose one" } }
            div.choices {
                form method="post" action="/key" { button { @if key.is_some() { "Use another key" } @else { "Add my key" } } }
                @if key.is_some() { form method="post" action="/key/remove" { button.quiet { "Remove my key" } } }
            }
            p.soft { "Forgotten your key while the server is down? Please ask a colleague to open the board." }
        },
    )
}

/// The next step is on the staff computer's own page. The ticket is behind the `#`, which browsers do not send.
pub fn add_key(app: &App, who: &Staff, ticket: &str) -> Html {
    let next = format!("http://localhost:{}/add#{ticket}", app.staff_computer_port);
    inside(
        app,
        who,
        "Add my key",
        html! {
            h1 { "Plug in your key" }
            p { "Then go on. You will type its PIN and touch it, twice." }
            div.choices { a.button href=(next) { "It is plugged in" } a.button.quiet href="/key" { "Cancel" } }
            p.soft { "This works within five minutes, and only at a staff computer." }
        },
    )
}

pub fn computers(app: &App, who: &Staff, computers: &[Listed], lost: bool) -> Html {
    let hours = |tablet| emergency_copy::lifetime(tablet) / 3600;
    inside(
        app,
        who,
        "Staff computers",
        html! {
            h1 { "Staff computers" }
            p { "They keep a sealed copy of their ward’s board, in case the server is down. It deletes itself after "
                (hours(false)) " hours on a computer, and after " (hours(true)) " on a tablet." }
            @if lost { p.notice.good role="status" { "Reported lost. It gets no new copies, and deletes its last one when it reaches the server, or when the copy ends." } }
            @if computers.is_empty() { p { "There are none on your wards yet." } }
            ul.beds {
                @for computer in computers {
                    li.free[computer.lost_at.is_some()] {
                        strong { @if computer.tablet { "📱 " } @else { "💻 " } (computer.name) }
                        span { (computer.ward) }
                        @if let Some(at) = computer.lost_at {
                            span { "Reported lost" }
                            span.soft { (when(&app.zone, at)) " · " (computer.lost_name.as_deref().unwrap_or_default()) }
                        } @else {
                            span.soft { @match computer.seen_at { Some(at) => { "Last copy " (when(&app.zone, at)) } None => { "No copy yet" } } }
                            details { summary { "It is lost" } form method="post" action={ "/computers/" (computer.id) "/lost" } {
                                p { "This cannot be taken back. If it is found, an administrator sets it up again." }
                                button { "Yes, report it lost" }
                            } }
                        }
                    }
                }
            }
        },
    )
}

pub fn emergency(
    app: &App,
    who: &Staff,
    open: &[(i64, i64)],
    ask: &Ask,
    problems: &Problems,
    nobody: Option<&str>,
) -> Html {
    let wrong = problem(problems, "reason");
    inside(
        app,
        who,
        "Emergency access",
        html! {
            h1 { "Emergency access" }
            @if !has_emergency(app, who) { p { "You see every patient anyway, so you do not need this." } } @else {
                p { "For a patient of another ward, when it cannot wait. You can read the record for " (EMERGENCY_MINUTES) " minutes." }
                p.soft { "It ends by itself. Your name and your reason stay in the log of the record." }
                @if !open.is_empty() {
                    ul.people { @for (patient, until) in open {
                        li { a href={ "/patients/" (patient) } { strong { (number(*patient)) } span { "until " (clock(&app.zone, *until)) } } }
                    } }
                }
                @if let Some(nobody) = nobody { p.notice role="alert" { (nobody) } } @else { (some_problem(problems)) }
                form.fields method="post" action="/emergency" {
                    div.field {
                        label for="reason" { "Why is it needed?" }
                        input #reason name="reason" type="text" value=(ask.reason) autocomplete="off"
                            aria-invalid=[wrong.map(|_| "true")] aria-describedby="reason-about";
                        p.about #reason-about .wrong[wrong.is_some()] { (wrong.unwrap_or("A few words are enough.")) }
                    }
                    (field(Field { name: "number", label: "Patient’s number", kind: "text", value: &ask.number,
                        hint: "If you know it. Otherwise all three below." }, problems))
                    (field(Field { name: "given_name", label: "Given name", kind: "text", value: &ask.given_name, hint: "" }, problems))
                    (field(Field { name: "family_name", label: "Family name", kind: "text", value: &ask.family_name, hint: "" }, problems))
                    (field(Field { name: "born", label: "Born", kind: "date", value: &ask.born, hint: "" }, problems))
                    p.actions { button { "Open the record" } " " a href="/" { "Cancel" } }
                }
            }
        },
    )
}

pub fn welcome(error: Option<&str>) -> Html {
    let notice = error.map(|error| match error {
        "access_denied" => "The login was cancelled, or this account may not use the Sanatorium.",
        "temporarily_unavailable" => "Logging in is not possible right now. Please try again in a moment.",
        _ => "The login took too long or did not start here. Please try again.",
    });
    card(
        "Welcome",
        "🏥",
        html! {
            p { "Ophelia’s Safe Sanatorium" }
            @if let Some(notice) = notice { p.notice role="alert" { (notice) } }
            p { a.button href="/auth/login?next=/" { "Log in" } }
        },
    )
}

pub fn goodbye() -> Html {
    card("Goodbye", "🌙", html! { p { "You are logged out. Rest well." } p { a href="/welcome" { "Log in again" } } })
}

pub fn no_role() -> Html {
    card(
        "No role yet",
        "🌱",
        html! {
            p { "Your account has no role in the Sanatorium. An administrator can give you one." }
            p { button type="button" data-logout { "Log out" } }
            p.notice role="alert" data-notice hidden { (LOGOUT_FAILED) }
        },
    )
}

pub fn missing() -> Html {
    card("Nothing here", "🍃", html! { p { "This page does not exist." } p { a href="/" { "Back to the start" } } })
}

pub fn from_elsewhere() -> Html {
    card(
        "Not from here",
        "🍂",
        html! {
            p { "This did not come from a page of the Sanatorium, so nothing was changed." }
            p { a href="/" { "Back to the start" } }
        },
    )
}

pub fn login_trouble() -> Html {
    card(
        "One moment",
        "🫖",
        html! {
            p { "The Sanatorium cannot check your login right now. Please try again soon." }
            p { a href="/" { "Try again" } }
        },
    )
}

pub fn trouble() -> Html {
    card(
        "One moment",
        "🫖",
        html! {
            p { "Something did not work, and nothing was changed. Please try again soon." }
            p { a href="/" { "Back to the start" } }
        },
    )
}
