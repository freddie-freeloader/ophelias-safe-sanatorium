# Plan: the image for staff computers 💻🌸

27 December 2026, for phase C. **Steps 1 and 2 are done**, the image itself is not built yet. Each step that installs or downloads something needs Ophelia's yes first.

## In short 🌷

- 🏗️ **Build it on this Mac**, in a small Linux helper that Apple's own virtualisation runs
- 🧪 **Try it on this Mac too**, in a window, before any real computer is needed
- 💾 **There is room now:** about 25 GB are free, and it needs roughly 10 to 12 GB
- 🖥️ **Real computers come last.** Which ones is Ophelia's choice, and can wait until step 4

## Where it can be built 🏗️

| Way | Good | Not so good |
| --- | --- | --- |
| ⭐ **Linux helper from nixpkgs** (`darwin.linux-builder-vz`) | Small. Starts when needed and stops after 10 quiet minutes. Builds for this Mac's kind of processor and, through Rosetta, for ordinary PCs. Can run the automatic tests | Its results stay inside it until we copy them out |
| NixOS in UTM, which is already installed | No change to the Mac's Nix | A whole second system to look after, and more disk space |
| A spare PC with Linux | The real thing, and fast for PCs | Needs that PC, and the code has to go there |
| A build service online | Nothing on the Mac | ❌ Out: the code stays on this Mac |

Found on this Mac:

