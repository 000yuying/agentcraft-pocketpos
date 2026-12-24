// 需先啟動前後端，並提供兩個已建立的帳號；使用真實後端與 IndexedDB。
import assert from 'node:assert/strict';
import { localConfig } from '../../scripts/local-config.mjs';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const { POS_TEST_ACCOUNT: cashier, POS_TEST_OTHER_ACCOUNT: other, POS_TEST_PASSWORD: password } = process.env;
if (!cashier || !other || !password) throw new Error('請以環境變數提供 POS_TEST_ACCOUNT、POS_TEST_OTHER_ACCOUNT、POS_TEST_PASSWORD。');
const browser = await chromium.launch({ headless: true });
const signIn = async (page, account) => {
  // 手機版預設就是帳號密碼登入。
  if (page.viewportSize().width >= 640) await page.getByText('改用帳號密碼登入', { exact: true }).click();
  await page.getByLabel('帳號', { exact: true }).fill(account);
  await page.getByLabel('密碼', { exact: true }).fill(password);
  await page.getByRole('button', { name: '登入', exact: true }).click();
  await page.getByRole('button', { name: '登出並鎖定' }).waitFor();
};
const nav = (page, name) => page.getByRole('navigation').getByRole('button', { name }).click();
async function sell(page, product) {
  await nav(page, '收銀');
  await page.getByRole('button', { name: new RegExp(`^${product}`) }).click();
  if (page.viewportSize().width < 640) await page.getByRole('button', { name: '查看帳單', exact: true }).click();
  await page.getByLabel('現金實收').fill('100');
  await page.getByRole('button', { name: /^收款/ }).click();
  await page.getByRole('status').filter({ hasText: '交易已儲存在此裝置' }).waitFor();
}
const badges = async page => { await nav(page, '交易紀錄'); await page.getByRole('button', { name: /^此裝置/ }).click(); await page.locator('.receipt').first().waitFor(); return page.locator('.receipt .local-badge').allTextContents(); };
const settled = (page, text, count) => page.waitForFunction(([t, n]) => [...document.querySelectorAll('.receipt .local-badge')].filter(el => el.textContent === t).length === n, [text, count]);
try {
  for (const [viewport, theme] of [[{ width: 1440, height: 1000 }, 'light'], [{ width: 390, height: 844 }, 'dark']]) {
    const context = await browser.newContext({ viewport });
    await context.addInitScript(value => localStorage.setItem('pocketpos-theme', value), theme);
    const page = await context.newPage(); page.setDefaultTimeout(8000);
    const errors = []; page.on('pageerror', error => errors.push(error.message));
    const posts = []; let lose = false;
    await page.route('**/pos-transactions', async route => {
      if (route.request().method() !== 'POST') return route.continue();
      posts.push(route.request().postDataJSON().receipt_id);
      if (!lose) return route.continue();
      lose = false; await route.fetch(); return route.abort('connectionreset'); // 後端已收下，但回應遺失
    });
    const server = () => page.evaluate(async () => (await fetch('/pos-transactions', { headers: { Accept: 'application/json' } })).json());
    await page.goto(localConfig().appOrigin); await signIn(page, cashier);
    const before = (await server()).total;

    await sell(page, '紅茶'); await badges(page); await settled(page, '已上傳', 1);
    assert.equal((await server()).total, before + 1, '連線時結帳後自動上傳');

    await context.setOffline(true);
    await sell(page, '拿鐵'); await sell(page, '烏龍茶');
    assert.deepEqual(await badges(page), ['待上傳', '待上傳', '已上傳']);
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);
    if (process.env.POS_SHOTS) await page.screenshot({ path: `${process.env.POS_SHOTS}/offline-${viewport.width}-${theme}.png` });
    lose = true; await context.setOffline(false);
    await page.locator('.upload-status').getByText('暫時連不上伺服器').waitFor();
    const retry = page.getByRole('button', { name: '立即補傳' });
    assert.ok((await retry.boundingBox()).height >= 44);
    await retry.click(); await settled(page, '已上傳', 3);
    const rows = await server();
    assert.equal(rows.total, before + 3, '回應遺失後重送不會多記一筆');
    assert.ok(posts.length > new Set(posts).size, '確實重送過同一筆');
    assert.ok(rows.data.slice(0, 2).every(row => Date.parse(row.sold_at) <= Date.parse(row.created_at)));
    if (process.env.POS_SHOTS) await page.screenshot({ path: `${process.env.POS_SHOTS}/uploaded-${viewport.width}-${theme}.png` });

    // 待上傳時登出：換人登入不會把交易記到自己名下，本人回來才補傳。
    // 登入每分鐘有次數上限，這段只在電腦版執行。
    if (viewport.width >= 640) {
      await page.route('**/pos-transactions', route => route.request().method() === 'POST' ? route.abort() : route.continue());
      await sell(page, '紅茶');
      await page.getByRole('button', { name: '登出並鎖定' }).click();
      await page.getByText('還有 1 筆交易待上傳').waitFor();
      await page.unroute('**/pos-transactions');
      await signIn(page, other); await badges(page);
      await page.locator('.upload-status').getByText('需由本人登入後補傳').waitFor();
      await page.getByRole('button', { name: '登出並鎖定' }).click();
      await signIn(page, cashier); await badges(page); await settled(page, '已上傳', 4);
      assert.equal((await server()).total, before + 4);
    }
    assert.deepEqual(errors, []);
    console.log(`PASS ${viewport.width}px ${theme}：連線上傳、斷線補傳、回應遺失重送${viewport.width >= 640 ? '、換人登入不誤記' : ''}`);
    await context.close();
  }
} finally { await browser.close(); }
