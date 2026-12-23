import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createSSRApp, h } from 'vue';
import { renderToString } from 'vue/server-renderer';
import { component } from './helpers/vue-component.mjs';
const source = await readFile(new URL('../src/App.vue', import.meta.url), 'utf8');
test('恢復連線只提示瀏覽器連線且不自動恢復非現金付款，重複事件不產生恢復提示', () => {
  const body = source.match(/function updateOnline\(\) \{([^\n]+)\}/)[1];
  const online = {value:true}, reconnected = {value:false}, paymentMethod = {value:'card'}, navigator = {onLine:false};
  const update = new Function('online','reconnected','paymentMethod','navigator','availableMethod',body).bind(null,online,reconnected,paymentMethod,navigator,(method,connected)=>connected?method:'cash');
  update(); assert.equal(online.value,false); assert.equal(reconnected.value,false); assert.equal(paymentMethod.value,'cash');
  navigator.onLine=true; update(); assert.equal(reconnected.value,true); assert.equal(paymentMethod.value,'cash');
  reconnected.value=false; update(); assert.equal(reconnected.value,false);
});
test('交易初次讀取失敗不呈現空清單，重試成功才就緒，並防止重複讀取', async () => {
  const state = Object.fromEntries(Object.entries({receiptsLoading:false,receiptsFailed:false,receipts:[],ready:false,error:''}).map(([key,value])=>[key,{value}]));
  let resolve, reject, calls=0;
  const read = ()=>{calls++;return new Promise((yes,no)=>{resolve=yes;reject=no;});};
  const body = source.match(/async function load\(\) \{([\s\S]*?)\n\}/)[1];
  const load = new Function(...Object.keys(state),'loadHeld','readReceipts',`return async()=>{${body}}`)(...Object.values(state),async()=>{},read);
  const pending=load(); await Promise.resolve(); await load(); assert.equal(calls,1);
  reject(new Error('無法讀取')); await pending; assert.equal(state.ready.value,false); assert.equal(state.receiptsLoading.value,false); assert.equal(state.error.value,'無法讀取');
  const retry=load(); await Promise.resolve(); resolve([]); await retry;
  assert.equal(state.ready.value,true); assert.equal(state.error.value,''); assert.equal(state.receiptsLoading.value,false);
});
test('清單骨架有讀取語意且裝飾隱藏；空狀態提供真實可用操作', async () => {
  const Skeleton=(await import(await component('ListSkeleton'))).default;
  const html=await renderToString(createSSRApp({render:()=>h(Skeleton,{label:'正在讀取此裝置交易…'})}));
  assert.match(html,/aria-busy="true"/); assert.match(html,/role="status"/); assert.match(html,/aria-hidden="true"/);
  const Empty=(await import(await component('ui/UiState'))).default;
  const empty=await renderToString(createSSRApp({render:()=>h(Empty,{kind:'empty',title:'尚無掛單',description:'僅本機保存',action:'回收銀台'})}));
  assert.match(empty,/<h2>尚無掛單/); assert.match(empty,/<button/); assert.match(empty,/回收銀台/); assert.doesNotMatch(empty,/disabled/);
});

test('交易就緒後再讀取失敗（例如還原後），不顯示「尚無交易」且保留重試入口', async () => {
  const state = Object.fromEntries(Object.entries({receiptsLoading:false,receiptsFailed:false,receipts:[],ready:true,error:''}).map(([key,value])=>[key,{value}]));
  const body = source.match(/async function load\(\) \{([\s\S]*?)\n\}/)[1];
  await new Function(...Object.keys(state),'loadHeld','readReceipts',`return async()=>{${body}}`)(...Object.values(state),async()=>{},async()=>{throw new Error('無法讀取');})();
  assert.equal(state.receiptsFailed.value,true);
  assert.match(source,/v-if="ready && !receiptsLoading && !receiptsFailed && !receipts\.length"/);
  assert.match(source,/v-if="!ready \|\| receiptsFailed" @click="load"/);
});
test('連不上服務時回報中文訊息與狀態 0，不顯示瀏覽器的英文錯誤', async (t) => {
  const { sessionRequest, SessionError } = await import('../src/session.ts');
  const original = { fetch: globalThis.fetch, document: globalThis.document };
  t.after(() => Object.assign(globalThis, original));
  globalThis.document = { cookie: '' };
  globalThis.fetch = async () => { throw new TypeError('Failed to fetch'); };
  await assert.rejects(sessionRequest('/pos-manager'), error => error instanceof SessionError && error.status === 0 && error.message === '連不上服務，請確認網路後再試。');
});
