const { execFileSync } = require('node:child_process');
const { test, expect, logIn, staff, state } = require('./house');

for (const [who, name, role] of [
  ['nell', 'Nell Nightlight', 'Nurse'],
  ['dahlia', 'Dahlia Dewdrop', 'Doctor'],
  ['fern', 'Fern Foxglove', 'Front desk'],
]) {
  test(`${role}: logs in, is known by role, and logs out`, async ({ page }) => {
    await logIn(page, who);
    await expect(page.getByRole('heading', { name: `Hello, ${name}` })).toBeVisible();
    await expect(page.locator('.role')).toHaveText(role);

    await page.getByRole('button', { name: 'Log out' }).click();
    await expect(page.getByRole('heading', { name: 'Goodbye' })).toBeVisible();
    await page.goto('/');
    await expect(page.getByRole('heading', { name: 'Welcome', exact: true })).toBeVisible();
  });
}

test('someone without a role does not come in', async ({ page }) => {
  await logIn(page, 'vera');
  // kernoid refuses, before the Sanatorium is asked.
  await expect(page.getByRole('alert')).toContainText('may not use');
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Welcome', exact: true })).toBeVisible();
});

test('a wrong password does not come in', async ({ page }) => {
  await logIn(page, 'nell', 'not-the-password');
  await expect(page.getByRole('alert')).toBeVisible();
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Welcome', exact: true })).toBeVisible();
});

test('the hospital has operations to come, and no waiting room', async ({ page }) => {
  await logIn(page, 'nell');
  await page.getByRole('link', { name: 'Operations' }).click();
  await expect(page.getByText('This part is not built yet.')).toBeVisible();
  expect((await page.goto('/waiting-room')).status()).toBe(404);
});

// Last of all (the files run by name), because it takes the account away.
test('an account that is switched off is out within seconds', async ({ page }) => {
  await logIn(page, 'fern');
  await expect(page.getByRole('heading', { name: 'Hello, Fern Foxglove' })).toBeVisible();
  execFileSync('kernoid', ['--config', `${state}/kernoid.toml`, 'account', 'deactivate', staff.front_desk]);
  await expect(async () => {
    await page.goto('/');
    await expect(page.getByRole('heading', { name: 'Welcome', exact: true })).toBeVisible({ timeout: 500 });
  }).toPass({ timeout: 30_000 });
});
