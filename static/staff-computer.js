// The staff computer's own pages: asking the security key, and locking again.

// Always the same. The key mixes it with a secret of its own, which never leaves it.
const salt = new TextEncoder().encode('sanatorium/emergency-copy/v1');
const text = (buffer) =>
  btoa(String.fromCharCode(...new Uint8Array(buffer))).replaceAll('+', '-').replaceAll('/', '_').replaceAll('=', '');
const bytes = (text) => Uint8Array.from(atob(text.replaceAll('-', '+').replaceAll('_', '/')), (it) => it.charCodeAt(0));
const random = (length) => crypto.getRandomValues(new Uint8Array(length));
const send = (path, body) =>
  fetch(path, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) });

const TOO_OLD = 'This security key cannot open copies. Please ask for a newer one.';

async function ask(credentials) {
  const answer = await navigator.credentials.get({
    publicKey: {
      challenge: random(32),
      rpId: 'localhost',
      userVerification: 'required',
      hints: ['security-key'],
      allowCredentials: credentials.map((id) => ({ type: 'public-key', id: bytes(id) })),
      extensions: { prf: { eval: { first: salt } } },
    },
  });
  const secret = answer.getClientExtensionResults().prf?.results?.first;
  if (!secret) throw new Error(TOO_OLD);
  return { credential: text(answer.rawId), secret: text(secret) };
}

async function add() {
  const made = await navigator.credentials.create({
    publicKey: {
      challenge: random(32),
      rp: { id: 'localhost', name: 'Sanatorium, emergency copy' },
      user: { id: random(16), name: 'Emergency copy', displayName: 'Emergency copy' },
      pubKeyCredParams: [{ type: 'public-key', alg: -7 }, { type: 'public-key', alg: -8 }, { type: 'public-key', alg: -257 }],
      attestation: 'none',
      hints: ['security-key'],
      authenticatorSelection: { residentKey: 'discouraged', userVerification: 'required' },
      extensions: { prf: {} },
    },
  });
  if (!made.getClientExtensionResults().prf?.enabled) throw new Error(TOO_OLD);
  return ask([text(made.rawId)]);
}

const notice = document.querySelector('[data-notice]');
function tell(error, otherwise) {
  notice.textContent = error.message === TOO_OLD ? TOO_OLD : otherwise;
  notice.hidden = false;
}
/** Runs `action` at a click, once at a time. Until here the button is off, so that no click is lost. */
function at(button, action, otherwise) {
  if (button) button.disabled = false;
  button?.addEventListener('click', async () => {
    notice.hidden = true;
    button.disabled = true;
    try {
      await action();
    } catch (error) {
      tell(error, otherwise);
    } finally {
      button.disabled = false;
    }
  });
}

// ---- Opening the copy ----

let open = false;
const unlock = document.querySelector('[data-unlock]');
at(
  unlock,
  async () => {
    const answer = await send('/open', await ask(unlock.dataset.unlock.split(' ')));
    const page = new DOMParser().parseFromString(await answer.text(), 'text/html');
    if (!answer.ok) throw new Error('refused');
    document.querySelector('main').replaceWith(page.querySelector('main'));
    open = true;
    const board = document.querySelector('main');
    board.querySelector('[data-lock]').addEventListener('click', lock);
    setTimeout(lock, Number(board.dataset.left) * 1000);
    for (const sign of ['pointerdown', 'pointermove', 'keydown', 'scroll']) addEventListener(sign, stay, { passive: true });
    stay();
  },
  'This did not open the copy. Is your key plugged in, is the PIN right, and is it your ward?',
);

/** The same page again, with nothing on it. The key's secret was never kept. */
function lock() {
  document.querySelector('main').replaceChildren();
  location.reload();
}
let quiet;
function stay() {
  clearTimeout(quiet);
  quiet = setTimeout(lock, 2 * 60 * 1000);
}
// Going back must not bring the board back.
addEventListener('pagehide', () => open && document.querySelector('main').replaceChildren());

// ---- Adding a key ----

const button = document.querySelector('[data-add]');
if (button) {
  const ticket = location.hash.slice(1);
  history.replaceState(null, '', location.pathname);
  at(
    button,
    async () => {
      const answer = await send('/key', { ticket, ...(await add()) });
      if (!answer.ok) throw new Error('refused');
      document.querySelector('[data-before]').hidden = true;
      document.querySelector('[data-after]').hidden = false;
    },
    'Your key was not added. Please begin again on “My key”.',
  );
}

// ---- Is the server there? ----

const state = document.querySelector('[data-state]')?.dataset.state;
if (state) {
  setInterval(async () => {
    const now = await fetch('/state').then((it) => it.text(), () => state);
    if (open) document.querySelector('[data-back]').hidden = !now.startsWith('answers');
    else if (now !== state && !unlock?.disabled) location.reload();
  }, 3000);
}
