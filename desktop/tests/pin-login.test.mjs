import test from 'node:test';
import assert from 'node:assert/strict';
import { editPin, pinLogin, pinUnavailableMessage, pinFailureText } from '../src/pinLogin.ts';

test('PIN 僅接受四位數，保留開頭零且可退格與清除', () => {
  let pin = '';
  for (const key of ['0', '1', 'a', ' ', '2', '3', '4']) pin = editPin(pin, key);
  assert.equal(pin, '0123');
  assert.equal(editPin(pin, 'Backspace'), '012');
  assert.equal(editPin(pin, 'Clear'), '');
  assert.equal(editPin(pin, 'Enter'), pin);
});
test('後端無 PIN 能力時不提供假員工、不發請求且拒絕任何送出', async () => {
  const original = globalThis.fetch;
  let requests = 0;
  globalThis.fetch = async () => { requests++; throw new Error('不得呼叫'); };
  try {
    assert.deepEqual(pinLogin.load(), { available: false, storeName: null, registerName: null, employees: [] });
    for (const pin of ['', '2580', '1234']) {
      await assert.rejects(pinLogin.submit('unavailable', pin), { message: pinUnavailableMessage });
    }
    assert.equal(requests, 0);
  } finally { globalThis.fetch = original; }
});
test('錯誤說明保留後端提供的次數與鎖定資料，不推算計數', () => {
  assert.equal(pinFailureText({ message: '驗證失敗。', remainingAttempts: null, lockedUntil: null }), '驗證失敗。');
  assert.match(pinFailureText({ message: '驗證失敗。', remainingAttempts: 2, lockedUntil: null }), /剩餘 2 次/);
  assert.match(pinFailureText({ message: '已鎖定。', remainingAttempts: 0, lockedUntil: '後端指定時間' }), /鎖定至 後端指定時間/);
});
