# Ophelia's Safe Sanatorium 🏥🌸

A calm hospital platform that also works with the network cable out.

- 🛏️ **Now:** phase 1, the tiny ward. Patients, beds, and a log of every look
- 🕯️ **And a first piece of phase C:** the ward board stays readable while the server is down
- 🧸 **Invented patients only.** Real ones wait for the safety gate (phase 6).
- 🏡 **Only on this Mac.** No copy online, and no regular backup for now.
- 🗺️ **The plan:** [plan/ROADMAP.md](plan/ROADMAP.md), or as a [cute PDF](plan/roadmap.pdf)

## Start it 🌷

| Do | Command (in this folder) |
| --- | --- |
| Start | `devenv up -d` |
| See who can log in | `devenv shell -- staff` |
| Stop | `devenv processes down` |
| Start as a doctor practice | `SANATORIUM_EDITION=practice devenv up -d` |

- 🌐 Then open <http://sanatorium.localhost:8181>
- 👩‍⚕️ The first start makes invented staff: two nurses on two wards, a doctor, the front desk, and one visitor who may not come in
- 🗑️ Everything it keeps is in `.devenv/state/sanatorium`. Without that folder it begins again, with new staff

## Try the tiny ward 🛏️

1. Log in as **nell** (nurse on Moonflower) and choose *Someone arrives*
2. Move the patient to another bed, and correct a name
3. In a private window, log in as **nico** (nurse on Starlight). They see nobody of Moonflower, except with *Emergency*
4. As nell, open the record and then *Who has looked at this record*
5. Discharge the patient. From now on only **fern** (front desk) finds the record

## Switch the server off 🕯️

You need a USB security key with a PIN (FIDO2, with the "hmac-secret" extension), and Chrome or another Chromium browser.

1. Log in as `nell@sanatorium.example` with the password, not with a key. Choose *My key* and add your key
2. Open the staff computer at <http://localhost:8182> and choose *Go on*. From then on, the Sanatorium's pages know the way back
3. `devenv processes stop sanatorium`: PostgreSQL, kernoid and the Sanatorium are gone
4. After about ten seconds, the open page offers the emergency copy. Open it with your key
5. `devenv processes start sanatorium`: soon the look is in the log of each patient it showed

- 🔑 The copy is sealed to the nurses and doctors of the ward. Neither the server nor the staff computer keeps anything that opens it
- ⏳ It deletes itself after 8 hours, on a tablet after 2
- 📱 Lost? *Wards*, then *Staff computers of the ward*. It gets no new copies
- 🚪 The login page has a key button of its own. This key is not for that one, only for the emergency copy
- 🙋 A forgotten key means asking a colleague: Ophelia's choice
- 👋 Someone leaves, or is no longer a nurse or doctor? Switch off their account, or take away the role, in kernoid. Their key ends within half a minute, and the next copy no longer opens with it
- ⚠️ If the server goes down before that next copy, the old one still opens with their key until it ends
- ⚠️ A role that is taken away ends the key, but not a login that is already open: that lasts up to 8 hours. Switching off the account ends both

## Who sees what 👀

- **Nurses and doctors:** the patients who lie on their own wards now
- **Front desk:** everyone. **Practice edition:** the whole small team sees everyone
- **Emergency:** a nurse or doctor gives a reason, and can read that one record for 60 minutes
- **Every look is written down first.** If that fails, the page is not shown
- The program's own database account can add to the log and to old versions, but not change or delete them
- Wards, beds and who works there: `.devenv/state/sanatorium/house.toml`, read at every start

## Check it ✅

```sh
devenv shell -- check
```

- 🔎 Formatting, warnings and the quick tests, each with an empty database of its own
- 🔌 `dev/check-offline.sh`: a fresh Sanatorium with the internet blocked, used by a real browser. It first proves that the block works. macOS only so far

## A copy, if you want one 💾

```sh
devenv shell -- backup /Volumes/<disk>/<folder>
```

- One file with the whole history. Nothing does this by itself: Ophelia chose local only for now

## How it fits together 🧩

- **kernoid 0.10.0**, unchanged: staff accounts, logins, roles. Port 8180
- **The Sanatorium** (Rust, axum): its own program with its own database. Port 8181. It logs in through `kernoid-auth`
- **PostgreSQL**: one server, two databases, reached only through a socket in the state folder
- It is apart from any other kernoid on this Mac

| Where | What |
| --- | --- |
| `src/roles.rs` | Nurse, doctor, front desk |
| `src/parts.rs` | The parts, and which edition has them |
| `src/access.rs` | Who may see which patient, emergency access, the log |
| `src/patients.rs`, `src/wards.rs` | Patients and their versions; beds, stays, the board |
| `src/tiny_ward.rs` | What happens on each click |
| `migrations/` | The tables, and what the program may do with them |
| `src/house.rs` | Reads `house.toml` |
| `src/emergency_copy.rs` | How a ward's copy is sealed and opened |
| `src/leavers.rs` | Asks kernoid who is switched off or no longer a nurse or doctor, and ends their key |
| `src/computers.rs` | Security keys, staff computers, and their late looks |
| `src/staff_computer.rs`, `src/bin/` | The program on each staff computer |
| `src/web.rs` | Who may come in, and the addresses |
| `src/pages.rs`, `static/` | The pages, their look, the fonts |
| `dev/stack.sh`, `dev/setup*.sh` | Start everything together, and the first setup |
| `dev/staff-computer.sh` | A staff computer on this Mac |
| `e2e/`, `tests/` | Browser tests, page tests |
| `trials/` | Small experiments, not part of the program |

To switch single parts, add a table to the configuration (`Config` in `src/config.rs`):

```toml
[parts]
appointments = true
operations = false
```

## Before real use ⚠️

- `dev/` is for trying out: plain HTTP on this machine, and one shared password. A real server comes with phase 5

AGPL-3.0-or-later, because `kernoid-auth` is. The fonts are under the [Open Font License](static/fonts/OFL.txt).
