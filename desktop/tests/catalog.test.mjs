import test from 'node:test';
import assert from 'node:assert/strict';
import { products, categories } from '../src/catalog.ts';
import { illustrations } from '../src/illustrations.ts';
test('商品目錄有二十項唯一商品、四類各五項及正整數價格', () => {
  assert.equal(products.length, 20);
  assert.equal(new Set(products.map(p => p.id)).size, 20);
  for (const category of categories.slice(1)) assert.equal(products.filter(p => p.category === category).length, 5);
  for (const product of products) assert.ok(Number.isSafeInteger(product.price) && product.price > 0);
  assert.equal(products.find(p => p.name === '紅茶').price, 35);
  assert.equal(products.find(p => p.name === '燻雞三明治').price, 80);
});
test('每項商品具有不同的本地 SVG 插圖與隱藏語意', () => {
  const art = products.map(p => illustrations[p.art]);
  assert.equal(new Set(art).size, 20);
  for (const svg of art) {
    assert.equal(typeof svg, 'string');
    assert.match(svg, /^<svg\s/);
    assert.match(svg, /viewBox="0 0 120 120"/);
    assert.match(svg, /aria-hidden="true"/);
    assert.match(svg, /#00000018/);
    assert.doesNotMatch(svg, /<script|https?:\/\/(?!www.w3.org)/);
  }
});
