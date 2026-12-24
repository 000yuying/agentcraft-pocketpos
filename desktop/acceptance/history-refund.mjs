// 需先啟動前後端，並提供收銀員與店長帳號；使用真實後端，會留下交易、退款與班次。
import assert from 'node:assert/strict';
import { localConfig } from '../../scripts/local-config.mjs';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const { POS_TEST_ACCOUNT: account, POS_TEST_OTHER_ACCOUNT: manager, POS_TEST_PASSWORD: password } = process.env;
if (!account || !manager || !password) throw new Error('請以環境變數提供 POS_TEST_ACCOUNT、POS_TEST_OTHER_ACCOUNT（店長）、POS_TEST_PASSWORD。');
const browser = await chromium.launch({ headless: true });
try {
  for (const [viewport, theme] of [[{ width: 1440, height: 1000 }, 'light'], [{ width: 390, height: 844 }, 'dark']]) {
    const mobile = viewport.width < 640;
    const context = await browser.newContext({ viewport });
    await context.addInitScript(value => localStorage.setItem('pocketpos-theme', value), theme);
    const page = await context.newPage(); page.setDefaultTimeout(8000);
    const errors = []; page.on('pageerror', error => errors.push(error.message));
    const nav = name => page.getByRole('navigation', { name: '主要導覽' }).getByRole('button', { name }).click();
    const shot = async name => { if (process.env.POS_SHOTS) await page.screenshot({ path: `${process.env.POS_SHOTS}/${name}-${viewport.width}-${theme}.png` }); };
    const current = () => page.evaluate(async () => (await (await fetch('/pos-shifts/current', { headers: { Accept: 'application/json' } })).json()).shift);
    await page.goto(localConfig().appOrigin);
    if (!mobile) await page.getByText('改用帳號密碼登入', { exact: true }).click();
    await page.getByLabel('帳號', { exact: true }).fill(account);
    await page.getByLabel('密碼', { exact: true }).fill(password);
    await page.getByRole('button', { name: '登入', exact: true }).click();
    await page.getByRole('button', { name: '登出並鎖定' }).waitFor();
    if (!await current()) {
      await nav('日結'); await page.getByLabel('開班零用金').fill('1000');
      await page.getByRole('button', { name: '開班', exact: true }).click(); await page.getByRole('heading', { name: '對帳' }).waitFor(); await nav('收銀');
    }
    const before = await current();
    for (const product of ['拿鐵', '紅茶']) await page.getByRole('button', { name: new RegExp(`^${product}`) }).click();
    if (mobile) await page.getByRole('button', { name: '查看帳單', exact: true }).click();
    await page.getByLabel('現金實收').fill('500');
    await page.getByRole('button', { name: /^收款/ }).click();
    await page.getByRole('status').filter({ hasText: '交易已儲存在此裝置' }).waitFor();

    // 查詢：剛上傳的交易出現在最上面，可用金額搜尋。
    await nav('交易紀錄');
    const list = page.getByRole('region', { name: '交易清單' }), detail = page.getByRole('region', { name: '交易明細' });
    await page.waitForFunction(() => document.querySelector('.history-row')?.textContent.includes('拿鐵、紅茶'));
    await list.getByLabel('搜尋交易').fill('99999'); await list.getByText('找不到符合的交易').waitFor();
    await list.getByLabel('搜尋交易').fill('$110');
    await page.waitForFunction(() => document.querySelectorAll('.history-row').length > 0);
    assert.ok((await list.locator('.history-amount').allTextContents()).every(text => text === '$110'));
    await shot('history');
    await list.locator('.history-row').first().click();
    await detail.getByText('現金 · 收 $500 找 $390').waitFor(); await shot('detail');
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth > innerWidth), false);

    // 退款：密碼錯誤不退；回應遺失後重送不重複。登入與退款每分鐘有次數上限，錯誤情境只在電腦版執行。
    await detail.getByRole('button', { name: '退款（需店長密碼）' }).click();
    const dialog = page.getByRole('dialog', { name: '退款' }), confirm = dialog.getByRole('button', { name: '確認退款 $110' });
    assert.equal(await confirm.isDisabled(), true);
    const approve = async secret => { await dialog.getByLabel('店長帳號').fill(manager); await dialog.getByLabel('店長密碼').fill(secret); await confirm.click(); };
    if (!mobile) {
      await approve('wrong-password'); await dialog.getByText('店長帳號或密碼不正確。').waitFor();
      assert.equal(await dialog.getByLabel('店長密碼').inputValue(), '', '密碼不留在畫面上');
      let lose = true;
      await page.route('**/refund', async route => { if (!lose) return route.continue(); lose = false; await route.fetch(); return route.abort('connectionreset'); });
      await approve(password); await dialog.getByText('不會重複退款').waitFor();
    }
    await dialog.getByLabel('店長密碼').fill(''); await shot('refund');
    await approve(password); await dialog.waitFor({ state: 'hidden' });
    await detail.getByText('已從班次的應有現金扣除').waitFor();
    assert.equal(await detail.getByRole('button', { name: '退款（需店長密碼）' }).count(), 0);
    if (mobile) await detail.getByRole('button', { name: '回清單' }).click();
    await list.getByRole('button', { name: '已退款', exact: true }).click();
    await page.waitForFunction(() => [...document.querySelectorAll('.history-tag')].length > 0 && [...document.querySelectorAll('.history-row .history-tag')].every(el => el.textContent === '已退款'));
    await shot('refunded');

    // 對帳：一賣一退，應有現金不變，退款另列。
    const after = await current();
    assert.equal(after.expected_cash, before.expected_cash); assert.equal(after.cash_refunds, before.cash_refunds + 110);
    await nav('日結'); await page.getByText('減：現金退款').waitFor();
    assert.equal(await page.locator('dt', { hasText: '減：現金退款' }).locator('xpath=following-sibling::dd[1]').textContent(), `$${after.cash_refunds}`);

    await context.setOffline(true); await nav('交易紀錄'); await page.getByText('恢復連線後才能查詢與退款').waitFor();
    await context.setOffline(false);
    assert.deepEqual(errors, []);
    console.log(`PASS ${viewport.width}px ${theme}：查詢、退款核准、重送、計入日結、離線提示`);
    await context.close();
  }
} finally { await browser.close(); }
