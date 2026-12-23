// 前置：啟動前端；測試登入以攔截提供，不代表後端整合驗證。
import assert from 'node:assert/strict';
import { localConfig } from '../../scripts/local-config.mjs';
const { chromium } = await import(process.env.PLAYWRIGHT_MODULE || 'playwright');
const browser = await chromium.launch({ headless: true });
try {
  for (const width of [390, 1440]) for (const theme of ['light', 'dark']) {
    const context = await browser.newContext({viewport:{width,height:900}});
    const page = await context.newPage();
    const errors = [];
    page.on('pageerror', error => errors.push(error.message));
    let shiftRequests = 0;
    await page.route('**/pos-shifts**', route => { shiftRequests++; return route.abort(); });
    await page.route('**/pos-session', route => route.fulfill({json:{user:{id:1,name:'測試收銀員',role:'cashier'}}}));
    await page.route('**/api/demo', route => route.fulfill({status:404,body:''}));
    await page.goto(localConfig().appOrigin);
    if(theme === 'dark') await page.getByRole('button',{name:'切換深色模式'}).click();
    await page.getByRole('button',{name:'日結',exact:true}).click();
    const region = page.getByRole('region',{name:'交班日結'});
    await region.getByText('尚未連接本班資料：',{exact:false}).waitFor();
    assert.equal(await region.getByRole('button',{name:'確認日結（尚未開放）'}).isDisabled(),true);
    // 零數量停用減號及非零啟用減號都須與輸入框、加號同高同上緣。
    async function checkAlignment() {
      for (const row of await region.locator('.denom-row').all()) {
        const boxes = await row.locator('.denom-controls > *').evaluateAll(nodes =>
          nodes.map(node => { const {top, height} = node.getBoundingClientRect(); return {top, height}; }));
        assert.equal(boxes.length, 3);
        for (const box of boxes) {
          assert.ok(Math.abs(box.top - boxes[0].top) < 1, JSON.stringify(boxes));
          assert.equal(box.height, 44);
        }
      }
    }
    await checkAlignment();
    if (width === 1440) {
      const lastRow = await region.locator('.denom-row').last().boundingBox();
      assert.ok(lastRow && lastRow.y + lastRow.height <= 900, '900px 高度須顯示七面額');
    }
    await page.getByLabel('1000 元數量',{exact:true}).fill('2');
    await page.getByRole('button',{name:'1000 元加一',exact:true}).click();
    assert.equal(await page.getByLabel('1000 元數量',{exact:true}).inputValue(),'3');
    await checkAlignment();
    assert.equal(await region.locator('dd').last().textContent(),'$3,000');
    await page.getByLabel('1 元數量',{exact:true}).fill('-1');
    await region.getByRole('alert').waitFor();
    assert.equal(await region.locator('dd').last().textContent(),'輸入有誤');
    await page.getByLabel('1 元數量',{exact:true}).fill('0');
    assert.equal(await region.getByRole('alert').count(),0);
    for(const button of await region.getByRole('button').all()){
      const box=await button.boundingBox();
      assert.ok(box && box.width>=44 && box.height>=44);
    }
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth > innerWidth),false);
    await region.getByRole('button',{name:'確認日結（尚未開放）'}).scrollIntoViewIfNeeded();
    assert.equal(shiftRequests,0);
    assert.deepEqual(errors,[]);
    await page.screenshot({path:`/tmp/POS-S019-${width}-${theme}.png`,fullPage:true});
    await page.getByRole('button',{name:'收銀',exact:true}).click();
    await page.getByRole('button',{name:'日結',exact:true}).click();
    assert.equal(await page.getByLabel('1000 元數量',{exact:true}).inputValue(),'0');
    await context.close();
  }
} finally { await browser.close(); }
