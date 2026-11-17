// Reuse one scratch WebView2 profile across a legacy launch and an updated app.
// See docs/validation/2026-11-18-update-cache.md for the legacy-cache fixture and launch settings.
import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import path from 'node:path';
import { createRequire } from 'node:module';
const require = createRequire(new URL('../../web/package.json', import.meta.url));
const { chromium } = require('playwright-core');
const [mode, version, outputFolder = 'desktop/target/windows-cache-evidence'] = process.argv.slice(2);
assert(['prime', 'stale', 'verify'].includes(mode), 'Choose prime, stale or verify.');
assert(version, 'Supply the expected app version.');
const endpoint = process.env.LILT_DESKTOP_CDP;
assert(endpoint && /^http:\/\/127\.0\.0\.1:\d+$/.test(endpoint), 'Set the scratch WebView2 debugging address.');
const browser = await chromium.connectOverCDP(endpoint);
try {
  const page = browser.contexts().flatMap(context => context.pages()).find(p => /^http:\/\/127\.0\.0\.1:\d+\//.test(p.url()));
  assert(page, 'The scratch app must have loaded its local server.');
  page.setDefaultTimeout(15000);
  const url = new URL(page.url());
  assert.notEqual(url.port, '7878', 'Never use the owner’s server.');
  const storage = await page.evaluate(() => fetch('/api/storage').then(r => r.json()));
  assert(/windows-cache/i.test(storage.data_path), 'Expected a named cache-test data folder.');
  await page.waitForFunction(version => window.__LILT_APP_UPDATE__?.current === version, version, { timeout: 30000 });
  await page.getByRole('button', { name: new RegExp(`What's new Lilt ${version.replaceAll('.', '\\.')}\\b`) }).waitFor();
  if (mode === 'prime') {
    assert.equal(url.search, '', 'The legacy app uses an unversioned entry page.');
    await page.evaluate(() => {
      localStorage.setItem('lilt.cache-regression', 'kept across update');
      localStorage.setItem('lilt.theme', 'dark');
    });
  } else {
    assert.equal(await page.evaluate(() => localStorage.getItem('lilt.cache-regression')), 'kept across update');
    assert.equal(await page.evaluate(() => localStorage.getItem('lilt.theme')), 'dark');
    if (mode === 'stale') {
      assert.equal(url.search, '');
      const fresh = await page.evaluate(() => fetch(`/index.html?probe=${Date.now()}`, { cache: 'no-store' }).then(r => r.text()));
      assert(fresh.includes('fresh-entry-probe'), 'The legacy server must have newer HTML while the window still shows the old app.');
    } else {
      assert.equal(url.searchParams.get('v'), version, 'Startup must bypass pages cached by older releases.');
      const cacheControl = await page.evaluate(() => fetch(location.href, { method: 'HEAD' }).then(r => r.headers.get('cache-control')));
      assert.equal(cacheControl, 'no-cache', 'Later loads must revalidate interface files.');
    }
  }
  const output = path.resolve(outputFolder);
  await fs.mkdir(output, { recursive: true });
  await page.screenshot({ path: path.join(output, `${mode}.png`) });
  await fs.writeFile(path.join(output, `${mode}.json`), JSON.stringify({ mode, version, url: page.url(), sameProfile: mode !== 'prime' }, null, 2));
  console.log(`PASS ${mode}: visible interface ${version}, scratch profile retained.`);
} finally {
  await browser.close();
}
