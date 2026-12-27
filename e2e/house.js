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

/** kernoid's API as its administrator: `await admin('GET', '/v1/projects')`. */
async function administrator() {
  const base = `http://login.sanatorium.localhost:${process.env.KERNOID_PORT}`;
  const json = { 'content-type': 'application/json' };
  const body = JSON.stringify({ address: 'ada@sanatorium.example', password: staff.password });
  const login = await (await fetch(`${base}/v1/sessions`, { method: 'POST', headers: json, body })).json();
  return async (method, path, sent) => {
    const headers = { authorization: `Bearer ${login.token}`, 'kernoid-tenant': login.account.tenant, ...(sent && json) };
    const answer = await fetch(base + path, { method, headers, body: sent && JSON.stringify(sent) });
    expect(answer.ok, `${method} ${path}: ${answer.status}`).toBe(true);
    const text = await answer.text();
    return text && JSON.parse(text);
  };
}

module.exports = { test, expect, logIn, staff, state, administrator };
