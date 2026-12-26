// Logging out needs a header a plain form cannot send. Everything else works without this file.
for (const button of document.querySelectorAll('[data-logout]')) {
  button.addEventListener('click', async () => {
    const notice = document.querySelector('[data-notice]');
    notice.hidden = true;
    button.disabled = true;
    try {
      const answer = await fetch('/auth/logout', { method: 'POST', headers: { 'kernoid-csrf': '1' } });
      if (!answer.ok) throw new Error(`logout answered ${answer.status}`);
      const { next } = await answer.json();
      location.assign(next ?? '/goodbye');
    } catch {
      notice.hidden = false;
      button.disabled = false;
    }
  });
}

// A staff computer says so when it leads here (`#staff-computer=<port>`). There, a notice shows the way to the emergency
// copy when the server stops answering.
const arrived = location.hash.match(/^#staff-computer=(\d{2,5})$/);
if (arrived) {
  localStorage.setItem('staff-computer', arrived[1]);
  history.replaceState(null, '', location.pathname + location.search);
}
const port = localStorage.getItem('staff-computer');
const outage = document.querySelector('[data-outage]');
if (/^\d+$/.test(port ?? '') && outage) {
  outage.querySelector('a').href = `http://localhost:${port}/`;
  let missed = 0;
  setInterval(async () => {
    const answers = await fetch('/readyz', { cache: 'no-store', signal: AbortSignal.timeout(4000) }).then((it) => it.ok, () => false);
    missed = answers ? 0 : missed + 1;
    // Once may be a hiccup.
    outage.hidden = missed < 2;
  }, 5000);
}
