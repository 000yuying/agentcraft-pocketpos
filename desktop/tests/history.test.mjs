import test from 'node:test';
import assert from 'node:assert/strict';
import { historyPath, refundFailure, shortId } from '../src/history.ts';
import { SessionError } from '../src/session.ts';

test('搜尋條件編碼送出，金額可帶符號與逗號', () => {
  const query = (...args) => Object.fromEntries(new URL(historyPath(...args), 'http://x').searchParams);
  assert.deepEqual(query(' $1,050 ', 'cash', 2), { q: '1050', filter: 'cash', page: '2' });
  assert.equal(query('a&filter=refunded', 'all', 1).q, 'a&filter=refunded');
  assert.equal(shortId('8c55a4eb-5ccd'), '8C55A4EB');
});
test('退款失敗說明原因；連不上時說明可安全重送', () => {
  assert.match(refundFailure(new SessionError(0, '')), /不會重複退款/);
  assert.match(refundFailure(new SessionError(422, '')), /密碼不正確/);
  assert.match(refundFailure(new SessionError(409, '')), /請勿再退現金/);
  assert.match(refundFailure(new SessionError(429, '')), /一分鐘/);
  assert.match(refundFailure(new SessionError(500, '')), /HTTP 500/);
});
