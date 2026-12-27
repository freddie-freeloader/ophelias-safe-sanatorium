# Ophelia’s Safe Sanatorium: roadmap 🏥🌸

Draft · 26 December 2026

## The short version 🌷

**Build the Sanatorium as its own program beside kernoid. Start with one tiny ward, using invented patients.**

- 🔐 **kernoid already brings** the logins, staff accounts, files, encryption and backup recipe.
- 🩺 **We build** everything about hospitals. kernoid has no patients, wards, beds or operations.
- 🌱 **First milestone (phase 1):** a nurse logs in, admits an invented patient, gives them a bed, and every look at the record is logged. All of it works with the network cable out.
- 🚦 **Real patients wait** until the safety gate (phase 6). kernoid is a pre-release without an external security audit.

🌼 **It comes in two sizes:** a hospital edition and a little one for doctor practices. Both are the same program with different parts switched on.

**What is decided** (26 December 2026):

- 🖥️ “OS” means a locked-down NixOS server plus staff computers and tablets that start straight into the Sanatorium. It is not a new operating system.
- 🏡 The code lives only on Ophelia’s Mac for now.
- 🧸 The first setting is a demo with invented patients, with German and EU rules as the yardstick.

## What kernoid gives us, and what is missing 🧩

Checked against kernoid 0.10.1 (its docs, design papers and a search of the code).

