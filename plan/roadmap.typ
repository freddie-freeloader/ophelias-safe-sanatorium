// Ophelia's Safe Sanatorium: the roadmap, in the dark colours of the Mental log handbook.
// Build with `build` in the devenv shell.
#let paper = rgb("#141c18")
#let sheet = rgb("#1c2621")
#let ink = rgb("#f6f1e6")
#let soft = rgb("#c9d4cb")
#let line-c = rgb("#6d8176")
#let sage = rgb("#a9cdb8")
#let blush = rgb("#f0c2b4")
#let lilac = rgb("#c9b8e6")
#let butter = rgb("#f0dca0")
#let sky = rgb("#a8cbe6")

#set document(title: "Ophelia's Safe Sanatorium: roadmap", author: "Ophelia's Flowers", date: datetime(year: 2026, month: 12, day: 26))
#set page(paper: "a5", fill: paper, margin: (x: 14mm, y: 16mm),
  footer: context if counter(page).get().first() > 1 {
    align(center, text(size: 8pt, fill: soft)[🌷 #h(3pt) #counter(page).display() #h(3pt) 🌷])
  })
#set text(font: ("Nunito", "Noto Color Emoji"), size: 10pt, fill: ink, lang: "en")
#set par(leading: 0.7em, spacing: 1em)
#let heart = box(width: 7pt, height: 7pt, baseline: 0.5pt, place(curve(fill: blush, curve.move((3.5pt, 6.8pt)), curve.cubic((-2.4pt, 2.4pt), (0.6pt, -1.6pt), (3.5pt, 1.4pt)), curve.cubic((6.4pt, -1.6pt), (9.4pt, 2.4pt), (3.5pt, 6.8pt)))))
#set list(marker: heart, spacing: 0.75em)
#show strong: set text(fill: butter)
#show link: it => text(fill: sky, underline(offset: 2pt, stroke: 0.5pt + sky, it))
#show heading: set text(font: ("Fraunces", "Noto Color Emoji"), weight: "medium")
#show heading.where(level: 1): it => {
  pagebreak(weak: true)
  block(below: 1em, text(size: 19pt, it.body))
}
#show heading.where(level: 2): it => block(above: 1.4em, below: 0.8em, text(size: 12.5pt, fill: blush, it.body))

#let card(body, edge: line-c) = block(fill: sheet, stroke: 0.8pt + edge.transparentize(45%), radius: 14pt, inset: 12pt, width: 100%, breakable: false, body)
#let pill(body, color: sage) = box(fill: color, radius: 8pt, inset: (x: 7pt, y: 3pt), baseline: 2pt, text(size: 8pt, weight: "bold", fill: paper, body))

// A small sleepy face: closed eyes, a smile and rosy cheeks.
#let face(w: 30pt, dark: paper) = box(width: w, height: w * 0.45, {
  let s = 1.1pt + dark
  let eye(x) = place(curve(stroke: (paint: dark, thickness: 1.1pt, cap: "round"), curve.move((x, w * 0.12)), curve.quad((x + w * 0.08, w * 0.24), (x + w * 0.16, w * 0.12))))
  eye(w * 0.16)
  eye(w * 0.68)
  place(curve(stroke: (paint: dark, thickness: 1.1pt, cap: "round"), curve.move((w * 0.42, w * 0.22)), curve.quad((w * 0.5, w * 0.34), (w * 0.58, w * 0.22))))
  place(dx: w * 0.06, dy: w * 0.24, ellipse(width: w * 0.16, height: w * 0.09, fill: rgb("#e58f86").transparentize(30%)))
  place(dx: w * 0.78, dy: w * 0.24, ellipse(width: w * 0.16, height: w * 0.09, fill: rgb("#e58f86").transparentize(30%)))
})

#let tulip(petal, h: 40pt) = box(width: h * 0.6, height: h, {
  let k = h / 40pt
  let p(x, y) = (x * k * 1pt, y * k * 1pt)
  let green = rgb("#8eae9c")
  place(line(start: p(12, 40), end: p(12, 16), stroke: 1.5pt * k + green))
  place(curve(fill: green, curve.move(p(12, 34)), curve.quad(p(3, 33), p(2, 24)), curve.quad(p(11, 25), p(12, 34))))
  place(curve(fill: sage, curve.move(p(12, 31)), curve.quad(p(21, 30), p(22, 21)), curve.quad(p(13, 22), p(12, 31))))
  place(curve(fill: petal, curve.move(p(12, 18)), curve.quad(p(4, 15), p(6, 3)), curve.line(p(9, 8)), curve.line(p(12, 1)), curve.line(p(15, 8)), curve.line(p(18, 3)), curve.quad(p(20, 15), p(12, 18))))
})

