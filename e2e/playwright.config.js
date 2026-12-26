// Started by dev/check-inside.sh, against a fresh Sanatorium with the internet blocked.
// Plain `require`: devenv's Playwright is found through NODE_PATH, which `import` ignores.
const { defineConfig } = require('@playwright/test');

module.exports = defineConfig({
  testDir: '.',
  workers: 1,
  timeout: 45_000,
  outputDir: `${process.env.SANATORIUM_STATE}/test-results`,
  use: { baseURL: `http://sanatorium.localhost:${process.env.SANATORIUM_PORT}` },
});