| Need | kernoid today | We build |
| --- | --- | --- |
| 👩‍⚕️ Staff logins | ✅ Passwords, passkeys, one-time codes, groups, roles ([login](https://kernoid.dev/login/)) | Hospital roles: nurse, doctor, front desk |
| 🔑 Who may see which patient | 🟡 A rules engine, `kernoid-access`, with rights that can expire | The rules themselves, plus emergency access |
| 🩺 Patients, wards, stays | ❌ Nothing | All of it |
| 👀 Log of who opened a record | ❌ The audit log covers administration and logins only ([audit log](https://kernoid.dev/administration/#audit-log)) | A read log, from day one |
| 📄 Documents | 🟡 Shared drives, rights per folder, virus scan. Keeps only the newest 10 old versions unless configured ([files](https://kernoid.dev/files/)) | Link to patient, document type, sign-off, nothing silently lost |
| 🔎 Search in PDFs | ❌ On kernoid’s own later list ([roadmap](https://kernoid.dev/roadmap/)) | Search by patient, type and date first |
| 🛏️ Rooms and devices | ❌ Bookable rooms are on kernoid’s later list too | Our own booking, safe against double booking |
| 🔪 Operations | ❌ Nothing | Plan, team, room, checklist |
| 📅 Staff calendars, tasks | ✅ Calendars and tasks, shareable | A copy of shifts and operations, if wanted |
| 🗑️ Keep and delete rules | 🟡 Building blocks for holds, minimum periods and erasure ([privacy](https://kernoid.dev/privacy/)) | Patient records plugged into them |
| 🔌 Talking to other hospital systems (FHIR, HL7, DICOM) | ❌ Nothing | Later, only if needed |
| 📴 Running air-gapped | 🟡 Runs on your own server, and has a NixOS module. No air-gap guide | Offline install, updates, certificates, backups |

**How the pieces sit together** 🏡

- **kernoid** runs unchanged and handles people, logins and files.
- **Sanatorium** is a new program with its own database. It logs in through `kernoid-auth`, the way kernoid suggests for a [suite of programs](https://kernoid.dev/building-on-kernoid/).
- **Patients are not kernoid accounts.** They are records in the Sanatorium, so they never get a login by accident.
- **ophelias-lavender** (Mental log) stays a private notebook. It has no hospital parts, and personal thoughts should not mix with patient data. We borrow its promises: quiet, kind, undo, works by keyboard and touch.

## Two editions, one program 🏥🌼

The practice edition is the hospital edition with fewer rooms in the house. Fixes and safety work help both.

| Part | 🏥 Hospital | 🌼 Practice |
| --- | --- | --- |
| Patients, documents, read log | ✅ | ✅ |
| Room and device booking | ✅ | ✅ |
| Wards, beds, stays | ✅ | – |
| Operations | ✅ | – |
| Appointments with a doctor | Later, for outpatient clinics | ✅ |
| Waiting room list | Later, for outpatient clinics | ✅ |
| Visit notes | Later, for outpatient clinics | ✅ |
| Locked-down staff computers and tablets | ✅ | Optional |
| Where it runs | A server | One small computer in the practice |

- 🧸 **Small on purpose:** kernoid can keep its files in a plain folder on [one machine](https://kernoid.dev/configuration/), so a practice needs no separate storage service.
- ⚠️ **A limit to know:** a German practice that bills statutory health insurance needs certified software for that, and an online link to the national health network. So there our edition can be a calm helper beside the certified software, not a replacement. That is also why locked-down staff computers are optional in a practice: a computer that only opens the Sanatorium cannot run the certified software.

## The phases 🪜

Each phase ends with something you can click through. No dates yet.

| Phase | You get | Needs |
| --- | --- | --- |
| 0 🌱 Seedbed | An empty app you can log in to, offline | Ophelia’s yes to build |
| 1 🛏️ Tiny ward | Patients, beds, read log | Phase 0 |
| C 💻 Staff computers and tablets | They start straight into the Sanatorium, and the ward board stays readable if the server is down | Phase 1 |
| 2 📄 Documents | Files on the patient record | Phase 1 |
| 3 🚪 Rooms and devices | Booking without clashes | Phase 1 |
| P 🌼 Little practice | The practice edition | Phases 2 and 3 |
| 4 🔪 Operations | Operation plan and checklist | Phases 2 and 3 |
| 5 📴 Air-gap box | Install, update, restore from a USB stick | Phase 1, best after C, P and 4 |
| 6 🚦 Safety gate | A yes or no for real patients, for each edition | All parts of that edition |

### Phase 0: Seedbed 🌱

🌱 Built on 26 December 2026.

- New local git repository on Ophelia’s Mac, so our kernoid fork stays easy to update. Nothing goes online.
- No regular backup for now, as Ophelia decided. A copy can be made by hand.
- kernoid and the Sanatorium start together on one machine. Parts can be switched on and off, so both editions share one program.
- Login works, with the three roles: nurse, doctor, front desk.
- A test that blocks the internet and checks that everything still works.
- ✅ **Done when:** you log in with the network cable out.

### Phase 1: Tiny ward 🛏️ (first milestone)

🛏️ Built on 26 December 2026.

- Add, find and correct a patient. Old values stay visible.
- Admit, move to another bed, discharge.
- A ward board: who lies where.
- Rules: staff see patients of their own ward.
- Emergency access: allowed with a reason, ends by itself, always logged.
- Read log: who opened which record, and when.
- The Sanatorium uses its own small rules, not kernoid’s rules engine: they read the same list that says who lies where, so the two can never disagree.
- Emergency access is for reading and lasts 60 minutes. After a discharge, the ward no longer sees the record. The front desk sees everyone.
- Not yet: a page for failed emergency tries (they are logged already), and one for changing wards and staff (a file, for now).
- ✅ **Done when:** one invented patient goes from admission to discharge, and the log shows every look.

### Phase C: Staff computers and tablets 💻

🕯️ Begun on 26 December 2026: the emergency copy works. On 27 December, Ophelia opened it with a real USB security key while the server was off. The first NixOS image runs in a window on her Mac. A real PC is planned in `REAL-PC.md`.

- A NixOS image for the computers and tablets staff use. It starts straight into the Sanatorium and opens nothing else.
- Tablets to carry around the ward: big buttons, everything works by touch. They must be tablet PCs that can run NixOS. iPads and most Android tablets cannot.
- It locks itself after a quiet moment, and changing to another person is quick.
- **Emergency copy:** if the server is down, the ward board can still be read. It shows how old it is, and nothing can be changed.
- The copy is small and encrypted, holds only the own ward, and deletes itself after a set time. Every look is noted and joins the read log once the server is back.
- Tablets carry the copy too. They get lost more easily, so there it deletes itself sooner, and a tablet reported lost gets no new copies.
- Whoever is switched off in kernoid, or is no longer a nurse or doctor there, loses their security key within half a minute.
- A login ends as quickly once one of its roles is taken away.
- A small trial settles how staff log in while the server is down, because kernoid’s login lives on the server. Tried on 26 December 2026: a personal security key with a PIN works, a short PIN alone is guessed too fast, and four random words work as a spare. See `trials/offline-login`.
- Ophelia chose security keys only: one with a PIN for every nurse and doctor. Whoever forgets theirs asks a colleague.
- The copy lasts 8 hours on a computer and 2 on a tablet.
- Printing works. Until phase 5, updates are put on by hand.
- ✅ **Done when:** the server is switched off and a nurse can still read the ward board. A tester cannot get out of the Sanatorium, and cannot read the copy without logging in.

### Phase 2: Documents 📄

- Upload, view and sort documents on a patient.
- Draft, then signed off. A signed document is never changed, only replaced by a new version.
- Decide where the bytes live: a kernoid drive or our own encrypted store. A small trial settles it.
- Keep periods and deletion requests for patients.
- ✅ **Done when:** a discharge letter is written, signed and found again, and a nurse of another ward cannot open it.

### Phase 3: Rooms and devices 🚪

- List of rooms, beds and devices, with “out of order”.
- Book a time. The database itself refuses a double booking.
- Day and week view.
- ✅ **Done when:** two people book the same room at the same moment and exactly one gets it.

### Phase P: Little practice 🌼

- A practice setting that switches off wards, beds and operations.
- Appointments: book, move and cancel, with a doctor and a room.
- Waiting room list: arrived, waiting, with the doctor, done.
- A short visit note on the patient record.
- Rules fit a small team: everyone sees the day plan, and visit notes are for those who treat.
- This can swap places with phase 4, because neither needs the other.
- ✅ **Done when:** an invented practice gets through a morning with five appointments and one walk-in.

### Phase 4: Operations 🔪

- Plan an operation: patient, team, room, devices, time.
- States: planned, ready, running, done, cancelled.
- A checklist before, during and after.
- Moving one operation shows what else it touches.
- ✅ **Done when:** a day with three operations survives one emergency being squeezed in.

### Phase 5: Air-gap box 📴

- One NixOS image with everything inside.
- Signed updates by USB stick, with a way back to the version before. The server hands them on to the staff computers and tablets.
- The hospital’s own certificates and clock, because public ones need the internet.
- Virus signatures carried in by hand.
- Backup on separate media, with the main key kept somewhere else.
- Paper fallback: print the ward board and the operation plan.
- ✅ **Done when:** a fresh machine is restored from backup without ever going online.

### Phase 6: Safety gate 🚦

- Outside security test of the whole system, staff computers and tablets included.
- kernoid has a stable release and its planned external audit.
- Data protection assessment and a lawyer’s view on the rules below.
- Trial run with staff, still with invented patients.
- ✅ **Done when:** you have a written yes or no for real patient data.

### Parked for later 🌙

- Medication, dosage and alarms (these can turn it into a medical device)
- Lab, X-ray images
- Exchange with other hospitals
- Patient portal
- Billing with health insurers, e-prescriptions and the link to the national health network. These need certification and go online, so they do not fit an air-gapped box

## Three decisions, settled 💗

Ophelia chose these on 26 December 2026.

1. **What does “OS” mean here?**
   - 💗 A locked-down NixOS server and locked-down staff computers and tablets. This added phase C.
2. **Where does the code live?**
   - 💗 Only on Ophelia’s Mac for now, in a local git repository. No GitHub repository.
   - Good to know: `kernoid-auth` is AGPL, so the Sanatorium’s server would be AGPL too.
3. **Who is it for first, and in which country?**
   - 💗 A demo with invented patients, designed with German and EU rules in mind.
   - If a real clinic comes along, the lawyer and the data protection work move to the very start.

## Rules that shape the order ⚖️

This is a programmer’s reading, not legal advice.

| Rule | What it says | What we do |
| --- | --- | --- |
| [German civil code, § 630f](https://www.gesetze-im-internet.de/bgb/__630f.html) | Changes to a record must leave the original visible. Keep records 10 years after treatment ends | History from phase 1, keep periods in phase 2 |
| [SGB V, § 391](https://www.gesetze-im-internet.de/sgb_5/__391.html) | 🏥 German hospitals must secure their IT to the state of the art | Input for phases C, 5 and 6 |
| [SGB V, § 390](https://www.gesetze-im-internet.de/sgb_5/__390.html) | 🌼 Practices in statutory health care must follow a binding IT security guideline | Input for phases P, 5 and 6 |
| [Certified practice software](https://www.kbv.de/praxis/tools-und-services/praxisnachrichten/2025/12-04/abrechnung-mit-praxissoftware-ohne-kob-zertifikat-kbv-verhindert-unfaire-haerten) | 🌼 Since 1 January 2026, billing statutory health insurance needs software that passed a conformity check, with some grace periods | We leave billing out and sit beside certified software |
| [National health network](https://www.kbv.de/praxis/digitalisierung/telematikinfrastruktur) | 🌼 The electronic patient record, e-prescriptions and electronic sick notes run over it, through an online link | Stays parked |
| [EU guidance on medical software](https://health.ec.europa.eu/document/download/b45335c5-1679-4c71-a91c-fc7a4d37f12b_en) | Admission, scheduling and record storage alone are not a medical device. Modules that help diagnose or treat can be | Dosage, drug checks and alarms stay parked |
| [European Health Data Space](https://health.ec.europa.eu/ehealth-digital-health-and-care/certification-ehr-systems_en) | Record systems on the market will need CE marking, an exchange format and access logs. This starts [26 March 2029](https://www.sanidad.gob.es/areas/saludDigital/espacioEuropeoDS/docs/ehealth_ehds_qa_en_20260326.pdf) for the first kinds of data, and in 2031 for discharge reports, test results and imaging | Read log from phase 1, exchange format parked |

**Still open:** whether the Health Data Space rules cover a system a hospital builds only for itself. Also open: what a practice with only private patients must use. The lawyer in phase 6 should answer both.

## Biggest risks ⚠️

- **kernoid is young.** Version 0.10.1 is a pre-release, and formats may still change. We pin one version and only update on purpose.
- **One server can break.** kernoid’s docs describe backup and restore, but we have to design and test what happens when the machine dies.
- **Updates arrive late on an air-gapped machine.** Security fixes need a fixed routine and a person responsible.
- **An emergency copy can be lost or stolen with its computer or tablet.** So it stays small and encrypted, and deletes itself.
- **One Mac holds all the code.** Without a copy elsewhere, a broken Mac could take everything with it. Ophelia accepts that for now.
- **Scope grows fast.** Hospitals need everything, so each phase must be usable before the next one starts.
