// 客顯與收銀台的實際瀏覽器同步驗收。只攔截登入，使用真實 BroadcastChannel 與 IndexedDB。
// 執行前先啟動前端：APP_PORT=5491 npm run dev -- --host 127.0.0.1
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { localConfig } from '../../scripts/local-config.mjs';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const shots = new URL('../../docs/images/POS-S049/', import.meta.url);
await mkdir(shots, { recursive: true });
const origin = localConfig().appOrigin;
const browser = await chromium.launch({ headless: true, channel: process.env.PLAYWRIGHT_CHANNEL || undefined });
try {
  for (const theme of ['light', 'dark']) {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
    await context.addInitScript(value => { try { localStorage.setItem('pocketpos-theme', value); } catch { /* about:blank 無儲存空間。 */ } }, theme);
    await context.route('**/pos-session', route => route.fulfill({ json: { user: { id: 1, name: '測試收銀員', role: 'manager' } } }));
    await context.route('**/api/demo', route => route.fulfill({ status: 404, body: '' }));
    const errors = [];
    context.on('page', page => page.on('pageerror', error => errors.push(error.message)));
    // 副螢幕先開。
    const display = await context.newPage();
    await display.goto(`${origin}/customer-display`);
    const see = text => display.getByText(text, { exact: true }).first().waitFor();
    const shot = async name => {
      await display.screenshot({ path: new URL(`${name}-${theme}.png`, shots).pathname });
      await display.setViewportSize({ width: 390, height: 844 });
      assert.equal(await display.evaluate(() => document.documentElement.scrollWidth > innerWidth), false, `${name} 手機版橫向溢出`);
      await display.screenshot({ path: new URL(`${name}-mobile-${theme}.png`, shots).pathname });
      await display.setViewportSize({ width: 1440, height: 900 });
    };
    const clean = async () => {
      assert.equal(await display.locator('button, a, input, select, textarea').count(), 0);
      assert.doesNotMatch(await display.locator('#app').innerText(), /測試收銀員|店長|收銀員|備份|交易紀錄|交易編號/);
    };
    await see('等待收銀台連線');

    const cashier = await context.newPage();
    await cashier.goto(origin);
    await cashier.getByRole('button', { name: /^紅茶/ }).waitFor();
    await see('今天想喝點什麼？');
    await shot('idle');
    for (const name of [/^拿鐵/, /^美式咖啡/, /^美式咖啡/, /^奶油可頌/]) await cashier.getByRole('button', { name }).click();
    await see('共 4 件 · 請確認品項與數量');
    assert.equal(await display.locator('.cd-total b').innerText(), '$270');
    assert.equal(await display.locator('li.is-fresh').innerText().then(text => text.includes('奶油可頌')), true);
    await clean(); await shot('order');

    // 重新整理與後開的副螢幕。
    await display.reload();
    await see('共 4 件 · 請確認品項與數量');
    const late = await context.newPage();
    await late.goto(`${origin}/customer-display`);
    await late.getByText('共 4 件 · 請確認品項與數量', { exact: true }).waitFor();
    await late.close();

    await cashier.getByLabel('現金實收', { exact: true }).fill('200');
    await see('還差'); await shot('pay-short');
    await cashier.getByLabel('現金實收', { exact: true }).fill('500');
    await see('找零'); await clean(); await shot('pay');
    await cashier.getByRole('button', { name: /^收款/ }).click();
    await see('付款完成，謝謝光臨');
    assert.equal(await display.locator('.cd-change b').innerText(), '$230');
    await clean(); await shot('done');
    await display.getByRole('heading', { name: '今天想喝點什麼？' }).waitFor({ timeout: 20000 });

    // 清空購物車。
    await cashier.getByRole('button', { name: /^紅茶/ }).click();
    await see('共 1 件 · 請確認品項與數量');
    await cashier.getByRole('button', { name: '減少紅茶', exact: true }).click();
    await see('今天想喝點什麼？');
    // 收銀台重新整理、登出、關閉。
    await cashier.getByRole('button', { name: /^紅茶/ }).click();
    await see('您的訂單');
    await cashier.reload();
    await see('今天想喝點什麼？');
    await cashier.getByRole('button', { name: /^紅茶/ }).click();
    await see('您的訂單');
    await cashier.getByRole('button', { name: '登出並鎖定' }).click();
    await see('今天想喝點什麼？');
    await cashier.goto(origin);
    await cashier.getByRole('button', { name: /^紅茶/ }).click();
    await see('您的訂單');
    await cashier.close({ runBeforeUnload: true });
    await see('等待收銀台連線');
    assert.equal(await display.locator('li').count(), 0);
    // 收銀台當掉（未送出離線通知）時，逾時清空。
    const second = await context.newPage();
    await second.goto(origin);
    await second.getByRole('button', { name: /^紅茶/ }).click();
    await see('您的訂單');
    await second.close();
    await see('等待收銀台連線');
    assert.deepEqual(errors, []);
    await context.close();
    console.log(`${theme}：客顯同步驗收通過`);
  }
} finally { await browser.close(); }
