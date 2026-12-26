# Ophelia's Safe Sanatorium 🏥🌸

A calm hospital platform that also works with the network cable out.

- 🌱 **Now:** phase 0, the seedbed. An empty app you can log in to.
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
- 👩‍⚕️ The first start makes invented staff: a nurse, a doctor, the front desk, and one visitor who may not come in
- 🗑️ Everything it keeps is in `.devenv/state/sanatorium`. Without that folder it begins again, with new staff

## Check it ✅

```sh
devenv shell -- check
```

- 🔎 Formatting, warnings and the quick tests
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
| `src/web.rs` | Who may come in, and the addresses |
| `src/pages.rs`, `static/` | The pages, their look, the fonts |
| `dev/stack.sh`, `dev/setup.sh` | Start everything together, and the first setup |
| `e2e/`, `tests/` | Browser tests, page tests |

To switch single parts, add a table to the configuration (`Config` in `src/config.rs`):

```toml
[parts]
appointments = true
operations = false
```

## Before real use ⚠️

- `dev/` is for trying out: plain HTTP on this machine, and one shared password. A real server comes with phase 5

AGPL-3.0-or-later, because `kernoid-auth` is. The fonts are under the [Open Font License](static/fonts/OFL.txt).
