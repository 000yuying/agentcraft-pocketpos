const { chromium } = await import(
  process.env.PLAYWRIGHT_MODULE || "playwright"
);
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
const out = new URL("../test-results/local-checkout/", import.meta.url);
await mkdir(out, { recursive: true });
const browser = await chromium.launch({ headless: true });
const results = [];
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