// The hospital, asleep under the moon.
#let hospital = box(width: 220pt, height: 170pt, {
  let star(x, y, r) = place(dx: x, dy: y, circle(radius: r, fill: butter))
  for (x, y, r) in ((14pt, 30pt, 1.4pt), (40pt, 8pt, 1pt), (66pt, 26pt, 1.6pt), (150pt, 10pt, 1.2pt), (208pt, 58pt, 1.4pt), (8pt, 74pt, 1pt), (96pt, 4pt, 1pt)) { star(x, y, r) }
  place(dx: 172pt, dy: 6pt, circle(radius: 15pt, fill: butter))
  place(dx: 164pt, dy: 1pt, circle(radius: 14pt, fill: paper))
  // wings and house
  place(dx: 26pt, dy: 88pt, rect(width: 168pt, height: 68pt, radius: (top: 12pt), fill: lilac))
  place(dx: 66pt, dy: 46pt, rect(width: 88pt, height: 110pt, radius: (top: 18pt), fill: blush))
  // the heart on the roof
  place(dx: 98pt, dy: 24pt, circle(radius: 12pt, fill: ink))
  place(dx: 103pt, dy: 30pt, curve(fill: rgb("#e58f86"), curve.move((7pt, 13pt)), curve.cubic((-4pt, 5pt), (1pt, -3pt), (7pt, 3pt)), curve.cubic((13pt, -3pt), (18pt, 5pt), (7pt, 13pt))))
  place(dx: 85pt, dy: 66pt, face(w: 50pt))
  // windows and door
  for x in (34pt, 50pt, 158pt, 174pt) {
    for y in (98pt, 120pt) { place(dx: x, dy: y, rect(width: 11pt, height: 14pt, radius: 4pt, fill: butter)) }
  }
  place(dx: 97pt, dy: 118pt, rect(width: 26pt, height: 38pt, radius: (top: 13pt), fill: paper))
  place(dx: 116pt, dy: 138pt, circle(radius: 1.4pt, fill: butter))
  place(dx: 0pt, dy: 156pt, line(length: 220pt, stroke: (paint: line-c, thickness: 1.5pt, cap: "round")))
  place(dx: 4pt, dy: 124pt, tulip(butter, h: 32pt))
  place(dx: 198pt, dy: 120pt, tulip(blush, h: 36pt))
})

// ---- Cover ----
#v(1fr)
#align(center)[
  #hospital
  #v(1.2em)
  #text(size: 9pt, fill: soft)[Ophelia's Flowers]
  #v(-0.3em)
  #text(font: "Fraunces", size: 27pt)[Ophelia's Safe \ Sanatorium]
  #v(-0.3em)
  #text(size: 12pt, fill: soft)[The roadmap 🌸]
  #v(0.4em)
  #pill(color: lilac)[Draft · 26 December 2026]
]
#v(1fr)
#align(center, text(size: 9pt, fill: soft)[A calm hospital platform on kernoid \ that also works with the network cable out.])

// ---- Short version ----
= The short version 🌷

#card(edge: blush)[
  *Build the Sanatorium as its own program beside kernoid. Start with one tiny ward, using invented patients.*
]

- 🔐 *kernoid already brings* the logins, staff accounts, files, encryption and backup recipe.
- 🩺 *We build* everything about hospitals. kernoid has no patients, wards, beds or operations.
- 🌱 *First milestone:* a nurse logs in, admits an invented patient, gives them a bed, and every look at the record is logged. All with the network cable out.
- 🚦 *Real patients wait* until the safety gate. kernoid is a pre-release without an external security audit.
- 🌼 *It comes in two sizes:* a hospital edition and a little one for doctor practices.

== What is decided

- 🖥️ "OS" means a locked-down NixOS server plus staff computers and tablets that start straight into the Sanatorium. It is not a new operating system.
- 🏡 The code lives only on Ophelia's Mac for now.
- 🧸 The first setting is a demo with invented patients, with German and EU rules as the yardstick.

