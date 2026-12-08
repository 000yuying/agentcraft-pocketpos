import test from 'node:test';
import assert from 'node:assert/strict';
import { products, categories, productPhoto } from '../src/catalog.ts';
import { readFileSync, statSync } from 'node:fs';
test('商品目錄有二十項唯一商品、四類各五項及正整數價格', () => {
  assert.equal(products.length, 20);
  assert.equal(new Set(products.map(p => p.id)).size, 20);
  for (const category of categories.slice(1)) assert.equal(products.filter(p => p.category === category).length, 5);
  for (const product of products) assert.ok(Number.isSafeInteger(product.price) && product.price > 0);
  assert.equal(products.find(p => p.name === '紅茶').price, 35);
  assert.equal(products.find(p => p.name === '燻雞三明治').price, 80);
});
test('每項商品都有對應的本地 WebP 實拍照片且不超過 100KB', () => {
  const paths = products.map(p => productPhoto(p.id));
  assert.equal(new Set(paths).size, 20);
  for (const path of paths) {
    assert.match(path, /^\/products\/[a-z-]+\.webp$/);
    const file = new URL(`../public${path}`, import.meta.url);
    assert.ok(statSync(file).size <= 100 * 1024, `${path} 超過 100KB`);
    const head = readFileSync(file).subarray(0, 12).toString('latin1');
    assert.ok(head.startsWith('RIFF') && head.endsWith('WEBP'), `${path} 不是 WebP`);
  }
});
