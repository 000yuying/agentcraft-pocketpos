// 班次狀態過時或讀不到時的收款。需先啟動前後端，並提供尚未開班的帳號；使用真實後端。
import assert from 'node:assert/strict';
import { localConfig } from '../../scripts/local-config.mjs';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const { POS_TEST_ACCOUNT: account, POS_TEST_PASSWORD: password } = process.env;
if (!account || !password) throw new Error('請以環境變數提供 POS_TEST_ACCOUNT、POS_TEST_PASSWORD。');
const browser = await chromium.launch({ headless: true });
try {
  const context = await browser.newContext({ viewport: { width: 1440, height: 1000 } });
  const page = await context.newPage(); page.setDefaultTimeout(9000);
  const nav = name => page.getByRole('navigation').getByRole('button', { name }).click();
  const sell = async () => {
    await page.getByRole('button', { name: /^紅茶/ }).click();
    await page.getByLabel('現金實收').fill('100'); await page.getByRole('button', { name: /^收款/ }).click();
    await page.getByRole('status').filter({ hasText: '交易已儲存在此裝置' }).waitFor();
  };
  const sales = () => page.evaluate(async () => (await (await fetch('/pos-transactions', { headers: { Accept: 'application/json' } })).json()).data);
  await page.goto(localConfig().appOrigin);
  await page.getByText('改用帳號密碼登入', { exact: true }).click();
  await page.getByLabel('帳號', { exact: true }).fill(account); await page.getByLabel('密碼', { exact: true }).fill(password);
  await page.getByRole('button', { name: '登入', exact: true }).click();
  await nav('日結'); await page.getByLabel('開班零用金').fill('0'); await page.getByRole('button', { name: '開班', exact: true }).click();
  await page.getByRole('heading', { name: '對帳' }).waitFor(); await nav('收銀');

  // 班次在別處日結：第一筆被拒絕並明確顯示，之後改提示尚未開班，不會一直被拒絕。
  await page.evaluate(async () => {
    const headers = { Accept: 'application/json', 'Content-Type': 'application/json', 'X-XSRF-TOKEN': decodeURIComponent(document.cookie.match(/XSRF-TOKEN=([^;]+)/)[1]) };
    const { shift } = await (await fetch('/pos-shifts/current', { headers })).json();
    const response = await fetch(`/pos-shifts/${shift.id}/close`, { method: 'POST', headers, body: JSON.stringify({ counts: [], difference_reason: null }) });
    if (!response.ok) throw new Error(`日結失敗 ${response.status}`);
  });
  await sell(); await page.getByText('1 筆無法上傳，請到交易紀錄查看').waitFor();
  await page.getByText('尚未開班，現在結帳不會計入日結。').waitFor();
  await sell(); await page.waitForFunction(async () => (await (await fetch('/pos-transactions', { headers: { Accept: 'application/json' } })).json()).data.length === 1);
  assert.equal((await sales())[0].shift_id, null);
  console.log('PASS 班次在別處日結：只有第一筆被拒絕並顯示');

  // 讀不到班次：收銀台有提示，恢復後自動重讀。
  let fail = true;
  await page.route('**/pos-shifts/current', route => fail ? route.fulfill({ status: 503, json: {} }) : route.continue());
  await page.reload(); await page.getByText('無法確認班次，現在結帳可能不會計入日結').waitFor();
  fail = false; await page.getByText('尚未開班，現在結帳不會計入日結。').waitFor();
  console.log('PASS 讀不到班次：顯示提示並自動重試');
} finally { await browser.close(); }
