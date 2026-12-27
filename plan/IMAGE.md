# Plan: the image for staff computers 💻🌸

27 December 2026, for phase C. **Steps 1 to 3 are done:** the first image is built, tested and runs in a window on this Mac. No real computer has started it yet. Each step that installs or downloads something needs Ophelia's yes first.

## In short 🌷

- 🏗️ **Build it on this Mac**, in a small Linux helper that Apple's own virtualisation runs
- 🧪 **Try it on this Mac too**, in a window, before any real computer is needed
- 💾 **It is tight:** about 10 GB are free with the helper, its results and the window's computer on the disk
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

The downloads were calculated on 27 December 2026 with a draft, before building. The image is measured:

| What | Download | On disk |
| --- | --- | --- |
| The Linux helper | 0.3 GB | 1.0 GB |
| Parts for the image, for an ordinary PC | 1.8 GB | 4.3 GB |
| The same without firmware for every device there is | 0.9 GB | 3.4 GB |
| The finished image, for this Mac's processor | none | 1.7 GB for each copy |

- 🧹 The Nix store was cleared on 27 December 2026, with Ophelia's yes: 16.8 GB that nothing used any more. Eight older copies of Ophelia's own folders (`moneyz`, `nix-config`) had no exact original, so they stay, marked in `~/.local/state/nix/kept-2026-12-27`. Whether they may go is Ophelia's choice
- 🐘 The largest parts: firmware 0.9 GB, Chromium 0.8 GB, graphics 0.9 GB
- 🎯 The helper's own disk may grow to 20 GB by default. We limit it to what is free

## What is in the image 🎁

| Piece | How | State |
| --- | --- | --- |
| One program on the whole screen | `cage` shows Chromium and nothing else. No desktop, no command line, nobody can log in to the system | ✅ Tested |
| Only our pages | Chromium's own rules: everything blocked except the Sanatorium, its login and `localhost:8182`. No developer tools, downloads, printing, other extensions or saved passwords | ✅ Tested |
| Cannot be changed | The system is read-only and checks itself (dm-verity). The rest is in memory | ✅ Tested. Without Secure Boot, a whole other system could still be started: step 4 |
| Our `staff-computer` program | Its own user, always running | ✅ Tested |
| A small encrypted place | For the token, the sealed copy and the looks still to hand over. Made at the first start, opened by the computer's own chip (TPM) | ✅ Tested, with a simulated chip. ⚠️ The chip still opens it for any system started on that computer, see [`REAL-PC.md`](REAL-PC.md) |
| The way to the emergency copy | A tiny extension of our own (`image/extension`). When a page cannot load, it goes to `http://localhost:8182` | ✅ Tested |
| Setup stick | USB stick named `SANATORIUM` with one file, `token`. Afterwards sticks are switched off | ✅ Tested |
| Security keys | USB keys reach the browser | 🌫️ Untried in the image |
| Keyboard | German, as a setting (`sanatorium.keyboard`) | Built. Tried only with the American one |
| Two places for the system | The running one and the next one, so that a bad update goes back by itself | To build |
| The right time | From the Sanatorium's server. The end of the copy depends on it | To build |
| The hospital's own certificate | So that the server is trusted without the internet. The window uses `http` on this Mac alone | To build |
| Printing | CUPS, with the ward's printer | Later step |
| Tablets | An on-screen keyboard. `cage` probably cannot show one beside the browser, so tablets may need `sway` or `labwc` instead | Later step |

- 🔑 **The image holds no secrets.** It is the same for every computer. The token of a computer comes on a USB stick at its first start, made by `sanatorium computer <name> <ward>`
- ↩️ **Two places for the system**, the running one and the next one. A bad update goes back by itself. By hand in phase C, signed and by USB stick in phase 5

## The steps 🪜

