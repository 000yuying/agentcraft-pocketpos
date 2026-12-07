import test from "node:test";
import assert from "node:assert/strict";
import { makeReceipt } from "../src/checkout.ts";
import { readBackup, writeBackup, receiptsToAdd } from "../src/backups.ts";
const receipt = makeReceipt([{id:"tea",name:"示範紅茶",price:35,quantity:1}],100,"receipt-1","2026-12-06T00:00:00Z");
test("備份可往返並保留本機未同步狀態", () => {
  assert.deepEqual(readBackup(writeBackup([receipt])), [receipt]);
  assert.deepEqual(receiptsToAdd([receipt], [receipt]), []);
});
test("拒絕損毀、偽造同步狀態與重複交易備份", () => {
  for (const text of ["{", "{}", writeBackup([receipt, receipt]), JSON.stringify({format:"pocketpos-receipts",version:1,receipts:[{...receipt,syncStatus:"synced"}]})]) assert.throws(() => readBackup(text));
});
test("同識別不同內容拒絕整批，保留來源不變", () => {
  const changed = {...receipt, paid:200, change:165};
  const existing = [receipt];
  assert.throws(() => receiptsToAdd(existing,[{...receipt,id:"new"},changed]), /衝突/);
  assert.deepEqual(existing,[receipt]);
});
