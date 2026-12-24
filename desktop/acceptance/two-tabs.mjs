// 同一瀏覽器開兩個分頁：換人登入不記錯人、其他分頁留下的交易也會補傳。需先啟動前後端並提供兩個帳號。
import assert from 'node:assert/strict';
import { localConfig } from '../../scripts/local-config.mjs';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const { POS_TEST_ACCOUNT: cashier, POS_TEST_OTHER_ACCOUNT: other, POS_TEST_PASSWORD: password } = process.env;
if (!cashier || !other || !password) throw new Error('請以環境變數提供 POS_TEST_ACCOUNT、POS_TEST_OTHER_ACCOUNT、POS_TEST_PASSWORD。');
const browser = await chromium.launch({ headless: true });
const signIn = async (page, account) => {
  await page.getByText('改用帳號密碼登入', { exact: true }).click();
  await page.getByLabel('帳號', { exact: true }).fill(account);
  await page.getByLabel('密碼', { exact: true }).fill(password);
  await page.getByRole('button', { name: '登入', exact: true }).click();
  await page.getByRole('button', { name: '登出並鎖定' }).waitFor();
};
const signOut = page => page.getByRole('button', { name: '登出並鎖定' }).click();
async function sell(page, product) {
  await page.getByRole('button', { name: new RegExp(`^${product}`) }).click();
  await page.getByLabel('現金實收').fill('100');
  await page.getByRole('button', { name: /^收款/ }).click();
  await page.getByRole('status').filter({ hasText: '交易已儲存在此裝置' }).waitFor();
}
const server = page => page.evaluate(async () => (await (await fetch('/pos-transactions', { headers: { Accept: 'application/json' } })).json()).data);
const note = (page, text) => page.locator('.network-note').filter({ hasText: text }).waitFor();
try {
  const context = await browser.newContext({ viewport: { width: 1440, height: 1000 } });
  const open = async () => { const page = await context.newPage(); page.setDefaultTimeout(8000); await page.goto(localConfig().appOrigin); return page; };
  const first = await open(); await signIn(first, cashier);
  const second = await open(); await second.getByRole('button', { name: '登出並鎖定' }).waitFor();

  // 第二個分頁離線收款後就關閉，第一個分頁恢復連線後補傳。
  await context.setOffline(true); await sell(second, '烏龍茶'); await second.close();
  await context.setOffline(false); await note(first, '交易會自動上傳');
  await first.waitForFunction(async () => (await (await fetch('/pos-transactions', { headers: { Accept: 'application/json' } })).json()).data.length === 1);
  console.log('PASS 其他分頁留下的交易會補傳');

  // 第二個分頁換店長登入；第一個分頁畫面仍是收銀員。
  const third = await open(); await signOut(third); await signIn(third, other);
  await sell(first, '紅茶'); await note(first, '1 筆待上傳，請重新登入');
  assert.equal((await server(third)).length, 1, '沒有記到店長名下');
  await signOut(first); await signIn(first, cashier); await note(first, '交易會自動上傳');
  await first.waitForFunction(async () => (await (await fetch('/pos-transactions', { headers: { Accept: 'application/json' } })).json()).data.length === 2);
  const rows = await server(first);
  assert.equal(new Set(rows.map(row => row.cashier.id)).size, 1, '兩筆都是原收銀員');
  console.log('PASS 另一個分頁換人登入：交易保留，本人登入後才補傳');
} finally { await browser.close(); }
