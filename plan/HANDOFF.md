# Handoff: Ophelia's Safe Sanatorium 🏥🌸

For the agent that takes over on Ophelia's Mac. Written on 26 December 2026.

## Where things stand

- **Phase 0 is built** (26 December 2026), after Ophelia's yes: an empty app with login, three roles and both editions. See the `README.md` one folder up.
- **Phase 1 is built** (26 December 2026), after Ophelia's yes: patients, beds, the ward board, own-ward rules, emergency access and the read log.
- **Phase C is approved and has begun** (26 December 2026) with the trial of logging in while the server is down: [`trials/offline-login`](../trials/offline-login/README.md). Ophelia chose **security keys only**, and a forgotten key means asking a colleague.
- **Built in phase C so far:** adding a security key, sealed copies, the program for staff computers, reporting one lost, late looks joining the log.
- **Still to build in phase C:** the image on a real PC, touch and tablets, locking the everyday login and changing person quickly, printing. In an ordinary browser a page that is loading in an outage still shows the browser's own error. The image leads to `http://localhost:8182` then.
- **Tried with a real security key** on 27 December 2026: Ophelia's "Clife Key" over USB, in Chrome Canary 162 on her Mac. She added it, switched the server off and opened the copy, and the look joined the log. Other keys, a real key in the image, and tablets are untried.
- Easily confused: kernoid's login page has a key button of its own. The key for the emergency copy is not registered there, so it answers "not registered with this website".
- **Whoever is switched off or deleted in kernoid, or is no longer a nurse or doctor there, loses their key** (since 27 December 2026). Roles through a group count too. The Sanatorium asks every 30 seconds, as a service account that may only read the directory. Switched on again, they add their key anew. While kernoid does not answer clearly, all keys stay, and the log says so.
- **A login ends once one of its roles is taken away**, also within half a minute (since 27 December 2026). Whoever has another role left logs in again. A new role counts from the next login. While kernoid does not answer clearly, logins stay as well; they last 8 hours at most.
- `src/leavers.rs` reads and deletes in kernoid-auth's own table `kernoid_auth_sessions`, because the library cannot list logins. Look at it again with every new release of kernoid-auth.
- Gordon's choices in phase C, not Ophelia's: 8 hours on a computer and 2 on a tablet, one key for each person, everyone working on a ward can report its computers lost.
- **The first NixOS image is built** (27 December 2026): [`IMAGE.md`](IMAGE.md) says what is tested and what is not. It lives in `image/`, runs in a window on this Mac and passes `image/test.sh`. No real computer has started it, and the version for ordinary PCs is not built. This Mac builds it in a small Linux helper (`dev/linux-helper`). Two gaps to close before a real PC, both in [`REAL-PC.md`](REAL-PC.md): started from USB the image switches off its own drive, and the chip opens the encrypted place for any system on that computer. Every further download needs Ophelia's yes, step 4's too.
- **Phase 2 is not approved yet.** Ask before you build it.
- Gordon's choices in phase 1, not Ophelia's: rules in our own SQL (`src/access.rs`) instead of `kernoid-access`; emergency access lasts 60 minutes and is for reading; the front desk sees every patient; after a discharge the ward no longer sees the record; in the practice edition the whole team sees everyone.
- **No regular backup, by Ophelia's decision** (26 December 2026): "local is fine for now". Do not set one up or keep asking. `devenv shell -- backup <folder>` makes a copy by hand.
- This folder was moved here from the Mental log checkout. The code around it is a local git repository without a remote. Keep it that way until Ophelia says otherwise.
- It runs kernoid 0.10.0, because that release was already built on this Mac. The notes below were checked against 0.10.1.

## What Ophelia asked for

- A safe "OS" for hospitals, with kernoid as the backend: patients, documents, operations, rooms and other resources.
- It can run offline and air-gapped.
- A smaller edition for doctor practices.
- The plan saved, plus a dark, kawaii PDF built with devenv, nix unstable and Typst.
- Replies that are AuDHD-friendly: kawaii, bullet points instead of long sentences, emojis for readability. The assistant is "Gordon the programmer".

## Decided by Ophelia (26 December 2026)

1. "OS" means a locked-down NixOS server plus locked-down staff computers and tablets.
2. The code lives only on this Mac for now, in a local git repository. No GitHub repository.
3. The first setting is a demo with invented patients, with German and EU rules in mind.
4. Phase C comes right after phase 1, includes tablets, and keeps the ward board readable if the server is down. The emergency copy is on tablets too. So some patient data does stay on staff computers and tablets, encrypted.

## Still open (suggestions, not decisions)

1. The details of phase C are Gordon's: which tablets, the limits of the emergency copy (shorter on tablets), and updates by hand until phase 5.
2. The architecture is a proposal too: a separate program beside an unchanged kernoid, with its own database and login through `kernoid-auth`. Patients are not kernoid accounts.
3. Whether Mental log stays fully separate from the Sanatorium. The plan assumes yes.

## Files

| File | What it is |
| --- | --- |
| `ROADMAP.md` | The plan as text. Read this first |
| `roadmap.typ` | Source of the PDF |
| `roadmap.pdf` | The PDF, 16 pages, A5 |
| `devenv.nix`, `devenv.yaml`, `devenv.lock` | The build setup of the PDF. The app has its own, one folder up |
| `README.md` | How to build the PDF |

- The plan also lives in a [Claude Doc](https://claude.ai/artifact/Yb8e84udpFZ5DrTSAzvQSG). It is behind: it does not have the settled decisions, phase C, or the state of phases 0, 1 and C yet.
- When the plan changes, change `ROADMAP.md` and `roadmap.typ` together. Say that the Doc is behind if you cannot edit it.
- The PDF builds on Linux with devenv 2.4.0, and on Ophelia's Mac too.

## What was checked in kernoid 0.10.1

Read from its docs, design papers (`kpr/`) and a search of the code. Nothing was run.

- No hospital features, and no FHIR, HL7 or DICOM.
- The audit log covers administration and logins, not who opened a file (`docs/administration.md`, "Audit log").
- Rooms and devices that can be booked are only on its later list (`docs/roadmap.md`).
- Files keep the newest 10 old versions unless configured (`files.versions_kept`).
- `kernoid-access` has rights that expire (`kpr/0016-access.md`). This suits emergency access.
- Over kernoid's privacy API a subject is an account. A program with other subjects, such as patients, uses the privacy crate itself (`kpr/0020-privacy.md`).
- It has a NixOS module (`docs/nixos.md`) but no air-gap guide.
- It is a pre-release, and its external security audit is still planned (`SECURITY.md`).

## Please keep to this

- Use invented patients only. No real patient data before the safety gate (phase 6).
- The GitHub repositories `freddie-freeloader/kernoid` and `freddie-freeloader/ophelias-lavender` are public. Do not commit or push the plan there without a yes from Ophelia.
- The legal notes are a programmer's reading, not legal advice.

## Good first step

Go on with phase C in `ROADMAP.md`: the image on a real PC is planned step by step in `REAL-PC.md`. Each of its steps needs Ophelia's yes. It starts from a USB drive, so the PC's own disk is not wiped.
