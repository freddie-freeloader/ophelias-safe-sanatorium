# Trial: how do staff log in while the server is down? 🕯️

26 December 2026, for phase C. A throwaway program: nothing here is part of the Sanatorium.

## The answer 🌷

- **A security key works**: a small USB key for each person, with a PIN and a touch. No server, no internet
- **A short PIN alone does not**: a thief with the tablet's disk guesses it
- **Four random words work too**, but they are hard to remember for something so rare. Good as a spare in a sealed envelope
- **Ophelia chose security keys only** (26 December 2026). It is built now: `src/emergency_copy.rs`

## How the security key does it 🔑

1. While all is well: the key gives a secret that only this key can make, after PIN and touch (WebAuthn's PRF extension). A key pair is made from it, and the server keeps **only the public half**
2. The server seals each ward board copy to the people of that ward
3. The server is down: PIN, touch, the same secret again, and the copy opens

- 🌱 Nothing secret is stored: not on the server, not on the tablet
- 🧩 All of it is kernoid's own kit (`kernoid-crypt`), nothing invented here

## What was attacked 🦹

Run it with the internet blocked (macOS, about 12 seconds): `devenv shell -- trials/offline-login/run.sh`

| Attack | Result |
| --- | --- |
| Server gone, right key and PIN | ✅ Opens, 41 to 48 ms after the touch |
| Nurse of another ward, or a stranger's key | 🛡️ Does not open |
| Stolen tablet | 🛡️ No names or birth dates in its files. The ward's name and the times can be read |
| Stolen security key without the PIN | 🛡️ The browser refuses |
| Copy too old | 🛡️ Deleted by itself |
| End time changed by hand | 🛡️ Does not open |
| Taken off the ward | 🛡️ Cannot open the next copy |
| Look cannot be noted | 🛡️ Nothing is shown |
| Short code, stolen disk | ❌ Guessed |

Guessing took about 70 ms a try on one core of an M4. Calculated from that, for all codes:

| Code | One core | A thousand cores |
| --- | --- | --- |
| 4 digits | 12 minutes | under 1 second |
| 6 digits | 19 hours | about 1 minute |
| 8 digits | 81 days | 2 hours |
| 4 random words (list of 7776) | 8 million years | 8000 years |

## What it cannot do ⚠️

- Whoever **kept a copy**, turns the clock back **and** has a key of that ward with its PIN can still open the old copy
- Someone taken off the ward can open the last copy until it ends. So copies should end soon

## Not tried yet 🌙

- **A real security key.** These were Chromium's virtual ones. The standard says that without the PIN a key gives a different secret, and that it locks after 8 wrong PINs at most ([CTAP 2.1](https://fidoalliance.org/specs/fido-v2.1-ps-20210615/fido-client-to-authenticator-protocol-v2.1-ps-errata-20220621.html))
  - Since then, on 27 December 2026, one real key opened the real emergency copy (see `plan/HANDOFF.md`). Wrong PINs were not tried on it
- **Real tablets and NixOS.** On Linux the key has to be plugged in: Chrome there [takes USB keys, not NFC](https://developers.yubico.com/WebAuthn/WebAuthn_Browser_Support/). So tablets need a USB port
- **A short PIN held by the tablet's security chip** (TPM), which could slow guessing down. It depends on each tablet's chip
- **Phones as keys** are out: up to CTAP 2.2 they [need a server on the internet](https://www.corbado.com/blog/proximity-exchange-protocol-pxp)

## For the real thing 🛠️

- Register the emergency key on its own. kernoid's passkeys (0.10) do not ask for the PRF extension, and they belong to kernoid's address. The same physical key can hold both, so it could also be the everyday login, which kernoid takes already
- Here the pages use the address `localhost`, so that staff computers need no certificate
- Notes about looks have to be sealed too, and to join the read log later. Here they are plain text
- What if a key is lost or forgotten? A colleague opens the board, or the envelope with four words
