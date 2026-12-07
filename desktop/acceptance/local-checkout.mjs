const { chromium } = await import(
  process.env.PLAYWRIGHT_MODULE || "playwright"
);
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
const out = new URL("../test-results/local-checkout/", import.meta.url);
await mkdir(out, { recursive: true });
const browser = await chromium.launch({ headless: true });
const results = [];
if (!process.env.POS_TEST_ACCOUNT || !process.env.POS_TEST_PASSWORD) {
  throw new Error("請以環境變數提供已建立的測試店長 POS_TEST_ACCOUNT、POS_TEST_PASSWORD。");
}
async function signIn(page) {
  await page.getByLabel("帳號", { exact: true }).fill(process.env.POS_TEST_ACCOUNT);
  await page.getByLabel("密碼", { exact: true }).fill(process.env.POS_TEST_PASSWORD);
  await page.getByRole("button", { name: "登入", exact: true }).click();
  await page.getByRole("button", { name: "登出並鎖定" }).waitFor();
}
try {
  for (const [name, viewport] of [
    ["desktop", { width: 1440, height: 1000 }],
    ["mobile", { width: 390, height: 844 }],
  ]) {
    const context = await browser.newContext({ viewport });
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.goto("http://127.0.0.1:1423/");
    await signIn(page);
    await page.getByRole("button", { name: /示範紅茶/ }).click();
    await page.getByLabel("現金實收").fill("1");
    await page.getByRole("button", { name: "確認收款並儲存交易" }).click();
    await page.getByRole("alert").waitFor();
    assert.match(await page.getByRole("alert").textContent(), /足額/);
    assert.equal(await page.locator(".cart li").count(), 1);
    await page.getByLabel("現金實收").fill("100");
    await page.getByRole("button", { name: "確認收款並儲存交易" }).click();
    await page.getByRole("status").waitFor();
    assert.match(await page.getByRole("status").textContent(), /65/);
    assert.equal(await page.locator(".receipt").count(), 1);
    assert.equal(await page.locator(".cart li").count(), 0);
    await page.reload();
    await page.locator(".receipt").waitFor();
    assert.match(await page.locator(".receipt").textContent(), /示範紅茶 × 1/);
    await context.setOffline(true);
    await page.getByRole("button", { name: /示範三明治/ }).click();
    await page.getByLabel("現金實收").fill("100");
    await page.getByRole("button", { name: "確認收款並儲存交易" }).click();
    await page.getByRole("status").waitFor();
    assert.equal(await page.locator(".receipt").count(), 2);
    await context.setOffline(false);
    await page.reload();
    await page.locator(".receipt").first().waitFor();
    assert.equal(await page.locator(".receipt").count(), 2);
    assert.equal(
      await page.evaluate(
        () => document.documentElement.scrollWidth > innerWidth
      ),
      false
    );
    assert.deepEqual(errors, []);
    const duplicate = await page.evaluate(async () => {
      const { readReceipts, saveReceipt } = await import("/src/receipts.ts");
      const before = await readReceipts();
      let rejected = false;
      try {
        await saveReceipt(before[0]);
      } catch {
        rejected = true;
      }
      return {
        rejected,
        before: before.length,
        after: (await readReceipts()).length,
      };
    });
    assert.deepEqual(duplicate, { rejected: true, before: 2, after: 2 });
    const downloadWait = page.waitForEvent("download");
    await page.getByRole("button", { name: "下載交易備份" }).click();
    const download = await downloadWait;
    const path = await download.path();
    await page.getByLabel("還原交易備份").setInputFiles(path);
    await page.getByText("還原完成，新增 0 筆、略過 2 筆相同交易。").waitFor();
    const backupCheck = await page.evaluate(async () => {
      const { readReceipts, restoreReceipts } = await import("/src/receipts.ts");
      const rows = await readReceipts();
      let rejected = false;
      try { await restoreReceipts([{...rows[0], id:"new-backup-row"}, {...rows[0], paid:rows[0].paid+1, change:rows[0].change+1}]); }
      catch { rejected = true; }
      return { rejected, count:(await readReceipts()).length };
    });
    assert.deepEqual(backupCheck, { rejected:true, count:2 });
    const recovery = await browser.newContext({ viewport });
    const recoveryPage = await recovery.newPage();
    await recoveryPage.goto("http://127.0.0.1:1423/");
    await signIn(recoveryPage);
    await recoveryPage.getByLabel("還原交易備份").setInputFiles(path);
    await recoveryPage.getByText("還原完成，新增 2 筆、略過 0 筆相同交易。").waitFor();
    assert.equal(await recoveryPage.locator(".receipt").count(), 2);
    await recoveryPage.reload();
    await recoveryPage.locator(".receipt").first().waitFor();
    assert.equal(await recoveryPage.locator(".receipt").count(), 2);
    await recovery.close();
    await page.screenshot({
      path: new URL(`${name}.png`, out).pathname,
      fullPage: true,
    });
    results.push({
      name,
      viewport,
      passed: [
        "insufficient-cash-preserves-cart",
        "cash-checkout",
        "reload-restores-receipts",
        "offline-checkout",
        "duplicate-id-rejected-without-overwrite",
        "no-horizontal-overflow",
        "backup-download-idempotent-restore-conflict-rollback-fresh-browser-recovery",
      ],
      pageErrors: errors,
    });
    await context.close();
  }
  await writeFile(
    new URL("receipt.json", out),
    JSON.stringify({ checkedAt: new Date().toISOString(), results }, null, 2)
  );
  console.log(
    "2 desktop/mobile journeys passed: insufficient cash, persisted checkout, reload and offline checkout."
  );
} finally {
  await browser.close();
}
