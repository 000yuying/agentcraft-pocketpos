// 需先啟動前後端，並提供已建立且尚未開班的帳號；使用真實後端，會留下已日結的班次。
import assert from 'node:assert/strict';
import { localConfig } from '../../scripts/local-config.mjs';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const { POS_TEST_ACCOUNT: account, POS_TEST_PASSWORD: password } = process.env;
if (!account || !password) throw new Error('請以環境變數提供 POS_TEST_ACCOUNT、POS_TEST_PASSWORD。');
const browser = await chromium.launch({ headless: true });
try {
  for (const [viewport, theme] of [[{ width: 1440, height: 1000 }, 'light'], [{ width: 390, height: 844 }, 'dark']]) {
    const mobile = viewport.width < 640;
    const context = await browser.newContext({ viewport });
    await context.addInitScript(value => localStorage.setItem('pocketpos-theme', value), theme);
    const page = await context.newPage(); page.setDefaultTimeout(8000);
    const errors = []; page.on('pageerror', error => errors.push(error.message));
    const nav = name => page.getByRole('navigation').getByRole('button', { name }).click();
    const region = page.getByRole('region', { name: '交班日結' });
    const shot = async name => { if (process.env.POS_SHOTS) await page.screenshot({ path: `${process.env.POS_SHOTS}/${name}-${viewport.width}-${theme}.png` }); };
    const row = label => region.locator('dt', { hasText: label }).locator('xpath=following-sibling::dd[1]').textContent();
    async function sell() {
      await nav('收銀');
      await page.getByRole('button', { name: /^紅茶/ }).click();
      if (mobile) await page.getByRole('button', { name: '查看帳單', exact: true }).click();
      await page.getByLabel('現金實收').fill('100');
      await page.getByRole('button', { name: /^收款/ }).click();
      await page.getByRole('status').filter({ hasText: '交易已儲存在此裝置' }).waitFor();
    }
    await page.goto(localConfig().appOrigin);
    if (!mobile) await page.getByText('改用帳號密碼登入', { exact: true }).click();
    await page.getByLabel('帳號', { exact: true }).fill(account);
    await page.getByLabel('密碼', { exact: true }).fill(password);
    await page.getByRole('button', { name: '登入', exact: true }).click();

    // 未開班：提示不計入日結，但不擋結帳。
    await page.getByText('尚未開班，現在結帳不會計入日結。').waitFor(); await shot('shift-none');
    await sell();
    await page.getByRole('button', { name: '去開班' }).click();
    const opening = region.getByLabel('開班零用金'), open = region.getByRole('button', { name: '開班', exact: true });
    await opening.fill('-5'); await region.getByText('請輸入 0 以上的整數金額。').waitFor(); assert.equal(await open.isDisabled(), true);
    await opening.fill('1000'); await shot('shift-open');
    // 開班送出後立刻切頁：完成前不能收款，完成後主畫面仍知道已開班。
    let release; const held = new Promise(done => { release = done; });
    await page.route('**/pos-shifts', async route => { await held; await route.continue(); });
    await open.click(); await nav('收銀');
    await page.getByRole('button', { name: /^紅茶/ }).click();
    if (mobile) await page.getByRole('button', { name: '查看帳單', exact: true }).click();
    await page.getByLabel('現金實收').fill('100'); await page.getByRole('button', { name: /^收款/ }).click();
    await page.getByText('正在開班或日結，完成後再收款。').waitFor();
    release(); await page.getByText('尚未開班，現在結帳不會計入日結。').waitFor({ state: 'hidden' });
    await page.getByRole('button', { name: '減少紅茶', exact: true }).click();
    if (mobile) await page.getByRole('button', { name: '關閉帳單' }).click();
    await nav('日結'); await region.getByRole('heading', { name: '對帳' }).waitFor();
    assert.equal(await row('應有現金'), '$1,000', '開班前的交易不計入');

    await sell(); await nav('日結');
    await page.waitForFunction(() => document.querySelector('.close-summary strong')?.textContent === '$35');
    assert.equal(await row('應有現金'), '$1,035');

    // 斷線的交易上傳前不能日結。
    await context.setOffline(true); await sell(); await nav('日結');
    await region.getByText('還有 1 筆交易待上傳').waitFor(); await shot('shift-blocked');
    assert.equal(await region.getByRole('button', { name: '請先處理上方事項' }).isDisabled(), true);
    await context.setOffline(false);
    await page.waitForFunction(() => document.querySelector('.close-summary strong')?.textContent === '$70');
    assert.equal(await row('應有現金'), '$1,070');

    // 有掛單也不能日結；取消後放行。
    await nav('收銀'); await page.getByRole('button', { name: /^紅茶/ }).click();
    if (mobile) await page.getByRole('button', { name: '查看帳單', exact: true }).click();
    await page.getByRole('button', { name: '掛單', exact: true }).click();
    await page.getByRole('status').filter({ hasText: '帳單已掛單' }).waitFor();
    if (mobile && await page.getByRole('button', { name: '關閉帳單' }).isVisible().catch(() => false)) await page.getByRole('button', { name: '關閉帳單' }).click();
    await nav('日結'); await region.getByText('還有 1 筆掛單未處理').waitFor();
    await region.getByRole('button', { name: '查看掛單' }).click();
    await page.getByRole('dialog').getByRole('button', { name: '取消掛單' }).click();
    await page.getByRole('dialog').getByRole('button', { name: /確認取消|確定取消/ }).click();
    await page.getByRole('button', { name: '關閉對話框' }).click();

    // 少 20 元：要選原因才能確認。
    for (const [face, count] of [[1000, 1], [50, 1]]) await region.getByLabel(`${face} 元數量`, { exact: true }).fill(String(count));
    assert.equal(await region.locator('.close-difference strong').textContent(), '-$20');
    await region.getByText('現金短少').waitFor();
    assert.equal(await region.getByRole('button', { name: '請先選擇差額原因' }).isDisabled(), true);
    await region.getByRole('button', { name: '找錯錢' }).click(); await shot('shift-count');
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);

    // 日結回應遺失且暫時查不到結果：先不收款；恢復後自動顯示日結結果，不必重按。
    let lose = true, blocked = true;
    await page.route('**/pos-shifts/current', async route => lose || !blocked ? route.continue() : route.abort('connectionreset'));
    await page.route('**/pos-shifts/*/close', async route => { if (!lose) return route.continue(); await route.fetch(); lose = false; return route.abort('connectionreset'); });
    await region.getByRole('button', { name: '確認日結' }).click();
    await region.getByText('連不上伺服器').waitFor();
    await nav('收銀'); await page.getByRole('button', { name: /^紅茶/ }).click();
    if (mobile) await page.getByRole('button', { name: '查看帳單', exact: true }).click();
    await page.getByLabel('現金實收').fill('100'); await page.getByRole('button', { name: /^收款/ }).click();
    await page.getByText('正在確認日結是否完成，確認後才能收款。').waitFor();
    await page.getByRole('button', { name: '減少紅茶', exact: true }).click();
    if (mobile) await page.getByRole('button', { name: '關閉帳單' }).click();
    blocked = false; await nav('日結');
    await region.getByRole('heading', { name: '已日結' }).waitFor(); await shot('shift-closed');
    assert.equal(await row('應有現金'), '$1,070'); assert.equal(await row('差額原因'), '找錯錢');
    const state = await page.evaluate(async () => (await fetch('/pos-shifts/current', { headers: { Accept: 'application/json' } })).json());
    assert.equal(state.shift, null);
    await region.getByRole('button', { name: '開新的班次' }).click(); await region.getByRole('heading', { name: '開班' }).waitFor();
    assert.deepEqual(errors, []);
    console.log(`PASS ${viewport.width}px ${theme}：開班、計入班次、斷線與掛單阻擋、差額原因、日結回應遺失`);
    await context.close();
  }
} finally { await browser.close(); }