// ---- Editions ----
// The little practice, awake next to its big sister.
#let clinic = box(width: 64pt, height: 62pt, {
  place(dx: 8pt, dy: 20pt, rect(width: 48pt, height: 40pt, radius: (bottom: 3pt), fill: butter))
  place(dx: 2pt, dy: 4pt, curve(fill: sage, curve.move((30pt, 0pt)), curve.line((60pt, 19pt)), curve.line((0pt, 19pt)), curve.close()))
  place(dx: 19pt, dy: 27pt, face(w: 26pt))
  place(dx: 26pt, dy: 43pt, rect(width: 12pt, height: 17pt, radius: (top: 6pt), fill: paper))
  place(dy: 60pt, line(length: 64pt, stroke: (paint: line-c, thickness: 1.5pt, cap: "round")))
})

= Two editions, one program 🌼

#grid(columns: (1fr, 1fr), align: center + bottom, row-gutter: 6pt,
  scale(45%, reflow: true, hospital), clinic,
  text(weight: "bold", fill: blush)[Hospital], text(weight: "bold", fill: butter)[Practice])

The practice edition is the hospital edition with fewer rooms in the house. Fixes and safety work help both.

#[
  #set text(size: 9pt)
  #let later = text(fill: soft)[later]
  #let none-here = text(fill: line-c)[–]
  #table(columns: (1.7fr, 1fr, 1.2fr), align: (left, center, center),
    stroke: (x, y) => if y > 0 { (top: 0.5pt + line-c.transparentize(50%)) }, inset: (x: 4pt, y: 5pt),
    table.header([], text(fill: blush, weight: "bold")[🏥 Hospital], text(fill: butter, weight: "bold")[🌼 Practice]),
    [Patients, documents, read log], [✅], [✅],
    [Room and device booking], [✅], [✅],
    [Wards, beds, stays], [✅], none-here,
    [Operations], [✅], none-here,
    [Appointments with a doctor], later, [✅],
    [Waiting room list], later, [✅],
    [Visit notes], later, [✅],
    [Locked-down computers, tablets], [✅], [optional],
    [Where it runs], [a server], [one small computer],
  )
]

#card(edge: butter)[
  #set text(size: 9pt)
  ⚠️ *A limit to know:* a German practice that bills statutory health insurance needs certified software for that, and an online link to the national health network. There our edition can be a calm helper beside the certified software, not a replacement. A computer that only opens the Sanatorium cannot run that software, so locked-down staff computers are optional in a practice.
]

// ---- Path ----
= The path 🪜

#let step(n, color, icon, name, get, needs) = grid(columns: (34pt, 1fr), column-gutter: 8pt, align: (center + horizon, left),
  circle(radius: 14pt, fill: color, align(center + horizon, text(font: "Fraunces", size: 13pt, fill: paper, weight: "bold", str(n)))),
  block(fill: sheet, radius: 12pt, inset: (x: 10pt, y: 6pt), width: 100%)[
    #text(fill: color, weight: "bold")[#icon #name] #h(1fr) #text(size: 8pt, fill: soft)[needs: #needs] \
    #text(size: 9pt, get)
  ])
#let thread = pad(left: 16.4pt, line(angle: 90deg, length: 5pt, stroke: (paint: line-c, thickness: 1.5pt, dash: "dotted")))
#[
  #set block(spacing: 3pt)
  #step(0, sage, "🌱", "Seedbed", [An empty app you can log in to, offline], [your yes to build])
  #thread
  #step(1, blush, "🛏️", "Tiny ward", [Patients, beds, read log. *First milestone!*], [phase 0])
  #thread
  #step("C", lilac, "💻", "Staff computers and tablets", [Straight into the Sanatorium, with an emergency ward board], [phase 1])
  #thread
  #step(2, sage, "📄", "Documents", [Files on the patient record], [phase 1])
  #thread
  #step(3, sky, "🚪", "Rooms and devices", [Booking without clashes], [phase 1])
  #thread
  #step("P", butter, "🌼", "Little practice", [The practice edition], [phases 2, 3])
  #thread
  #step(4, lilac, "🔪", "Operations", [Operation plan and checklist], [phases 2, 3])
  #thread
  #step(5, sage, "📴", "Air-gap box", [Install, update and restore from a USB stick], [phase 1])
  #thread
  #step(6, blush, "🚦", "Safety gate", [A yes or no for real patients, for each edition], [all parts])
]

#v(0.6em)
#text(size: 9pt, fill: soft)[Each phase ends with something you can click through. There are no dates yet. P and 4 can swap places. The air-gap box is best built after C, P and 4.]

