import test from 'node:test';
import assert from 'node:assert/strict';
import { makeReceipt } from '../src/checkout.ts';
import { SessionError } from '../src/session.ts';
import { newUpload, uploadLabel, uploadPending, uploadSummary } from '../src/uploads.ts';

const user = { email: 'cashier@test.com', name: '收銀員' };
const sale = (id, hour) => makeReceipt([{ id: 'tea', name: '紅茶', price: 35, quantity: 2, category: '茶飲' }], 100, id, `2026-12-25T0${hour}:00:00.000Z`);
function setup(replies, extra = {}) {
  const receipts = [sale('b', 2), sale('a', 1), sale('c', 3)];
  const uploads = receipts.map(row => newUpload(row, user));
  const sent = [], saved = [];
  const run = () => uploadPending({
    account: user.email, receipts, uploads, active: () => true,
    send: async body => { sent.push(body); const reply = replies.shift(); if (reply instanceof Error) throw reply; return reply; },
    save: async row => { saved.push(row); }, ...extra,
  });
  return { receipts, uploads, sent, saved, run };
}

test('依結帳先後上傳，只送後端需要的欄位與收銀台時間', async () => {
  const { run, sent, saved } = setup([{}, {}, {}]);
  assert.equal(await run(), null);
  assert.deepEqual(sent.map(row => row.receipt_id), ['a', 'b', 'c']);
  assert.deepEqual(sent[0], { receipt_id: 'a', payment_method: 'cash', paid: 100, sold_at: '2026-12-25T01:00:00.000Z', lines: [{ id: 'tea', name: '紅茶', price: 35, quantity: 2 }] });
  assert.deepEqual(saved.map(row => row.state), ['uploaded', 'uploaded', 'uploaded']);
});

for (const [status, stop] of [[0, 'connection'], [500, 'connection'], [429, 'connection'], [401, 'login'], [419, 'login']]) {
  test(`HTTP ${status} 停止上傳並保留待上傳`, async () => {
    const { run, sent, saved } = setup([{}, new SessionError(status, '失敗')]);
    assert.equal(await run(), stop);
    assert.equal(sent.length, 2);
    assert.deepEqual(saved.map(row => row.receiptId), ['a'], '未成功的不改狀態');
  });
}

test('後端明確拒絕的標示原因，不擋住後面的交易', async () => {
  const { run, saved } = setup([new SessionError(409, '衝突'), {}, {}]);
  assert.equal(await run(), null);
  assert.deepEqual(saved.map(row => row.state), ['rejected', 'uploaded', 'uploaded']);
  assert.match(uploadLabel(saved[0]).text, /^無法上傳：.*內容不同/);
});

test('只補傳自己的交易，登出後立即停止', async () => {
  const other = setup([{}, {}, {}], { account: 'manager@test.com' });
  assert.equal(await other.run(), null); assert.equal(other.sent.length, 0);
  let signedIn = true;
  const left = setup([{}, {}, {}], { active: () => signedIn, save: async () => { signedIn = false; } });
  await left.run(); assert.equal(left.sent.length, 1);
});

test('摘要分開計算本人、他人與無法上傳；沒有紀錄的舊交易標示僅本機', () => {
  const mine = newUpload(sale('a', 1), user), theirs = newUpload(sale('b', 2), { email: 'x', name: '小林' });
  assert.deepEqual(uploadSummary([mine, theirs, { ...mine, receiptId: 'c', state: 'rejected' }, { ...mine, receiptId: 'd', state: 'uploaded' }], user.email),
    { pending: 1, rejected: 1, others: 1, otherNames: ['小林'] });
  assert.equal(uploadLabel(undefined).text, '僅本機保存');
});
