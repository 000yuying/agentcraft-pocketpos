import test from 'node:test';
import assert from 'node:assert/strict';
import { validateHeldOrder, assertEmptyCart, pendingHeldNotice, readHeldOrders, saveHeldOrder, takeHeldOrder } from '../src/heldOrders.ts';
const order = () => ({ id:'hold-1', createdAt:'2026-12-21T10:00:00.000Z', lines:[{id:'tea',name:'紅茶',price:35,quantity:2}] });
test('掛單保留目前帳單價格及數量，複製品項避免後續帳單修改污染', () => {
  const input = order(), saved = validateHeldOrder(input);
  input.lines[0].price = 99; input.lines[0].quantity = 3;
  assert.equal(saved.lines[0].price,35); assert.equal(saved.lines[0].quantity,2);
});
test('空帳單、無效日期、重複品項與錯誤金額均拒絕掛單', () => {
  for (const bad of [null,{}, {...order(),lines:[]},{...order(),createdAt:'bad'}, {...order(),lines:[...order().lines,...order().lines]}, {...order(),lines:[{...order().lines[0],quantity:100}]}, {...order(),lines:[{...order().lines[0],price:-1}]}]) assert.throws(()=>validateHeldOrder(bad));
});
test('取回時已有商品必須先處理，不合併或覆蓋目前帳單', () => {
  const lines=order().lines;
  assert.throws(()=>assertEmptyCart(lines),/先結帳或掛單/);
  assert.equal(lines.length,1); assert.doesNotThrow(()=>assertEmptyCart([]));
});
test('交班可重用真實掛單數量提示，空清單不假造掛單', () => {
  assert.equal(pendingHeldNotice(0),'掛單已處理');
  assert.match(pendingHeldNotice(2),/2 筆掛單未結/);
});
test('IndexedDB 無法開啟時，讀取、暫存及取回皆回報失敗', async () => {
  globalThis.indexedDB={open(){const request={}; queueMicrotask(()=>request.onerror()); return request;}};
  try {
    await assert.rejects(readHeldOrders(),/無法開啟/);
    await assert.rejects(saveHeldOrder(order()),/無法開啟/);
    await assert.rejects(takeHeldOrder('hold-1'),/無法開啟/);
  } finally { delete globalThis.indexedDB; }
});
test('寫入交易中止不回報成功，且會關閉資料庫連線', async () => {
  let closed=false;
  globalThis.indexedDB={open(){
    const request={result:{close(){closed=true;},transaction(){
      const tx={objectStore(){return {add(){queueMicrotask(()=>tx.onabort());}};}};
      return tx;
    }}};
    queueMicrotask(()=>request.onsuccess()); return request;
  }};
  try { await assert.rejects(saveHeldOrder(order()),/保留目前帳單/); assert.equal(closed,true); }
  finally { delete globalThis.indexedDB; }
});