// ---- Phases ----
#let phase(n, color, title, body, done) = card(edge: color)[
  #grid(columns: 2, column-gutter: 8pt, align: horizon, pill(color: color)[Phase #n], text(font: ("Fraunces", "Noto Color Emoji"), size: 13pt, fill: color, title))
  #v(0.1em)
  #body
  #block(fill: color.transparentize(86%), radius: 9pt, inset: 8pt, width: 100%)[✅ *Done when:* #done]
]

= The phases, one by one 🌼

#phase(0, sage, [Seedbed 🌱], [
  🌱 Built on 26 December 2026.

  - New local git repository on Ophelia's Mac, so our kernoid fork stays easy to update. Nothing goes online.
  - No regular backup for now, as Ophelia decided. A copy can be made by hand.
  - kernoid and the Sanatorium start together on one machine.
  - Parts can be switched on and off, so both editions share one program.
  - Login works, with three roles: nurse, doctor, front desk.
  - A test blocks the internet and checks that everything still works.
], [you log in with the network cable out.])

#phase(1, blush, [Tiny ward 🛏️], [
  🛏️ Built on 26 December 2026.
  - Add, find and correct a patient. Old values stay visible.
  - Admit, move to another bed, discharge.
  - A ward board: who lies where.
  - Rules: staff see patients of their own ward.
  - Emergency access: allowed with a reason, ends by itself, always logged.
  - Read log: who opened which record, and when.
  - The Sanatorium uses its own small rules, not kernoid's rules engine: they read the same list that says who lies where, so the two can never disagree.
  - Emergency access is for reading and lasts 60 minutes. After a discharge, the ward no longer sees the record. The front desk sees everyone.
  - Not yet: a page for failed emergency tries (they are logged already), and one for changing wards and staff (a file, for now).
], [one invented patient goes from admission to discharge, and the log shows every look.])

#phase("C", lilac, [Staff computers and tablets 💻], [
  🕯️ Begun on 26 December 2026: the emergency copy works. On 27 December, Ophelia opened it with a real USB security key while the server was off. The NixOS image is still to come.
  - A NixOS image for the computers and tablets staff use. It starts straight into the Sanatorium and opens nothing else.
  - Tablets to carry around the ward: big buttons, everything works by touch. They must be tablet PCs that can run NixOS. iPads and most Android tablets cannot.
  - It locks itself after a quiet moment, and changing to another person is quick.
  - *Emergency copy:* if the server is down, the ward board can still be read. It shows how old it is, and nothing can be changed.
  - The copy is small and encrypted, holds only the own ward, and deletes itself after a set time. Every look is noted and joins the read log once the server is back.
  - Tablets carry the copy too. They get lost more easily, so there it deletes itself sooner, and a tablet reported lost gets no new copies.
  - Whoever is switched off in kernoid, or is no longer a nurse or doctor there, loses their security key within half a minute.
  - A login ends as quickly once one of its roles is taken away.
  - A small trial settles how staff log in while the server is down, because kernoid's login lives on the server. Tried on 26 December 2026: a personal security key with a PIN works, a short PIN alone is guessed too fast, and four random words work as a spare.
  - Ophelia chose security keys only: one with a PIN for every nurse and doctor. Whoever forgets theirs asks a colleague.
  - The copy lasts 8 hours on a computer and 2 on a tablet.
  - Printing works. Until phase 5, updates are put on by hand.
], [the server is switched off and a nurse can still read the ward board. A tester cannot get out of the Sanatorium, and cannot read the copy without logging in.])

#phase(2, sage, [Documents 📄], [
  - Upload, view and sort documents on a patient.
  - Draft, then signed off. A signed document is never changed, only replaced by a new version.
  - A small trial settles where the bytes live: a kernoid drive or our own encrypted store.
  - Keep periods and deletion requests for patients.
], [a discharge letter is written, signed and found again, and a nurse of another ward cannot open it.])

#phase(3, sky, [Rooms and devices 🚪], [
  - List of rooms, beds and devices, with "out of order".
  - Book a time. The database itself refuses a double booking.
  - Day and week view.
], [two people book the same room at the same moment and exactly one gets it.])

#phase("P", butter, [Little practice 🌼], [
  - A practice setting that switches off wards, beds and operations.
  - Appointments: book, move and cancel, with a doctor and a room.
  - Waiting room list: arrived, waiting, with the doctor, done.
  - A short visit note on the patient record.
  - Rules fit a small team: everyone sees the day plan, and visit notes are for those who treat.
], [an invented practice gets through a morning with five appointments and one walk-in.])

