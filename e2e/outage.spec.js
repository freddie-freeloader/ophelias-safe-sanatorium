// Phase C: the server is switched off, and the ward can still read who lies where. The security keys are Chromium's
// virtual ones. After login.spec.js, by name; it needs nobody that one switched off.
const { execFileSync, spawn } = require('node:child_process');
const { existsSync, openSync, readFileSync } = require('node:fs');
const { test, expect, logIn, staff, state, administrator } = require('./house');

const COMPUTER = `http://localhost:${process.env.STAFF_COMPUTER_PORT}`;
const SERVER = `http://sanatorium.localhost:${process.env.SANATORIUM_PORT}`;
const kept = (file) => `${state}/staff-computer/kept/${file}`;

let restarted;
test.afterAll(async () => {
  if (!restarted) return;
  const ended = new Promise((done) => restarted.once('exit', done));
  restarted.kill();
  await ended;
});

/** A page with a security key of its own plugged in. */
async function withKey(browser) {
  const page = await (await browser.newContext()).newPage();
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('WebAuthn.enable');
  const { authenticatorId } = await cdp.send('WebAuthn.addVirtualAuthenticator', {
    options: {
      protocol: 'ctap2', ctap2Version: 'ctap2_1', transport: 'usb', hasResidentKey: false,
      hasUserVerification: true, isUserVerified: true, hasPrf: true, automaticPresenceSimulation: true,
    },
  });
  page.pinIsRight = (right) => cdp.send('WebAuthn.setUserVerified', { authenticatorId, isUserVerified: right });
  return page;
}

async function addKey(page) {
  await page.getByRole('link', { name: 'My key' }).click();
  await page.getByRole('button', { name: 'Add my key' }).click();
  await page.getByRole('link', { name: 'It is plugged in' }).click();
  // The ticket does not stay in the address.
  await expect(page).toHaveURL(`${COMPUTER}/add`);
  await page.getByRole('button', { name: 'Begin' }).click();
  await page.getByRole('link', { name: 'Back to the Sanatorium' }).click();
  await expect(page.getByRole('status')).toContainText('Your key is ready');
}

async function admit(page, given, bed) {
  await page.goto('/patients/new');
  await page.getByLabel('Given name').fill(given);
  await page.getByLabel('Family name').fill('Bluebell');
  await page.getByLabel('Born').fill('1990-01-02');
  await page.getByLabel('Bed').selectOption({ label: bed });
  await page.getByRole('button', { name: 'Save' }).click();
  await expect(page.getByRole('heading', { name: `${given} Bluebell` })).toBeVisible();
  return new URL(page.url()).pathname;
}

