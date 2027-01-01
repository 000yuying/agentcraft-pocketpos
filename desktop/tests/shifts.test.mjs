import test from 'node:test';
import assert from 'node:assert/strict';
import { closeBlockers, countedDenominations, differenceNote, openingCash, salesTotal } from '../src/shifts.ts';
import { newUpload, uploadBody } from '../src/uploads.ts';
import { makeReceipt } from '../src/checkout.ts';

test('開班零用金只接受非負整數', () => {
  assert.equal(openingCash('0'), 0); assert.equal(openingCash(' 3000 '), 3000);
  for (const value of ['', '-1', '1.5', '1e3', 'abc', '99999999999999999999']) assert.equal(openingCash(value), null, value);
});
test('日結只送有數量的面額，營業額合計三種付款方式', () => {
  assert.deepEqual(countedDenominations(['1', '0', '2', '0', '0', '0', '5']), [{ denomination: 1000, quantity: 1 }, { denomination: 100, quantity: 2 }, { denomination: 1, quantity: 5 }]);
  assert.deepEqual(salesTotal({ sales: { cash: { count: 1, total: 35 }, card: { count: 2, total: 100 }, mobile: { count: 0, total: 0 } } }), { count: 3, total: 135 });
});
test('離線、待上傳或有掛單時都不能日結，且逐項說明', () => {
  assert.deepEqual(closeBlockers({ online: true, pending: 0, held: 0 }), []);
  assert.deepEqual(closeBlockers({ online: false, pending: 2, held: 1 }).map(row => row.key), ['offline', 'pending', 'held']);
  assert.deepEqual([-1, 0, 1].map(differenceNote), ['現金短少', '帳實相符', '現金多出']);
});
test('交易帶著結帳當時的班次上傳，未開班則不帶', () => {
  const receipt = makeReceipt([{ id: 'tea', name: '紅茶', price: 35, quantity: 1, category: '茶飲' }], 35, 'a', '2026-12-25T01:00:00.000Z');
  const user = { email: 'a', name: 'A' };
  assert.equal(uploadBody(receipt, newUpload(receipt, user, 7).shiftId).shift_id, 7);
  assert.equal('shift_id' in uploadBody(receipt, newUpload(receipt, user).shiftId), false);
});
