import test from "node:test";
import assert from "node:assert/strict";
import { makeReceipt, totalOf, validateReceipt } from "../src/checkout.ts";
const line = { id: "tea", name: "示範紅茶", price: 35, quantity: 2 };
test("整數金額、找零與不可變交易快照", () => {
  const cart = [{ ...line }];
  const receipt = makeReceipt(cart, 100, "sale-1", "2026-12-06T10:00:00Z");
  cart[0].quantity = 99;
  assert.equal(receipt.total, 70);
  assert.equal(receipt.change, 30);
  assert.equal(receipt.lines[0].quantity, 2);
});
test("拒絕空購物車、重複商品與非法數量", () => {
  for (const rows of [
    [],
    [line, line],
    [{ ...line, quantity: 0 }],
    [{ ...line, quantity: 100 }],
    [{ ...line, quantity: 1.5 }],
  ])
    assert.throws(() => totalOf(rows));
});
test("拒絕不足、非整數與溢位實收", () => {
  for (const paid of [69, 70.5, NaN, Infinity, Number.MAX_SAFE_INTEGER + 1])
    assert.throws(() => makeReceipt([line], paid, "id", "2026-12-06"));
});
test("拒絕損壞或遭修改的既存交易", () => {
  const valid = makeReceipt([line], 100, "id", "2026-12-06");
  assert.deepEqual(validateReceipt(valid), valid);
  assert.throws(() => validateReceipt({ ...valid, total: 1 }));
  assert.throws(() => validateReceipt({ ...valid, change: 99 }));
  assert.throws(() => validateReceipt({ ...valid, syncStatus: "synced" }));
});
