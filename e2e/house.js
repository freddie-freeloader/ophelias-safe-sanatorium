// What the browser tests share.
const { test, expect } = require('@playwright/test');
const { readFileSync } = require('node:fs');

const state = process.env.SANATORIUM_STATE;
const staff = JSON.parse(readFileSync(`${state}/staff.json`, 'utf8'));

async function logIn(page, who, password = staff.password) {
  await page.goto('/');
  await page.getByRole('link', { name: 'Log in' }).click();
  await page.locator('input[name=address]').fill(`${who}@sanatorium.example`);
  const secret = page.locator('input[name=password]');
  // kernoid may ask for the address first.
  if (!(await secret.isVisible())) await page.keyboard.press('Enter');
  await secret.fill(password);
  await page.keyboard.press('Enter');
}

module.exports = { test, expect, logIn, staff, state };
