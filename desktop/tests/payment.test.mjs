import test from 'node:test';
import assert from 'node:assert/strict';
import { keypadInput, changeState, availableMethod, paymentOptions } from '../src/payment.ts';

test('鍵盤附加數字、00、去前導零、最多六位與刪除', () => {
  assert.equal(keypadInput('', '00'), '');
  assert.equal(keypadInput('0', '3'), '3');
  assert.equal(keypadInput('3', '00'), '300');
  assert.equal(keypadInput('12345', '00'), '123450');
  assert.equal(keypadInput('123456', '7'), '123456');
  assert.equal(keypadInput('300', '⌫'), '30');
  assert.equal(keypadInput('', '⌫'), '');
  assert.equal(keypadInput('3', 'x'), '3');
});

test('找零涵蓋空帳單、未輸入、足額、剛好及不足', () => {
  assert.deepEqual(changeState(0, '500', 'cash'), { label: '找零', value: '—', tone: 'pending' });
  assert.equal(changeState(80, '', 'cash').value, '待輸入實收');
  assert.deepEqual(changeState(80, '500', 'cash'), { label: '✓ 找零', value: 420, tone: 'sufficient' });
  assert.equal(changeState(80, '80', 'cash').value, 0);
  assert.deepEqual(changeState(80, '50', 'cash'), { label: '✕ 還差', value: 30, tone: 'insufficient' });
  assert.equal(changeState(80, '0', 'cash').value, 80);
});

test('非法與超出安全整數的實收不顯示成功找零', () => {
  for (const paid of ['-1', '1.5', 'abc', '9007199254740992']) {
    assert.equal(changeState(80, paid, 'cash').tone, 'pending');
  }
});

test('離線強制現金，非現金停用且標示需連線', () => {
  for (const method of ['cash', 'card', 'mobile']) assert.equal(availableMethod(method, false), 'cash');
  const options = paymentOptions(false);
  assert.equal(options[0].disabled, false);
  for (const option of options.slice(1)) {
    assert.equal(option.disabled, true);
    assert.equal(option.hint, '需連線');
  }
});

test('連線可選非現金但僅提示尚未開放，恢復連線不自動選回非現金', () => {
  for (const method of ['card', 'mobile']) {
    assert.equal(availableMethod(method, true), method);
    assert.deepEqual(changeState(80, '100', method), { label: '尚未開放', value: '—', tone: 'pending' });
  }
  assert.equal(availableMethod(availableMethod('card', false), true), 'cash');
  for (const option of paymentOptions(true).slice(1)) {
    assert.equal(option.disabled, false);
    assert.equal(option.hint, '尚未開放');
  }
});
