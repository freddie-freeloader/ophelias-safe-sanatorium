// The trial's proof: run.sh runs it with the internet blocked. The security keys are Chromium's virtual ones.
const { test, expect } = require('@playwright/test');
const { spawn, execFileSync } = require('node:child_process');
const { cpSync, existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } = require('node:fs');

const program = process.env.TRIAL_PROGRAM;
const [SERVER, DEVICE] = [18190, 18191];
const run = (...args) => execFileSync(program, args, { encoding: 'utf8' });

let folder, running;

async function start(role, port, env = {}, where = folder) {
  const child = spawn(program, [role, where, String(port)], { env: { ...process.env, ...env }, stdio: 'inherit' });
  running.push(child);
  await expect(async () => expect((await fetch(`http://127.0.0.1:${port}/`)).ok).toBe(true)).toPass({ intervals: [20] });
  return { stop: () => new Promise((done) => { child.once('exit', done); child.kill(); }) };
}

/** A page with a security key of its own plugged in. */
async function withKey(browser) {
  const page = await (await browser.newContext()).newPage();
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('WebAuthn.enable');
  const { authenticatorId } = await cdp.send('WebAuthn.addVirtualAuthenticator', { options: {
    protocol: 'ctap2', ctap2Version: 'ctap2_1', transport: 'usb', hasResidentKey: false,
    hasUserVerification: true, isUserVerified: true, hasPrf: true, automaticPresenceSimulation: true,
  } });
  page.pinIsRight = (right) => cdp.send('WebAuthn.setUserVerified', { authenticatorId, isUserVerified: right });
  return page;
}

const registerKey = async (page, name, ward) => {
  await page.goto(`http://localhost:${SERVER}/`);
  expect(await page.evaluate(([name, ward]) => register(name, ward), [name, ward])).toBe(204);
};
const registerCode = async (name, ward, code) => {
  const body = JSON.stringify({ name, ward, code });
  const answer = await fetch(`http://127.0.0.1:${SERVER}/register`, { method: 'POST', headers: { 'content-type': 'application/json' }, body });
  expect(answer.status).toBe(204);
};
const openWithKey = async (page) => {
  await page.goto(`http://localhost:${DEVICE}/`);
  await page.getByRole('button').click();
};

test.beforeEach(() => { folder = mkdtempSync(`${process.env.TRIAL_FOLDER}/t`); running = []; });
test.afterEach(() => { running.forEach((child) => child.kill()); rmSync(folder, { recursive: true }); });

test('a security key opens the copy of the own ward while the server is gone, and the look is noted', async ({ browser }) => {
  const [nell, nico, stranger] = [await withKey(browser), await withKey(browser), await withKey(browser)];
  const server = await start('server', SERVER);
  await registerKey(nell, 'Nell', 'Moonflower');
  await registerKey(nico, 'Nico', 'Starlight');
  run('copy', folder, 'Moonflower', '60');
  await server.stop();
  // Only what a staff computer has: not even the server's files are left.
  rmSync(`${folder}/server`, { recursive: true });
  await expect(fetch(`http://127.0.0.1:${SERVER}/`)).rejects.toThrow();

  await start('device', DEVICE);
  await openWithKey(nell);
  const began = Date.now();
  await expect(nell.getByRole('heading', { name: 'Moonflower' })).toBeVisible();
  await expect(nell.getByText('Bed 1: Bea Buttercup')).toBeVisible();
  console.log(`   the board is there ${Date.now() - began} ms after the touch`);
  expect(readFileSync(`${folder}/device/looks`, 'utf8')).toMatch(/^\d+ Nell\n$/);

  // A nurse of another ward, and someone with any other key: the browser finds no key that fits.
  for (const page of [nico, stranger]) {
    await page.goto(`http://localhost:${DEVICE}/`);
    const { credentials } = await (await fetch(`http://127.0.0.1:${DEVICE}/ways`)).json();
    await expect(page.evaluate((ids) => secretOf(ids), credentials)).rejects.toThrow(/NotAllowed|timed out|not allowed/);
  }
});

test('a stolen staff computer says nothing about patients', async ({ browser }) => {
  const nell = await withKey(browser);
  await start('server', SERVER);
  await registerKey(nell, 'Nell', 'Moonflower');
  run('copy', folder, 'Moonflower', '60');
  const files = readdirSync(`${folder}/device`, { recursive: true });
  expect(files).toEqual(['copy.json']);
  const stolen = readFileSync(`${folder}/device/copy.json`, 'utf8');
  const { about, to, board } = JSON.parse(stolen);
  const seen = [stolen, ...[board, ...to.map((one) => one.sealed)].map((part) => Buffer.from(part, 'base64url').toString('latin1'))].join();
  for (const word of ['Bea', 'Buttercup', '1980', 'Thistle', 'Nell']) expect(seen).not.toContain(word);
  expect(about.ward).toBe('Moonflower');
  // The server keeps nothing that opens it: the public key and the credential's name.
  const [person] = JSON.parse(readFileSync(`${folder}/server/people.json`, 'utf8'));
  expect(Object.keys(person)).toEqual(['name', 'ward', 'way', 'receiving']);
  expect(Object.keys(person.way.key)).toEqual(['credential']);
});

