// Goes on as soon as the staff computer's own program answers.
setInterval(async () => {
  const there = await fetch('http://localhost:8182/state').then((it) => it.ok, () => false);
  if (there) location.replace('http://localhost:8182/start');
}, 1000);
setTimeout(() => { document.querySelector('#long').hidden = false; }, 20_000);
