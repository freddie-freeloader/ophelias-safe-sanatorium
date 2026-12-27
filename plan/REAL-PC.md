# Plan: the first real PC 🖥️🌸

27 December 2026, step 4 of [`IMAGE.md`](IMAGE.md). **Step 1 is done:** the version for PCs is built, and an imitated PC started it on this Mac. No real PC has. Nothing is installed.

## In short 🌷

- 🔌 **Start from a USB drive first.** Nothing inside the PC gets wiped, only the USB drive
- 🧪 **Ophelia's key opens the copy on it:** that is the goal, and the USB drive is enough for it
- 💣 **Wiping the PC's own disk comes last,** with its own yes, and only if a PC may stay a staff computer
- 🌼 **Invented patients only,** as everywhere before phase 6

## Which PC 💻

| | Needed | Why |
| --- | --- | --- |
| Processor | Intel or AMD, 64 bit | The PC version is for these. No Mac |
| Chip | TPM 2.0 | Opens the encrypted place. A PC that officially runs Windows 11 has one |
| Start | UEFI, Secure Boot can be switched off, starting from USB is allowed | Our image is not signed yet. PCs from a workplace often forbid this |
| Memory | 8 GB | The window on the Mac runs with 2 GB, so 4 GB may do |
| Network | A socket for a cable | The image has no Wi-Fi yet |
| USB | 2 free sockets besides keyboard and mouse | The drive stays in. The setup stick, then the key, share the other |
| Graphics | Intel or AMD | NVIDIA is more likely to need extra work |

- 👍 An old office PC or a laptop is fine. A laptop brings its own keyboard, but closing the lid is untried
- 👎 Better not: the only computer somebody needs, or one from work

Also needed: a USB drive of 8 GB or more (the image takes 2.8 GB, and 1 GB more at the first start), a small USB stick for the setup, a network cable (the Mac may need an adapter), and the security key.

## What gets wiped 🧹

| Step | Wiped | Untouched |
| --- | --- | --- |
| Start from the USB drive | **The whole USB drive**, and the setup stick | The PC's own disk |
| Own keys for Secure Boot | The PC's list of trusted keys changes. It can be set back in its settings | The PC's own disk |
| Install inside the PC | **Everything on the PC**: system, files, recovery partition | Nothing. There is no way back without a backup |

- 🔑 **Windows on it?** Find its BitLocker recovery key **before** changing Secure Boot, or pause BitLocker. Otherwise Windows may ask for that key at its next start
- ↩️ **Back to before**, after the USB drive: pull it out, and switch Secure Boot on again. The chip may keep one harmless key

## What I tried today 🔎

With the image we have, for this Mac's processor, started from a pretend USB drive beside a pretend internal disk:

- ✅ The internal disk was the same before and after, bit by bit
- ✅ **Fixed the same day:** the image first switched off its own USB drive after 8 seconds. Now it spares the drive it was started from, and only that one. `image/test.sh` tries everything twice, from inside and from USB beside somebody else's disk
- ⚠️ **The chip opens the encrypted place for any system started on that computer**, not only for ours (its list of conditions, `tpm2-pcrs`, is empty). A disk alone tells nothing. Whoever has the *whole* PC could read the computer's token, but the ward board stays sealed with the security keys. Fixed with Secure Boot, in step 4

## The version for PCs 📦

- ✅ **Built and started** on 27 December 2026. UTM imitated an Intel PC with a chip and a USB drive. The image made its encrypted place, took a pretend setup stick, and showed the Sanatorium of this Mac. The first page came after about a minute, because imitating is slow
- 🌫️ That does not show whether a real PC's graphics, network and chip work. Secure Boot was off, and the way out and the outage were tested with this Mac's version only
- 📍 The image is `.devenv/state/image/pc/pc.raw`, 2.8 GB. It is made for trying on this Mac (`trial.nix`): on a real PC it starts, but finds the Sanatorium only with the tunnel of step 3
- 🔁 Build it again: `dev/linux-helper/build.sh --print-out-paths --file image pc.trial`. Have 10 GB free. Packing alone takes a few minutes, everything from the start about 15
- 🧩 Translated by Rosetta, the packing tools do not work together. So `image/pc.nix` uses those of the helper's own kind of processor. The helper needs its 8 GB of memory for it

## The steps 🪜

| Step | What | ✅ Done when | Needs a yes for |
| --- | --- | --- | --- |
| 1 🛠️ Prepare ✅ | Let the image keep its own USB drive, and only that one. Test it beside a second disk, on every build. Build the version for PCs and start it once in UTM, which can imitate a PC, slowly | Done: all tests pass, and the PC version reaches the Sanatorium on this Mac | Given: 2.2 GB download |
| 2 🔌 First start | Write the USB drive, start the PC from it | Picture, keyboard, network and chip work, and the PC's own disk is untouched | The PC, and wiping the USB drive |
| 3 🔑 Key and outage | Connect it to the Sanatorium on the Mac, then pull the cable | **Ophelia opens the copy on it with the real key**, and tries to get out by hand | Opening the Sanatorium to the PC over the network |
| 4 🔒 Secure Boot | Sign the image with our own keys, and let the chip open the encrypted place for our system alone | Another system started on that PC cannot open it | Changing the PC's trusted keys |
| 5 💣 Inside the PC, only if wanted | Write the image to the PC's own disk | It starts without the USB drive | **Wiping everything on the PC** |

- 🙋 **Only Ophelia can do:** type the Mac's password when the USB drive is written, change the PC's settings at its start, plug in and touch the key
- 🧹 The helper has no room for both versions at once. Before the other one gets built: `nix-store --gc` inside it. The parts can be downloaded again (1.2 GB for this Mac's version, 2.2 GB for PCs)
- 🇩🇪 The PC gets the German keyboard, unless its keys say otherwise

## How the PC reaches the Mac 🌐

Today the Sanatorium answers on this Mac only, without encryption. For the PC:

- 🚇 A small encrypted tunnel. The Mac's end opens one door to the network, only while we try. The PC knows the tunnel's certificate and refuses any other
- 🏷️ The addresses stay as they are (`sanatorium.localhost`), as in the window. So logins, keys and the running Sanatorium need no change
- 🧵 Best with a cable straight from the Mac to the PC. At home on the same router works too, and then others at home can reach the login page
- 🏥 A hospital's real addresses and certificates come in phase 5. Chromium can be told to trust them by its rules

## Not known yet 🌫️

- Which PC. That is Ophelia's choice
- Whether every USB drive works. The test uses an ordinary one. Fast ones speak another language (UAS): its driver is in, but untried
- Whether a PC still starts well with our own Secure Boot keys. Some need the maker's keys as well

## Looked up 📚

- [Pause BitLocker before such changes](https://learn.microsoft.com/en-us/troubleshoot/windows-client/windows-security/suspend-bitlocker-protection-non-microsoft-updates) and [known problems with its recovery key](https://learn.microsoft.com/en-us/troubleshoot/windows-client/windows-security/bitlocker-recovery-known-issues)
- [What the chip can check before it opens something](https://man.archlinux.org/man/core/systemd/systemd-cryptenroll.1.en)
- [Chromium's rule for trusting our own certificates](https://chromium.googlesource.com/chromium/src/+/8ad702834af1f55d217f88f62833f122a2a61608)
