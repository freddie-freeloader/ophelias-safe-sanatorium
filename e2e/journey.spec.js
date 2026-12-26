// Phase 1 as people use it: one invented patient from admission to discharge, and the log shows every look.
const { test, expect, logIn } = require('./house');

test('from admission to discharge, and the log shows every look', async ({ browser }) => {
  const at = async (who, name) => {
    const page = await (await browser.newContext()).newPage();
    await logIn(page, who);
    await expect(page.getByRole('heading', { name: `Hello, ${name}` })).toBeVisible();
    return page;
  };
  const nell = await at('nell', 'Nell Nightlight');
  const nico = await at('nico', 'Nico Moonbeam');
  const fern = await at('fern', 'Fern Foxglove');

  // Nell admits Bea to Moonflower. First without a bed: the form keeps what was written.
  await nell.getByRole('link', { name: 'Wards', exact: true }).click();
  await nell.getByRole('link', { name: 'Someone arrives' }).click();
  await nell.getByLabel('Given name').fill('Bea');
  await nell.getByLabel('Family name').fill('Butercup');
  await nell.getByLabel('Born').fill('1980-05-04');
  await nell.getByRole('button', { name: 'Save' }).click();
  await expect(nell.getByRole('alert')).toContainText('Nothing is saved yet');
  await expect(nell.getByLabel('Given name')).toHaveValue('Bea');
  await nell.getByLabel('Bed').selectOption({ label: 'Moonflower, Bed 2' });
  await nell.getByRole('button', { name: 'Save' }).click();
  await expect(nell.getByRole('heading', { name: 'Bea Butercup' })).toBeVisible();
  const record = new URL(nell.url()).pathname;
  const number = `P-${record.split('/').pop()}`;

  // A typing mistake: corrected, and still there to see.
  await nell.getByRole('link', { name: 'Correct' }).click();
  await nell.getByLabel('Family name').fill('Buttercup');
  await nell.getByRole('button', { name: 'Save' }).click();
  await expect(nell.getByRole('heading', { name: 'Bea Buttercup' })).toBeVisible();
  await expect(nell.locator('del')).toHaveText('Butercup');

  // The board.
  await nell.getByRole('link', { name: 'Wards', exact: true }).click();
  await expect(nell.getByRole('listitem').filter({ hasText: 'Bed 2' })).toContainText('Bea Buttercup');
  await expect(nell.getByText('Starlight')).toHaveCount(0);

  // Nico works on the other ward: neither the board, nor searching, nor the address shows her.
  await nico.getByRole('link', { name: 'Wards', exact: true }).click();
  await expect(nico.getByRole('heading', { name: 'Starlight' })).toBeVisible();
  await expect(nico.getByText('Buttercup')).toHaveCount(0);
  await nico.getByRole('link', { name: 'Patients', exact: true }).click();
  await nico.getByRole('searchbox').fill('Buttercup');
  await nico.getByRole('button', { name: 'Find' }).click();
  await expect(nico.getByText('Nobody fits this.')).toBeVisible();
  expect(nico.url()).not.toContain('Buttercup');
  expect((await nico.goto(record)).status()).toBe(403);

  // An emergency.
  await nico.getByRole('link', { name: 'It is an emergency' }).click();
  await nico.getByLabel('Why is it needed?').fill('She fainted in our corridor');
  await nico.getByLabel('Patient’s number').fill(number);
  await nico.getByRole('button', { name: 'Open the record' }).click();
  await expect(nico.getByRole('heading', { name: 'Bea Buttercup' })).toBeVisible();
  await expect(nico.getByRole('status')).toContainText('Emergency access until');
  await expect(nico.getByRole('link', { name: 'Correct' })).toHaveCount(0);

  // Another bed, and home.
  await nell.getByRole('link', { name: 'Bea Buttercup' }).click();
  await nell.getByLabel('Bed').selectOption({ label: 'Moonflower, Bed 3' });
  await nell.getByRole('button', { name: 'Move' }).click();
  await expect(nell.locator('.happened').first()).toContainText('Moved to Moonflower, Bed 3');
  await nell.getByText('Discharge', { exact: true }).click();
  await nell.getByRole('button', { name: 'Yes, discharge' }).click();
  await expect(nell.getByRole('status')).toContainText('Discharged');
  await expect(nell.getByText('Buttercup')).toHaveCount(0);
  expect((await nell.goto(record)).status()).toBe(403);

  // The front desk finds her, and the log.
  await fern.getByRole('link', { name: 'Patients', exact: true }).first().click();
  await fern.getByRole('searchbox').fill(number);
  await fern.getByRole('button', { name: 'Find' }).click();
  await fern.getByRole('link', { name: 'Bea Buttercup' }).click();
  await fern.getByRole('link', { name: 'Who has looked at this record' }).click();
  const rows = async () =>
    (await fern.locator('tbody tr').allInnerTexts()).map((row) => row.replace(/\s+/g, ' ').replace(/^.*?\d\d:\d\d /, ''));
  // The newest first; her own look at the log too.
  expect(await rows()).toEqual([
    'Fern Foxglove Front desk Looked at this log Front desk',
    'Fern Foxglove Front desk Opened the record Front desk',
    'Nell Nightlight Nurse Opened the record Own ward',
    'Nell Nightlight Nurse Opened the record Own ward',
    'Nico Moonbeam Nurse Opened the record 🚨 Emergency',
    'Nico Moonbeam Nurse Asked for emergency access “She fainted in our corridor” 🚨 Emergency',
    'Nell Nightlight Nurse Opened the record Own ward',
    'Nell Nightlight Nurse Opened it to correct Own ward',
    'Nell Nightlight Nurse Opened the record Own ward',
  ]);
  await fern.getByRole('link', { name: 'Also show ward boards and lists' }).click();
  expect((await rows()).filter((row) => /ward board|in a list/.test(row))).toEqual([
    // The whole list, and then the search.
    'Fern Foxglove Front desk Saw them in a list Front desk',
    'Fern Foxglove Front desk Saw them in a list Front desk',
    'Nell Nightlight Nurse Saw them on the ward board Own ward',
  ]);
});
