// 驗證真實啟動流程中的錯誤頁；只攔截登入回應，不依賴後端。開發伺服器與正式建置預覽皆可執行。
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { localConfig } from '../../scripts/local-config.mjs';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({ headless: true });
const output = process.env.ERROR_SCREENSHOT_DIR || '/private/tmp/POS-S047-browser';
await mkdir(output, { recursive: true });
const origin = localConfig().appOrigin;
const user = { id: 1, name: '測試收銀員', role: 'cashier' };
const focused = locator => locator.evaluate(el => el === document.activeElement);

async function open(width, theme, path, mode) {
  const context = await browser.newContext({ viewport: { width, height: width === 390 ? 844 : 900 } });
  await context.addInitScript(value => { if (!localStorage.getItem('pocketpos-theme')) localStorage.setItem('pocketpos-theme', value); }, theme);
  const page = await context.newPage();
  const server = { mode, requests: 0, failures: [] };
  page.on('pageerror', error => server.failures.push(error.message));
  await page.route('**/api/demo', route => route.fulfill({ status: 404, body: '' }));
  await page.route('**/pos-session', async route => {
    server.requests++;
    if (server.mode === 'down') return route.abort('connectionrefused');
    if (server.mode === 'slow500') { await new Promise(done => setTimeout(done, 600)); return route.fulfill({ status: 500, body: '' }); }
    if (typeof server.mode === 'number') return route.fulfill({ status: server.mode, body: '' });
    return route.fulfill({ json: { user: server.mode === 'in' ? user : null } });
  });
  await page.goto(origin + path);
  return { context, page, server };
}
async function check(page, name, width, theme) {
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true, `${name} 水平溢出`);
  for (const button of await page.locator('button:visible').all()) {
    const box = await button.boundingBox();
    assert.ok(box.width >= 44 && box.height >= 44, `${name} 按鈕小於 44px`);
  }
  const title = page.locator('.error-page h1');
  if (await title.count()) assert.equal(await title.evaluate(el => getComputedStyle(el).outlineStyle), 'none', `${name} 標題不應有焦點框`);
  await page.screenshot({ path: `${output}/${name}-${width}-${theme}.png` });
}
const heading = (page, name) => page.getByRole('heading', { name, exact: true });
const titles = { 404: '找不到這個頁面', 500: '系統暫時出了點問題', 403: '你沒有這個頁面的存取權限' };
try {
  for (const width of [390, 1440]) for (const theme of ['light', 'dark']) {
    // 404：已登入與未登入各一次；返回首頁後分別到收銀台與登入頁。
    for (const mode of ['in', 'out']) {
      const { context, page, server } = await open(width, theme, '/products/latte-2025', mode);
      await heading(page, titles[404]).waitFor();
      assert.equal(server.requests, 0);
      assert.equal(await page.locator('html').getAttribute('data-theme'), theme);
      assert.equal(await focused(heading(page, titles[404])), true);
      assert.equal(await page.title(), `${titles[404]}｜PocketPOS`);
      await page.getByText('/products/latte-2025', { exact: true }).waitFor();
      if (mode === 'in') await check(page, '404', width, theme);
      await page.getByRole('button', { name: '回到首頁' }).press('Enter');
      if (mode === 'in') await page.locator('.topbar h1').waitFor();
      else { await page.locator('.pin-login').waitFor(); assert.equal(new URL(page.url()).pathname, '/login'); }
      await context.close();
    }
    // 500／503：重試中與失敗後焦點留在按鈕，成功後清除舊錯誤。
    for (const status of [500, 503]) {
      const { context, page, server } = await open(width, theme, '/', status);
      await heading(page, titles[500]).waitFor();
      assert.equal(await focused(heading(page, titles[500])), true);
      if (status === 500) await check(page, '500', width, theme);
      const retry = page.getByRole('button', { name: '重新整理' });
      server.mode = 'slow500';
      await retry.press('Enter');
      await page.getByText('正在重新連線…').waitFor();
      assert.equal(await focused(retry), true);
      assert.notEqual(await retry.evaluate(el => getComputedStyle(el).outlineStyle), 'none', '按鈕要保留焦點框');
      const before = server.requests;
      await retry.press('Enter');
      assert.equal(server.requests, before, '重試中不可重複送出');
      await page.getByText('重試後仍無法完成，請稍後再試。').waitFor();
      assert.equal(await focused(retry), true);
      server.mode = 'in';
      await retry.press('Enter');
      await page.getByRole('button', { name: '掛單清單（0）' }).waitFor();
      assert.equal(await page.locator('.error-page').count(), 0);
      assert.equal(await focused(page.locator('.topbar h1')), true);
      assert.doesNotMatch(await page.title(), /系統暫時/);
      await context.close();
    }
    { // 403：可重試，也可回登入頁。
      const { context, page } = await open(width, theme, '/', 403);
      await heading(page, titles[403]).waitFor();
      await check(page, '403', width, theme);
      await page.getByRole('button', { name: '回到登入頁' }).press('Enter');
      await page.locator('.pin-login').waitFor();
      assert.equal(await page.locator('.error-page').count(), 0);
      await context.close();
    }
    { // 重試中返回登入頁，較慢的 500 回來後不可換掉登入表單。
      const { context, page, server } = await open(width, theme, '/', 500);
      await heading(page, titles[500]).waitFor();
      server.mode = 'slow500';
      const late = page.waitForResponse('**/pos-session');
      await page.getByRole('button', { name: '重新整理' }).press('Enter');
      await page.getByRole('button', { name: '回到登入頁' }).press('Enter');
      await page.locator('.pin-login').waitFor();
      await late;
      await page.waitForTimeout(100);
      assert.equal(await page.locator('.error-page').count(), 0);
      assert.equal(await page.locator('.pin-login').count(), 1);
      await context.close();
    }
    { // 連不上：停在登入頁並可重新確認，不顯示 500。
      const { context, page, server } = await open(width, theme, '/', 'down');
      await page.getByRole('alert').filter({ hasText: '連不上伺服器' }).waitFor();
      assert.equal(await page.locator('.error-page').count(), 0);
      await check(page, 'unreachable', width, theme);
      const retry = page.getByRole('button', { name: '重新確認登入狀態' });
      await retry.press('Enter');
      // 提示原本就在畫面上，要等這次重試結束再繼續。
      while (server.requests < 2) await page.waitForTimeout(50);
      await page.locator('.session-retry:not([aria-disabled])').waitFor();
      assert.equal(await focused(retry), true);
      server.mode = 'out';
      await retry.press('Enter');
      await retry.waitFor({ state: 'detached' });
      assert.equal(await page.getByRole('alert').count(), 0);
      await context.close();
    }
    { // 401：登入失效，不需要重試按鈕。
      const { context, page } = await open(width, theme, '/', 401);
      await page.getByRole('alert').filter({ hasText: '登入已失效' }).waitFor();
      assert.equal(await page.getByRole('button', { name: '重新確認登入狀態' }).count(), 0);
      assert.equal(await page.locator('.error-page').count(), 0);
      await check(page, 'expired', width, theme);
      await context.close();
    }
    { // 收銀畫面開啟後斷線、後端出錯：帳單保留，仍可現金結帳。
      const { context, page, server } = await open(width, theme, '/', 'in');
      await page.getByRole('button', { name: '掛單清單（0）' }).waitFor();
      await page.getByRole('button', { name: /^紅茶/ }).click();
      server.mode = 500;
      await context.setOffline(true);
      await context.setOffline(false);
      await context.setOffline(true);
      if (width === 390) await page.getByRole('button', { name: '查看帳單', exact: true }).click();
      assert.equal(await page.locator('.cart li').count(), 1);
      await page.getByLabel('現金實收', { exact: true }).fill('100');
      await page.getByRole('button', { name: /^收款/ }).click();
      await page.getByRole('status').filter({ hasText: '交易已儲存' }).waitFor();
      assert.equal(await page.locator('.error-page').count(), 0);
      assert.equal(server.requests, 1);
      await context.close();
    }
    { // 維護頁沒有觸發來源，只能在開發預覽檢查版面。
      const { context, page } = await open(width, theme, '/__errors/maintenance', 'out');
      await page.locator('.error-page h1').waitFor();
      if (await heading(page, '系統維護中').count()) await check(page, 'maintenance', width, theme);
      await context.close();
    }
    { // 客顯網址不可被當成 404。
      const { context, page } = await open(width, theme, '/customer-display', 'out');
      await page.locator('h1').first().waitFor();
      assert.equal(await heading(page, titles[404]).count(), 0);
      await context.close();
    }
  }
} finally { await browser.close(); }
console.log('POS-S047 真實啟動流程、重試、返回與離線結帳在淺深及手機／電腦版檢查通過。');