test('the server goes down, the ward board stays readable, and the look joins the log', async ({ browser }) => {
  test.setTimeout(60_000);
  const nell = await withKey(browser);
  const nico = await withKey(browser);
  await logIn(nell, 'nell');
  await logIn(nico, 'nico');
  await addKey(nell);
  await addKey(nico);
  const record = await admit(nell, 'Billie', 'Moonflower, Bed 1');
  await admit(nico, 'Stella', 'Starlight, Bed 1');

  // Dahlia is no longer a doctor: key and login end, though kernoid tells nobody.
  const dahlia = await withKey(browser);
  await logIn(dahlia, 'dahlia');
  await addKey(dahlia);
  const readers = () => JSON.parse(readFileSync(kept('copy.json'), 'utf8')).to.length;
  await expect.poll(readers).toBe(2);
  const admin = await administrator();
  const project = (await admin('GET', '/v1/projects')).items.find((it) => it.name === 'Sanatorium').id;
  const doctor = `/v1/projects/${project}/authorizations/doctor`;
  await admin('DELETE', `${doctor}/account/${staff.doctor}`);
  await expect.poll(readers, { timeout: 10_000 }).toBe(1);
  await dahlia.goto('/wards');
  await expect(dahlia.getByRole('heading', { name: 'Welcome', exact: true })).toBeVisible();
  // kernoid still knows Dahlia, but does not let them in without a role.
  await dahlia.getByRole('link', { name: 'Log in' }).click();
  await expect(dahlia.getByRole('alert')).toContainText('This account may not use Sanatorium');

  // A doctor again, through a group this time: a new key, and it stays.
  const group = (await admin('POST', '/v1/groups', { name: 'Night doctors' })).id;
  await admin('PUT', `/v1/groups/${group}/members/${staff.doctor}`);
  await admin('PUT', `${doctor}/group/${group}`);
  await dahlia.goto('/');
  await dahlia.getByRole('link', { name: 'Log in' }).click();
  await addKey(dahlia);
  await expect.poll(readers).toBe(2);
  await dahlia.waitForTimeout(3000);
  expect(readers()).toBe(2);

  // Then Dahlia leaves. Nobody is logged in as Dahlia then, so kernoid has nobody to tell.
  await dahlia.getByRole('button', { name: 'Log out' }).click();
  await expect(dahlia.getByRole('link', { name: 'Log in' })).toBeVisible();
  execFileSync('kernoid', ['--config', `${state}/kernoid.toml`, 'account', 'deactivate', staff.doctor]);
  await expect.poll(readers, { timeout: 10_000 }).toBe(1);

  // By way of the staff computer, the pages know where the emergency copy is.
  await nell.clock.install();
  await nell.goto(COMPUTER);
  await nell.getByRole('link', { name: 'Go on' }).click();
  await expect(nell).toHaveURL(`${SERVER}/`);
  const copyHasBillie = async () => {
    const { about } = JSON.parse(readFileSync(kept('copy.json'), 'utf8'));
    expect(about.made_at * 1000).toBeGreaterThan(admitted);
  };
  const admitted = Date.now();
  await expect(copyHasBillie).toPass({ timeout: 10_000 });

  // PostgreSQL, kernoid and the Sanatorium: all gone.
  process.kill(Number(process.env.SANATORIUM_STACK));
  await expect(async () => {
    await expect(fetch(`${SERVER}/readyz`)).rejects.toThrow();
    expect(existsSync(`${state}/pg/postmaster.pid`)).toBe(false);
  }).toPass({ timeout: 15_000 });

  // The page that is still open says so, and leads to the copy.
  await nell.getByRole('link', { name: 'Open the emergency copy' }).click({ timeout: 25_000 });
  await expect(nell.getByRole('heading', { name: 'The server does not answer' })).toBeVisible();

  await nell.getByRole('button', { name: 'Open with my key' }).click();
  await expect(nell.getByRole('heading', { name: 'Moonflower' })).toBeVisible();
  await expect(nell.getByRole('listitem').filter({ hasText: 'Bed 1' })).toContainText('Billie Bluebell');
  await expect(nell.getByText('Stella')).toHaveCount(0);
  await expect(nell.getByText('Opened by Nell Nightlight')).toBeVisible();

  // Locked again, and going back does not bring it back.
  await nell.getByRole('button', { name: 'Lock' }).click();
  await expect(nell.getByRole('heading', { name: 'The server does not answer' })).toBeVisible();
  await expect(nell.getByText('Billie')).toHaveCount(0);

  // And by itself, after two quiet minutes.
  await nell.getByRole('button', { name: 'Open with my key' }).click();
  await expect(nell.getByRole('heading', { name: 'Moonflower' })).toBeVisible();
  await nell.clock.fastForward('01:50');
  await expect(nell.getByRole('heading', { name: 'Moonflower' })).toBeVisible();
  await nell.clock.fastForward('00:15');
  await expect(nell.getByRole('heading', { name: 'The server does not answer' })).toBeVisible();
  await expect(nell.getByText('Billie')).toHaveCount(0);

  // Not without the PIN. After this, the key has locked itself, like a real one.
  await nell.pinIsRight(false);
  await nell.getByRole('button', { name: 'Open with my key' }).click();
  await expect(nell.getByRole('alert')).toContainText('did not open');
  await expect(nell.getByText('Billie')).toHaveCount(0);

  // Nico's key is of another ward.
  await nico.goto(COMPUTER);
  await nico.getByRole('button', { name: 'Open with my key' }).click();
  await expect(nico.getByRole('alert')).toContainText('did not open');
  await expect(nico.getByText('Billie')).toHaveCount(0);

  // Nor does Dahlia's open it any more.
  await dahlia.goto(COMPUTER);
  await dahlia.getByRole('button', { name: 'Open with my key' }).click();
  await expect(dahlia.getByRole('alert')).toContainText('did not open');
  await expect(dahlia.getByText('Billie')).toHaveCount(0);

  // What is on the disk names nobody.
  expect(readFileSync(kept('notes'), 'utf8').trim().split('\n')).toHaveLength(2);
  for (const file of ['copy.json', 'notes']) expect(readFileSync(kept(file), 'utf8')).not.toMatch(/Billie|Bluebell|1990|Nell/);

  // The server is back: the look joins the log, and the notes are gone.
  const log = openSync(`${state}/stack.log`, 'a');
  restarted = spawn('../dev/stack.sh', { stdio: ['ignore', log, log] });
  await expect(async () => expect((await fetch(`${SERVER}/readyz`)).ok).toBe(true)).toPass({ timeout: 30_000 });
  await expect(async () => expect(readFileSync(kept('notes'), 'utf8')).toBe('')).toPass({ timeout: 15_000 });
  await nell.getByRole('link', { name: 'Go on' }).click();
  await nell.goto(`${record}/looks`);
  const row = nell.getByRole('row').filter({ hasText: 'without the server' });
  await expect(row).toHaveCount(2);
  await expect(row.first()).toContainText('Nell Nightlight');
  await expect(row.first()).toContainText('on Moonflower desk');

  // The computer is lost: it deletes its copy, and gets no other.
  await nell.goto('/computers');
  await nell.getByText('It is lost', { exact: true }).click();
  await nell.getByRole('button', { name: 'Yes, report it lost' }).click();
  await expect(nell.getByRole('status')).toContainText('Reported lost');
  await expect(async () => expect(existsSync(kept('copy.json'))).toBe(false)).toPass({ timeout: 10_000 });
  await nell.goto(COMPUTER);
  await expect(nell.getByRole('button', { name: 'Open with my key' })).toHaveCount(0);
});