- Apple M4, macOS 27.3, 24 GB memory, Rosetta is there. That is enough for the helper **and** for tests inside it (they need an M3 or newer)
- Nix is Lix 2.95.2. nix-darwin is there too, but **does not manage Nix** (`/etc/nix/nix.conf` belongs to Lix's installer). So its ready-made `nix.linux-builder` would refuse. We hand the helper its work directly instead
- Apple is ending Rosetta for Mac apps, but has said that it goes on for Linux helpers like this one. If not: a PC builds the image for PCs

## What it needs 💾

Calculated on 27 December 2026 with a draft (`trials/staff-computer-image/draft.nix`), without building it:

| What | Download | On disk |
| --- | --- | --- |
| The Linux helper | 0.3 GB | 1.0 GB |
| Parts for the image, for an ordinary PC | 1.8 GB | 4.3 GB |
| The same without firmware for every device there is | 0.9 GB | 3.4 GB |
| The finished image, in the helper and copied out | none | not measured, a guess: 2 to 5 GB |

- 🧹 The Nix store was cleared on 27 December 2026, with Ophelia's yes: 16.8 GB that nothing used any more. Eight older copies of Ophelia's own folders (`moneyz`, `nix-config`) had no exact original, so they stay, marked in `~/.local/state/nix/kept-2026-12-27`. Whether they may go is Ophelia's choice
- 🐘 The largest parts: firmware 0.9 GB, Chromium 0.8 GB, graphics 0.9 GB
- 🎯 The helper's own disk may grow to 20 GB by default. We limit it to what is free

## What is in the image 🎁

| Piece | How | Sure? |
| --- | --- | --- |
| One program on the whole screen | `cage` shows Chromium and nothing else. No desktop, no command line, nobody can log in to the system | In the draft |
| Only our pages | Chromium's own rules: everything blocked except the Sanatorium, its login and `localhost:8182`. No developer tools, downloads, extensions or saved passwords | Partly in the draft |
| Cannot be changed | The system is read-only and checks itself (dm-verity) | In the draft |
| Our `staff-computer` program | Its own user, always running | To build |
| A small encrypted place | For the address, the token, the sealed copy and the looks still to hand over. Opened by the computer's own chip (TPM), so a disk taken out is useless. It has to survive a restart, or a power cut would lose the copy | To try |
| **The way to the emergency copy** | When a page cannot load, the browser must go to `http://localhost:8182`, not show its own error. First try: a tiny extension of our own. Otherwise the program that starts the browser does it | ⚠️ To try early |
| Security keys | USB keys reach the browser. Other USB devices, such as sticks, are ignored | To try |
| The right time | From the Sanatorium's server. The end of the copy depends on it | To build |
| The hospital's own certificate | So that the server is trusted without the internet | To build |
| Printing | CUPS, with the ward's printer | Later step |
| Tablets | An on-screen keyboard. `cage` probably cannot show one beside the browser, so tablets may need `sway` or `labwc` instead | Later step |

- 🔑 **The image holds no secrets.** It is the same for every computer. The token of a computer comes on a USB stick at its first start, made by `sanatorium computer <name> <ward>`
- ↩️ **Two places for the system**, the running one and the next one. A bad update goes back by itself. By hand in phase C, signed and by USB stick in phase 5

## The steps 🪜

| Step | What | ✅ Done when | Needs a yes for |
| --- | --- | --- | --- |
| 1 🧹 Room ✅ | Clear out what nothing uses in the Nix store | Done: about 30 GB are free | Given |
| 2 🏗️ Helper ✅ | Set up the Linux helper | Done: it built and ran a tiny program for both kinds of processor | Given: 0.3 GB download. The Mac's password was not needed |
| 3 🧪 First image | For this Mac's processor, with our program in it, tried in a window and by automatic tests | Server off, and the ward board can still be read. The list below fails to get out | About 1.8 GB download |
| 4 🖥️ Real computer | The same image for ordinary PCs, on one real machine with a real key | Ophelia opens the copy on it | A computer to try, whose disk is wiped |
| 5 🌙 The rest of phase C | Quiet lock, quick change of person, touch, printing | As in `ROADMAP.md` | Its own yes |

## The Linux helper 🐧

| Do | Command (in the project's folder) |
| --- | --- |
| Start it, and leave it open | `dev/linux-helper/start.sh` |
| Build something in it | `dev/linux-helper/build.sh <what nix build takes>` |
| Stop it | Ctrl+C |
| Remove it | Stop it, delete `.devenv/state/linux-helper`, then `nix-store --gc` |

- 🔓 It needs no password and changes none of the Mac's Nix settings: the first plan had three. We ask it directly instead of teaching Nix about it
- 😴 It wakes up in about 12 seconds when asked, and falls asleep after 10 quiet minutes (both tried)
- 🎯 Its limits: 18 GB of disk, which it takes only as it fills, and 3 GB of memory. More memory may be needed for the automatic tests
- 🔒 It answers only on this Mac itself (`127.0.0.1:31022`) and cannot see the Mac's folders. Builds in it are walled off (`sandbox = true`)
- 🍎 While it is awake, macOS writes two small files of its own network sharing: `/etc/bootpd.plist` and `/etc/com.apple.mis.rtadvd.conf`. The first one stays afterwards, nearly empty
- 🧪 It offers what automatic tests need (`kvm`), for this Mac's kind of processor. No such test has run yet

## Trying to get out 🦹

Automatic tests on every build, then by hand on the real machine:

- Other addresses, `file://`, `chrome://` pages, "view source", new windows
- Keys: other consoles (Ctrl+Alt+F2), closing the browser, developer tools, print and save windows
- A USB stick, a second keyboard, a restart with a stick in it
- Crash the browser: it comes back at the Sanatorium
- Change the system on the disk: it does not start
- Take the disk out: neither the token nor the copy can be read
- Switch the server off in the middle of loading a page: the way to the emergency copy appears

## Not known yet 🌫️

- The draft was calculated, **not built or started**
- Whether a real security key reaches a window in UTM. If not, that part waits for step 4, and the tests use an invented key as before
- Which computers and tablets. Good to have: an ordinary PC (Intel or AMD), a TPM 2.0 chip, 8 GB memory, and Secure Boot with our own keys
- How long a build takes. The tiny programs took under a second, which says little about the image

## Looked up 📚

- nixpkgs, the version this project uses: `doc/packages/darwin-builder.section.md`, `nixos/modules/virtualisation/vz-vm.nix`, `nixos/modules/image/repart-verity-store.nix`
- [Rosetta goes on for Linux helpers](https://www.macrumors.com/2026/02/16/macos-tahoe-26-4-rosetta-2-warnings) and [Apple's guide to it](https://developer.apple.com/tutorials/data/documentation/virtualization/running-intel-binaries-in-linux-vms.md)
- [Two places for the system, with systemd-sysupdate](https://x86.lol/generic/2024/08/28/systemd-sysupdate.html)
- [How Chromium's list of allowed pages works](https://support.google.com/chrome/a/answer/7532419)
- [Another kiosk with an on-screen keyboard, which moved from cage to sway](https://git.factory.uga.edu/UGA-Innovation-Factory/athenix/commit/2b5314c614584363c13220debfa413cbe2f2483f)
