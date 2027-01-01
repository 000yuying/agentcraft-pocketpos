// 只攔截登入身分；清單使用真實 IndexedDB，不建立假交易或同步結果。
import assert from 'node:assert/strict';
import { mkdir } from 'node:fs/promises';
import { localConfig } from '../../scripts/local-config.mjs';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({ headless: true });
const output = process.env.POS_STATES_OUTPUT || '/private/tmp/pos-s048-browser';
await mkdir(output, { recursive: true });
try {
  for (const width of [390, 1440]) for (const theme of ['light', 'dark']) {
    const context = await browser.newContext({ viewport: { width, height: 1000 } });
    await context.addInitScript(({theme}) => {
      localStorage.setItem('pocketpos-theme', theme);
      window.savedOpen = indexedDB.open.bind(indexedDB);
      indexedDB.open = (...args) => {
        const request = window.savedOpen(...args);
        let delayed = false;
        request.addEventListener('success', event => {
          if (delayed) return;
          delayed = true; event.stopImmediatePropagation();
          setTimeout(() => request.dispatchEvent(new Event('success')), 800);
        });
        return request;
      };
    }, {theme});
    const page = await context.newPage();
    await page.route('**/pos-session', route => route.fulfill({json:{user:{id:1,name:'測試收銀員',role:'cashier'}}}));
    await page.route('**/api/demo', route => route.fulfill({status:404,body:''}));
    await page.goto(localConfig().appOrigin);
    // 先等初次登入載入結束，再驗證清單的獨立載入。
    await page.getByRole('button', {name:'掛單清單（0）'}).waitFor();
    await page.getByRole('button', {name:'交易紀錄',exact:true}).click(); await page.getByRole('button',{name:/^此裝置/}).click();
    await page.getByRole('heading', {name:'尚無交易',exact:true}).waitFor();
    await page.getByRole('button',{name:'掛單清單（0）'}).click();
    await page.getByRole('dialog').getByRole('heading',{name:'尚無掛單',exact:true}).waitFor();
    await page.getByRole('button',{name:'關閉對話框'}).click();
    await context.setOffline(true);
    await page.getByText('離線中 · 只能收現金',{exact:true}).waitFor();
    await context.setOffline(false);
    await page.getByText('瀏覽器已恢復連線',{exact:true}).waitFor();
    await page.getByRole('button',{name:'知道了',exact:true}).click();
    assert.equal(await page.locator('.topbar h1').evaluate(el=>el===document.activeElement),true);
    assert.equal(await page.locator('.network-banner').count(),0);
    await page.getByRole('button',{name:'收銀',exact:true}).click();
    await page.getByLabel('搜尋商品',{exact:true}).fill('不存在的商品');
    await page.getByRole('heading',{name:'找不到商品',exact:true}).waitFor();
    await page.getByRole('button',{name:'查看全部商品',exact:true}).click();
    assert.equal(await page.locator('.product').count(),20);
    assert.equal(await page.getByLabel('搜尋商品',{exact:true}).evaluate(el=>el===document.activeElement),true);
    // 模擬本機資料庫失敗，核對錯誤與重試，再用延遲的真實資料庫檢查骨架。
    await page.evaluate(()=>{ indexedDB.open=()=>{throw new Error('測試本機讀取失敗');}; });
    await page.getByRole('button',{name:'掛單清單（0）'}).click();
    await page.getByRole('dialog').getByRole('alert').filter({hasText:'測試本機讀取失敗'}).waitFor();
    // 曾讀到 0 筆、再讀失敗：不知道有沒有掛單，不可顯示空狀態。
    assert.equal(await page.getByRole('dialog').getByRole('heading',{name:'尚無掛單',exact:true}).count(),0);
    await page.getByRole('button',{name:'關閉對話框'}).click();
    // 重新載入後初次讀取，交易載入期間不顯示空狀態。
    await page.reload();
    await page.getByRole('button',{name:'交易紀錄',exact:true}).click(); await page.getByRole('button',{name:/^此裝置/}).click();
    await page.getByRole('status',{name:'正在讀取此裝置交易…',exact:true}).waitFor();
    assert.equal(await page.getByRole('heading',{name:'尚無交易',exact:true}).count(),0);
    await page.screenshot({path:`${output}/${width}-${theme}-loading.png`});
    await page.getByRole('heading',{name:'尚無交易',exact:true}).waitFor();
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth > innerWidth),false);
    const cta=page.getByRole('button',{name:'回收銀台開始第一筆',exact:true});
    const box=await cta.boundingBox(); assert.ok(box.height>=44);
    await page.screenshot({path:`${output}/${width}-${theme}-empty.png`});
    await context.close();
  }
} finally { await browser.close(); }