| Step | What | ✅ Done when | Needs a yes for |
| --- | --- | --- | --- |
| 1 🧹 Room ✅ | Clear out what nothing uses in the Nix store | Done: about 30 GB are free | Given |
| 2 🏗️ Helper ✅ | Set up the Linux helper | Done: it built and ran a tiny program for both kinds of processor | Given: 0.3 GB download. The Mac's password was not needed |
| 3 🧪 First image ✅ | For this Mac's processor, with our program in it, tried in a window and by automatic tests | Done: server off, and the test still reads the ward board with an invented key. Nothing it tried from the list below got out | Given: 1.8 GB download |
| 4 🖥️ Real computer | The same image for ordinary PCs, on one real machine with a real key. Planned in [`REAL-PC.md`](REAL-PC.md) | Ophelia opens the copy on it | 2.2 GB download, a PC to try and a USB drive that gets wiped. The PC's own disk stays as it is |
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
- 🎯 Its limits: 18 GB of disk, which it takes only as it fills and gives back when something is deleted, 8 GB of memory and 6 processor cores while awake
- 🔒 It answers only on this Mac itself (`127.0.0.1:31022`) and cannot see the Mac's folders. Builds in it are walled off (`sandbox = true`)
- 🍎 While it is awake, macOS writes two small files of its own network sharing: `/etc/bootpd.plist` and `/etc/com.apple.mis.rtadvd.conf`. The first one stays afterwards, nearly empty
- 🐌 It only builds. Computers inside the helper were far too slow for the tests, so those run on the Mac itself

## The image 📦

The helper has to run for the first build, and after a change.

| Do | Command (in the project's folder) |
| --- | --- |
| Test it, from inside and from USB at once: 3 minutes, and a few more when it has to build | `image/test.sh` |
| Open it in a window. Its server is this Mac's Sanatorium (`devenv up`) | `image/window.sh` |
| The same as a brand-new computer | `image/window.sh again` |
| Remove the test's and the window's computers | Delete `.devenv/state/image` |

- 🧩 `staff-computer.nix` is the image itself. `tested.nix` and `trial.nix` are small additions for the test and the window, and `pc.nix` for ordinary PCs
- 🖼️ The test leaves pictures of the screen in `.devenv/state/image/pictures`
- 👩‍💻 `window.sh` adds a computer called "Window on the Mac" to the ward Moonflower. `again` adds another one, and the old one stays listed
- ⏱️ From switching on to the Sanatorium: about 10 seconds in the test

## Trying to get out 🦹

Tested automatically with `image/test.sh`:

- ✅ Ten other addresses: `file://`, `chrome://` pages, "view source", `data:` and others
- ✅ 36 keys and combinations: new tabs and windows, developer tools, print, save, other consoles (Ctrl+Alt+F2). At most a message comes, and Esc closes it
- ✅ A USB stick after the setup: ignored, also when it is in at the start. A USB drive that the system itself was started from stays on
- ✅ Close or crash the browser: it comes back at the Sanatorium
- ✅ Change the system on the disk: it does not start
- ✅ Put the disk into another computer: the token and the copy stay shut. (Another system on the *same* computer could open the token)
- ✅ Switch the server off, then load a page: the emergency copy appears. After a power cut too

Three protections were taken out on purpose (addresses, extra tabs, sticks), and the test noticed each time.

Still to try, by hand on the real machine:

- A second keyboard
- Switch the server off in the middle of loading a page
- Shift+Esc shows Chromium's list of tasks. It can end nothing, but it is not pretty

## Not known yet 🌫️

- **The image for ordinary PCs** (`pc`) was started once on an imitated PC, but never on a real one
- Whether a real security key reaches the window. The test hands an invented key's secret to our program directly, not through the browser
- A real chip (TPM), real Wi-Fi and graphics, and Secure Boot
- Which computers and tablets. Good to have: an ordinary PC (Intel or AMD), a TPM 2.0 chip, 8 GB memory, and Secure Boot with our own keys

## Looked up 📚

- nixpkgs, the version this project uses: `doc/packages/darwin-builder.section.md`, `nixos/modules/virtualisation/vz-vm.nix`, `nixos/modules/image/repart-verity-store.nix`
- [Rosetta goes on for Linux helpers](https://www.macrumors.com/2026/02/16/macos-tahoe-26-4-rosetta-2-warnings) and [Apple's guide to it](https://developer.apple.com/tutorials/data/documentation/virtualization/running-intel-binaries-in-linux-vms.md)
- [Two places for the system, with systemd-sysupdate](https://x86.lol/generic/2024/08/28/systemd-sysupdate.html)
- [How Chromium's list of allowed pages works](https://support.google.com/chrome/a/answer/7532419)
- [Another kiosk with an on-screen keyboard, which moved from cage to sway](https://git.factory.uga.edu/UGA-Innovation-Factory/athenix/commit/2b5314c614584363c13220debfa413cbe2f2483f)
