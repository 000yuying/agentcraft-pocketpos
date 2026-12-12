import { test } from 'node:test';
import assert from 'node:assert/strict';
import { loadDemo } from '../src/demo.ts';

test('示範查詢失敗、404 或格式錯誤均回到一般登入', async () => {
  const original = globalThis.fetch;
  try {
    for (const implementation of [async () => { throw new Error('offline'); }, async () => new Response('', { status: 404 }), async () => Response.json({})]) {
      globalThis.fetch = implementation;
      assert.equal(await loadDemo(), null);
    }
  } finally { globalThis.fetch = original; }
});

test('示範設定保留角色與密碼未設定狀態，請求禁止快取', async () => {
  const original = globalThis.fetch;
  const demo = { reset_minutes: 60, password: null, accounts: [
    { email: 'manager@test.com', role: 'manager', label: '店長' },
    { email: 'cashier@test.com', role: 'cashier', label: '收銀員' },
  ] };
  try {
    globalThis.fetch = async (path, options) => {
      assert.equal(path, '/api/demo'); assert.equal(options.cache, 'no-store');
      return Response.json(demo);
    };
    assert.deepEqual(await loadDemo(), demo);
  } finally { globalThis.fetch = original; }
});
