// 使用實際 IndexedDB；只攔截登入，不依賴後端或建立假掛單。
import assert from 'node:assert/strict';
import { localConfig } from '../../scripts/local-config.mjs';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({headless:true});
try {
  for (const theme of ['light','dark']) {
    const context=await browser.newContext({viewport:{width:1440,height:1000}});
    const page=await context.newPage();
    await page.route('**/pos-session',route=>route.fulfill({json:{user:{id:1,name:'測試收銀員',role:'cashier'}}}));
    await page.route('**/api/demo',route=>route.fulfill({status:404,body:''}));
    await page.goto(localConfig().appOrigin);
    if(theme==='dark') await page.getByRole('button',{name:'切換深色模式'}).click();
    const hold=page.getByRole('button',{name:'掛單',exact:true});
    await hold.waitFor();
    assert.equal(await hold.isDisabled(),true);
    await page.getByRole('button',{name:/^紅茶/}).click();
    // 真實資料庫無法開啟時，帳單必須保留。
    await page.evaluate(()=>{window.originalOpen=indexedDB.open.bind(indexedDB); indexedDB.open=()=>{throw new Error('測試儲存失敗');};});
    await hold.click();
    await page.getByRole('alert').filter({hasText:'測試儲存失敗'}).waitFor();
    assert.equal(await page.locator('.cart li').count(),1);
    await page.evaluate(()=>{indexedDB.open=window.originalOpen;});
    await hold.click();
    await page.getByRole('status').filter({hasText:'帳單已掛單'}).waitFor();
    assert.equal(await page.locator('.cart li').count(),0);
    await page.reload();
    await page.getByRole('button',{name:'掛單清單（1）'}).click();
    await page.getByRole('dialog').getByText('紅茶 × 1',{exact:true}).waitFor();
    await page.getByRole('button',{name:'關閉對話框'}).click();
    await page.getByRole('button',{name:/^紅茶/}).click();
    await page.getByRole('button',{name:'掛單清單（1）'}).click();
    await page.getByRole('button',{name:'取回繼續結帳'}).click();
    await page.getByRole('alert').filter({hasText:'目前帳單有商品'}).waitFor();
    assert.equal(await page.locator('dialog .receipt').count(),1);
    await page.getByRole('button',{name:'關閉對話框'}).click();
    await page.getByRole('button',{name:'減少紅茶',exact:true}).click();
    await page.getByRole('button',{name:'掛單清單（1）'}).click();
    await page.getByRole('button',{name:'取回繼續結帳'}).click();
    await page.getByRole('status').filter({hasText:'已取回掛單'}).waitFor();
    assert.equal(await page.locator('.cart li').count(),1);
    await page.getByLabel('現金實收',{exact:true}).fill('100');
    await page.getByRole('button',{name:/^收款/}).click();
    await page.getByRole('status').filter({hasText:'交易已儲存'}).waitFor();
    await page.getByRole('button',{name:/^紅茶/}).click(); await hold.click();
    await page.getByRole('button',{name:'掛單清單（1）'}).click();
    await page.getByRole('button',{name:'取消掛單',exact:true}).click();
    await page.getByRole('button',{name:'保留掛單',exact:true}).click();
    assert.equal(await page.locator('dialog .receipt').count(),1);
    await page.getByRole('button',{name:'取消掛單',exact:true}).click();
    await page.getByRole('button',{name:'確定取消掛單',exact:true}).click();
    await page.getByText('尚無掛單',{exact:true}).waitFor();
    await page.reload();
    await page.getByRole('button',{name:'掛單清單（0）'}).waitFor();
    await context.close();
  }
} finally { await browser.close(); }