#phase(4, lilac, [Operations 🔪], [
  - Plan an operation: patient, team, room, devices, time.
  - States: planned, ready, running, done, cancelled.
  - A checklist before, during and after.
  - Moving one operation shows what else it touches.
], [a day with three operations survives one emergency being squeezed in.])

#phase(5, sage, [Air-gap box 📴], [
  - One NixOS image with everything inside.
  - Signed updates by USB stick, with a way back to the version before. The server hands them on to the staff computers and tablets.
  - The hospital's own certificates and clock, because public ones need the internet.
  - Virus signatures carried in by hand.
  - Backup on separate media, with the main key kept somewhere else.
  - Paper fallback: print the ward board and the operation plan.
], [a fresh machine is restored from backup without ever going online.])

#phase(6, blush, [Safety gate 🚦], [
  - Outside security test of the whole system, staff computers and tablets included.
  - kernoid has a stable release and its planned external audit.
  - Data protection assessment and a lawyer's view on the rules.
  - Trial run with staff, still with invented patients.
], [you have a written yes or no for real patient data.])

#card(edge: line-c)[
  #text(font: ("Fraunces", "Noto Color Emoji"), size: 12pt, fill: soft)[Parked for later 🌙]

  - Medication, dosage and alarms (these can turn it into a medical device)
  - Lab, X-ray images
  - Billing with health insurers, e-prescriptions, the national health network (certified and online, so not for an air-gapped box)
  - Exchange with other hospitals
  - Patient portal
]

// ---- kernoid ----
= What kernoid gives us 🧩

#text(size: 9pt, fill: soft)[Checked against kernoid 0.10.1: its docs, design papers and a search of the code.]

#let row(mark, need, has, build) = (text(size: 11pt, mark), [*#need*], has, build)
#[
  #set text(size: 8.5pt)
  #set par(leading: 0.55em)
  #table(columns: (18pt, 1fr, 1.5fr, 1.4fr), inset: (x: 4pt, y: 6pt), align: left + top,
    stroke: (x, y) => if y > 0 { (top: 0.5pt + line-c.transparentize(50%)) },
    table.header([], text(fill: blush, weight: "bold")[Need], text(fill: blush, weight: "bold")[kernoid today], text(fill: blush, weight: "bold")[We build]),
    ..row("✅", "Staff logins", [Passwords, passkeys, one-time codes, groups, roles], [Hospital roles]),
    ..row("✅", "Calendars, tasks", [Shareable], [A copy of shifts and operations, if wanted]),
    ..row("🟡", "Who may see which patient", [A rules engine, with rights that can expire], [The rules, plus emergency access]),
    ..row("🟡", "Documents", [Shared drives, rights per folder, virus scan. Keeps the newest 10 old versions unless configured], [Link to patient, type, sign-off, nothing silently lost]),
    ..row("🟡", "Keep and delete rules", [Building blocks for holds, minimum periods, erasure], [Patient records plugged into them]),
    ..row("🟡", "Air-gapped running", [Your own server and a NixOS module, but no air-gap guide], [Offline install, updates, certificates, backups]),
    ..row("❌", "Patients, wards, stays", [Nothing], [All of it]),
    ..row("❌", "Log of who opened a record", [The audit log covers administration and logins only], [A read log, from phase 1]),
    ..row("❌", "Rooms and devices", [Bookable rooms are on its later list], [Our own booking]),
    ..row("❌", "Operations", [Nothing], [Plan, team, room, checklist]),
    ..row("❌", "Search in PDFs", [On its later list], [Search by patient, type and date first]),
    ..row("❌", "FHIR, HL7, DICOM", [Nothing], [Later, only if needed]),
  )
]

= How the pieces fit 🏡

#let piece(color, name, what) = block(fill: color, radius: 14pt, inset: 11pt, width: 100%, height: 76pt, align(center + horizon)[
  #set text(fill: paper)
  #face(w: 30pt) \
  #text(weight: "bold", name) \
  #text(size: 8.5pt, what)
])
#grid(columns: (1fr, 44pt, 1fr), align: center + horizon,
  piece(blush, "Sanatorium", [patients, beds, rooms, operations]),
  text(size: 8pt, fill: soft)[login \ #text(size: 14pt, fill: butter)[→]],
  piece(lilac, "kernoid", [staff, logins, files]),
)
#v(0.5em)