test('a stolen security key is useless without its PIN', async ({ browser }) => {
  const nell = await withKey(browser);
  await start('server', SERVER);
  await registerKey(nell, 'Nell', 'Moonflower');
  run('copy', folder, 'Moonflower', '60');
  await start('device', DEVICE);
  await nell.goto(`http://localhost:${DEVICE}/`);
  const { credentials } = await (await fetch(`http://127.0.0.1:${DEVICE}/ways`)).json();
  const right = await nell.evaluate((ids) => secretOf(ids), credentials);
  await nell.pinIsRight(false);
  await expect(nell.evaluate((ids) => secretOf(ids), credentials)).rejects.toThrow();
  // Nor does the browser do without the PIN when a thief's page does not insist on it.
  await expect(nell.evaluate((ids) => secretOf(ids, 'discouraged'), credentials)).rejects.toThrow(/NotAllowed/);
  expect(existsSync(`${folder}/device/looks`)).toBe(false);
  expect(await nell.evaluate((secret) => open(secret), right)).toBe(200);
});

test('the copy ends by itself, and nobody can lengthen it', async ({ browser }) => {
  const nell = await withKey(browser);
  await start('server', SERVER);
  await registerKey(nell, 'Nell', 'Moonflower');
  run('copy', folder, 'Moonflower', '60');
  const path = `${folder}/device/copy.json`;
  const copy = JSON.parse(readFileSync(path, 'utf8'));
  cpSync(path, `${folder}/thief.json`);

  const longer = { ...copy, about: { ...copy.about, ends_at: copy.about.ends_at + 86400 } };
  writeFileSync(path, JSON.stringify(longer));
  let device = await start('device', DEVICE);
  await openWithKey(nell);
  await expect(nell.getByRole('alert')).toBeVisible();
  await device.stop();

  // Two hours later.
  cpSync(`${folder}/thief.json`, path);
  device = await start('device', DEVICE, { TRIAL_CLOCK_SHIFT: '7200' });
  expect(await (await fetch(`http://127.0.0.1:${DEVICE}/ways`)).json()).toEqual({ credentials: [], names: [] });
  expect(existsSync(path)).toBe(false);
  await device.stop();

  // What this cannot do: whoever kept the file, turns the clock back and has the key with its PIN still opens it.
  cpSync(`${folder}/thief.json`, path);
  await start('device', DEVICE);
  await openWithKey(nell);
  await expect(nell.getByText('Bea Buttercup')).toBeVisible();
});

test('someone who is taken off the ward cannot open the next copy', async ({ browser }) => {
  const [nell, dahlia] = [await withKey(browser), await withKey(browser)];
  await start('server', SERVER);
  await registerKey(nell, 'Nell', 'Moonflower');
  await registerKey(dahlia, 'Dahlia', 'Moonflower');
  const path = `${folder}/server/people.json`;
  const ids = JSON.parse(readFileSync(path, 'utf8')).map((person) => person.way.key.credential);
  writeFileSync(path, JSON.stringify(JSON.parse(readFileSync(path, 'utf8')).filter((person) => person.name !== 'Nell')));
  run('copy', folder, 'Moonflower', '60');
  await start('device', DEVICE);
  await nell.goto(`http://localhost:${DEVICE}/`);
  const secret = await nell.evaluate((ids) => secretOf(ids), ids);
  expect(await nell.evaluate((secret) => open(secret), secret)).toBe(403);
  await openWithKey(dahlia);
  await expect(dahlia.getByText('Opened by Dahlia')).toBeVisible();
});

test('a look that cannot be noted shows nothing', async ({ browser }) => {
  const nell = await withKey(browser);
  await start('server', SERVER);
  await registerKey(nell, 'Nell', 'Moonflower');
  run('copy', folder, 'Moonflower', '60');
  // A folder where the notes should be.
  cpSync(`${folder}/server`, `${folder}/device/looks`, { recursive: true });
  await start('device', DEVICE);
  await openWithKey(nell);
  await expect(nell.getByRole('alert')).toBeVisible();
  await expect(nell.getByText('Buttercup')).toHaveCount(0);
});

test('the rival: a code works too, but a thief with the disk guesses a short one', async () => {
  await start('server', SERVER);
  await registerCode('Nell', 'Moonflower', '42');
  await registerCode('Dahlia', 'Moonflower', 'lantern-otter-violet-spoon');
  run('copy', folder, 'Moonflower', '60');
  await start('device', DEVICE);
  const open = async (name, code) =>
    (await fetch(`http://127.0.0.1:${DEVICE}/open`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ name, code }) })).status;
  expect(await open('Nell', '42')).toBe(200);
  expect(await open('Nell', '43')).toBe(403);
  expect(await open('Dahlia', '42')).toBe(403);
  expect(await open('Dahlia', 'lantern-otter-violet-spoon')).toBe(200);
  // One processor core, 5 seconds for each.
  const [nell, dahlia] = run('guess', folder).trim().split('\n').map((line) => JSON.parse(line));
  console.log('   guessing:', nell, dahlia);
  expect(nell.found).toBe('42');
  expect(dahlia.found).toBe(null);
});
