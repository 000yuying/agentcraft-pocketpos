import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { buildDisplayState, cleanState, createPublisher, createReceiver, DONE_MS, TIMEOUT_MS } from '../src/customerDisplay.ts';

const cart = [{ id: 'tea', name: '紅茶', price: 35, quantity: 2, category: '茶飲', cost: 9 }];
const receipt = { id: 'secret-receipt-id', createdAt: new Date(1000).toISOString(), lines: cart, total: 70, paid: 100, change: 30, syncStatus: 'local-only' };
const input = (over = {}) => ({ signedIn: true, cart: [], paid: '', method: 'cash', receipt: null, ...over });

// 同步傳遞的假頻道，訊息經結構化複製，行為比照 BroadcastChannel（不回送自己）。
function bus() {
  const channels = new Set(), sent = [];
  return { sent, open() {
    const channel = { onmessage: null, close: () => channels.delete(channel), postMessage(message) {
      sent.push(structuredClone(message));
      for (const other of channels) if (other !== channel) other.onmessage?.({ data: structuredClone(message) });
    } };
    channels.add(channel); return channel;
  } };
}
function setup() {
  const net = bus(), clock = { now: 2000 }, views = [];
  const cashier = (source, value = input()) => {
    const box = { value };
    return Object.assign(box, createPublisher(net.open(), () => box.value, source, () => clock.now));
  };
  const display = () => {
    const view = {};
    Object.assign(view, createReceiver(net.open(), (state, connected) => Object.assign(view, { state, connected }), () => clock.now));
    views.push(view); return view;
  };
  return { net, clock, cashier, display };
}

test('各階段只帶顧客需要的欄位', () => {
  assert.deepEqual(buildDisplayState(input(), 2000), { stage: 'idle' });
  assert.deepEqual(buildDisplayState(input({ cart }), 2000), { stage: 'order', lines: [{ id: 'tea', name: '紅茶', price: 35, quantity: 2 }], total: 70 });
  assert.deepEqual(buildDisplayState(input({ cart, paid: '50' }), 2000), { stage: 'pay', total: 70, paid: 50 });
  assert.equal(buildDisplayState(input({ cart, paid: '50', method: 'card' }), 2000).stage, 'order');
  assert.deepEqual(buildDisplayState(input({ receipt }), 2000), { stage: 'done', total: 70, paid: 100, change: 30, expiresAt: 1000 + DONE_MS });
  assert.deepEqual(buildDisplayState(input({ receipt }), 1000 + DONE_MS), { stage: 'idle' });
  assert.deepEqual(buildDisplayState(input({ signedIn: false, cart, receipt }), 2000), { stage: 'idle' });
});

test('傳送內容不含員工、成本、交易編號；接收端丟棄多餘欄位與壞資料', () => {
  const { net, cashier, display } = setup();
  const screen = display();
  const till = cashier('a', input({ cart, user: { name: '王小明', role: 'manager' }, receipts: [receipt] }));
  till.publish();
  till.value = input({ receipt }); till.publish();
  assert.equal(screen.state.stage, 'done');
  assert.doesNotMatch(JSON.stringify(net.sent), /王小明|manager|cost|category|secret-receipt-id|syncStatus/);
  assert.deepEqual(cleanState({ stage: 'pay', total: 1, paid: 2, user: 'x' }, 0), { stage: 'pay', total: 1, paid: 2 });
  for (const bad of [null, {}, { stage: 'order', lines: [], total: 0 }, { stage: 'order', lines: [{}], total: 1 }, { stage: 'done', total: 1, paid: 1, change: 0, expiresAt: 0 }])
    assert.deepEqual(cleanState(bad, 5), { stage: 'idle' });
});

test('客顯先開、後開與重新整理都取得目前狀態', () => {
  const { cashier, display } = setup();
  const early = display(); early.tick();
  assert.equal(early.state, undefined);
  const till = cashier('a', input({ cart })); till.publish();
  assert.equal(early.state.stage, 'order');
  const late = display(); late.tick();
  assert.equal(late.state.stage, 'order');
  assert.equal(late.connected, true);
});

test('清空購物車、登出、收銀台關閉或失聯後不殘留上一位顧客', () => {
  const { clock, cashier, display } = setup();
  const screen = display();
  const till = cashier('a', input({ cart })); till.publish();
  till.value = input(); till.publish();
  assert.deepEqual(screen.state, { stage: 'idle' });
  till.value = input({ cart }); till.publish();
  till.value = input({ signedIn: false }); till.publish();
  assert.deepEqual(screen.state, { stage: 'idle' });
  till.value = input({ cart }); till.publish();
  till.bye();
  assert.deepEqual(screen.state, { stage: 'idle' }); assert.equal(screen.connected, false);
  till.publish();
  till.close();
  clock.now += TIMEOUT_MS + 1; screen.tick();
  assert.deepEqual(screen.state, { stage: 'idle' }); assert.equal(screen.connected, false);
});

test('帳單清空後沒清掉的實收金額不帶給下一位顧客', () => {
  const { cashier, display } = setup();
  const screen = display();
  const till = cashier('a', input({ cart, paid: '500' })); till.publish();
  till.value = input({ paid: '500' }); till.publish();
  till.value = input({ cart, paid: '500' }); till.publish();
  assert.equal(screen.state.stage, 'order');
  till.value = input({ cart, paid: '100' }); till.publish();
  assert.deepEqual(screen.state, { stage: 'pay', total: 70, paid: 100 });
});

test('登入頁分頁不發話，閒置的第二個收銀分頁不蓋掉操作中的畫面', () => {
  const { net, clock, cashier, display } = setup();
  const screen = display();
  const login = cashier('login', input({ signedIn: false })); login.publish(); screen.tick();
  assert.equal(net.sent.filter(m => m.type === 'state').length, 0);
  const busy = cashier('a', input({ cart })); busy.publish();
  clock.now += 10;
  const other = cashier('b'); other.publish(); screen.tick();
  assert.equal(screen.state.stage, 'order');
  clock.now += 10; other.value = input({ cart, paid: '100' }); other.publish();
  assert.equal(screen.state.stage, 'pay');
});

test('客顯畫面沒有可操作元件，也不讀取登入、交易或掛單資料', async () => {
  const source = await readFile(new URL('../src/components/CustomerDisplay.vue', import.meta.url), 'utf8');
  assert.doesNotMatch(source, /<(button|a|input|select|textarea|form)\b|@click/);
  assert.doesNotMatch(source, /from "\.\.\/(session|receipts|heldOrders|backups|demo)"|fetch\(|indexedDB/);
  const main = await readFile(new URL('../src/main.ts', import.meta.url), 'utf8');
  assert.match(main, /pathname === "\/customer-display"/);
});