- *kernoid* runs unchanged.
- *The Sanatorium* is a new program with its own database. It logs in through `kernoid-auth`.
- *Patients are not kernoid accounts,* so they never get a login by accident.
- *Mental log* stays a private notebook. Personal thoughts should not mix with patient data. We borrow its promises: quiet, kind, undo, works by keyboard and touch.

// ---- Decisions ----
= Three decisions, settled 💗

#text(size: 9pt, fill: soft)[Ophelia chose these on 26 December 2026.]

#card(edge: blush)[
  *1. What does "OS" mean here?*
  - 💗 A locked-down NixOS server and locked-down staff computers and tablets. This added phase C.
]
#card(edge: lilac)[
  *2. Where does the code live?*
  - 💗 Only on Ophelia's Mac for now, in a local git repository. No GitHub repository.
  - Good to know: `kernoid-auth` is AGPL, so the Sanatorium's server would be AGPL too.
]
#card(edge: butter)[
  *3. Who is it for first, and in which country?*
  - 💗 A demo with invented patients, designed with German and EU rules in mind.
  - If a real clinic comes along, the lawyer and the data protection work move to the very start.
]

// ---- Rules ----
= Rules that shape the order ⚖️

#text(size: 9pt, fill: soft)[A programmer's reading, not legal advice.]

#let rule(url, name, says, does) = card[
  #link(url, name) \
  #says
  #v(-0.3em)
  #text(fill: sage)[🌿 #does]
]
#[
  #set text(size: 9pt)
  #set block(spacing: 7pt)
  #rule("https://www.gesetze-im-internet.de/bgb/__630f.html", [German civil code, § 630f], [Changes to a record must leave the original visible. Keep records 10 years after treatment ends.], [History from phase 1, keep periods in phase 2])
  #rule("https://www.gesetze-im-internet.de/sgb_5/__391.html", [SGB V, § 391], [🏥 German hospitals must secure their IT to the state of the art.], [Input for phases C, 5 and 6])
  #rule("https://www.gesetze-im-internet.de/sgb_5/__390.html", [SGB V, § 390], [🌼 Practices in statutory health care must follow a binding IT security guideline.], [Input for phases P, 5 and 6])
  #rule("https://www.kbv.de/praxis/tools-und-services/praxisnachrichten/2025/12-04/abrechnung-mit-praxissoftware-ohne-kob-zertifikat-kbv-verhindert-unfaire-haerten", [Certified practice software], [🌼 Since 1 January 2026, billing statutory health insurance needs software that passed a conformity check, with some grace periods.], [We leave billing out and sit beside certified software])
  #rule("https://www.kbv.de/praxis/digitalisierung/telematikinfrastruktur", [National health network], [🌼 The electronic patient record, e-prescriptions and electronic sick notes run over it, through an online link.], [Stays parked])
  #rule("https://health.ec.europa.eu/document/download/b45335c5-1679-4c71-a91c-fc7a4d37f12b_en", [EU guidance on medical software], [Admission, scheduling and record storage alone are not a medical device. Modules that help diagnose or treat can be.], [Dosage, drug checks and alarms stay parked])
  #rule("https://health.ec.europa.eu/ehealth-digital-health-and-care/certification-ehr-systems_en", [European Health Data Space], [Record systems on the market will need CE marking, an exchange format and access logs: from #link("https://www.sanidad.gob.es/areas/saludDigital/espacioEuropeoDS/docs/ehealth_ehds_qa_en_20260326.pdf")[26 March 2029] for the first kinds of data, in 2031 for discharge reports, test results and imaging.], [Read log from phase 1, exchange format parked])
]

*Still open:* whether the Health Data Space rules cover a system a hospital builds only for itself. Also open: what a practice with only private patients must use. The lawyer in phase 6 should answer both.

== Biggest risks ⚠️

- *kernoid is young.* Formats may still change. We pin one version and only update on purpose.
- *One server can break.* We have to design and test what happens when the machine dies.
- *Updates arrive late on an air-gapped machine.* Security fixes need a routine and a person responsible.
- *An emergency copy can be lost or stolen with its computer or tablet.* So it stays small and encrypted, and deletes itself.
- *One Mac holds all the code.* A broken Mac could take everything with it. Ophelia accepts that for now.
- *Scope grows fast.* Each phase must be usable before the next one starts.

#v(1fr)
#align(center)[#tulip(blush) #h(4pt) #tulip(butter, h: 48pt) #h(4pt) #tulip(lilac) \ #text(size: 9pt, fill: soft)[One small step at a time.]]
