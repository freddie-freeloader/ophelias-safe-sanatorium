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
