import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { parse, compileScript } from '@vue/compiler-sfc';
import ts from 'typescript';
import { createSSRApp, h } from 'vue';
import { renderToString } from 'vue/server-renderer';

import { component } from './helpers/vue-component.mjs';
const source = await readFile(new URL('../src/App.vue', import.meta.url), 'utf8');
const body = source.match(/async function loadHeld\(\) \{([\s\S]*?)\n\}/)[1];
function loader(ready = false) {
  const state = Object.fromEntries(Object.entries({heldLoading:false, busy:false, heldReady:ready, heldLoadError:'舊錯誤', heldOrders:ready ? [{id:'existing'}] : []}).map(([key,value])=>[key,{value}]));
  let resolve, reject, reads = 0;
  const read = () => { reads++; return new Promise((yes,no)=>{resolve=yes; reject=no;}); };
  const run = new Function(...Object.keys(state), 'readHeldOrders', `return async function() {${body}}`)(...Object.values(state), read);
  return {state, run, resolve:value=>resolve(value), reject:error=>reject(error), reads:()=>reads};
}
test('初次讀取失敗後可重試，載入期間不重複讀取', async()=>{
  const failed=loader(); const pending=failed.run();
  assert.equal(failed.state.heldLoading.value,true);
  assert.equal(failed.state.heldReady.value,false);
  assert.equal(failed.state.heldLoadError.value,'');
  await failed.run(); assert.equal(failed.reads(),1);
  failed.reject(new Error('讀取失敗')); await pending;
  assert.equal(failed.state.heldLoading.value,false);
  assert.equal(failed.state.heldLoadError.value,'讀取失敗');
  const retry=failed.run();
  assert.equal(failed.state.heldLoadError.value,'');
  failed.resolve([]); await retry;
  assert.equal(failed.reads(),2);
  assert.equal(failed.state.heldReady.value,true);
  assert.equal(failed.state.heldLoading.value,false);
});
test('重新讀取成功才替換清單，失敗保留就緒狀態與既有清單', async()=>{
  const failed=loader(true); const original=failed.state.heldOrders.value;
  const pending=failed.run();
  assert.equal(failed.state.heldReady.value,true);
  assert.equal(failed.state.heldOrders.value,original);
  failed.reject(new Error('暫時無法讀取')); await pending;
  assert.equal(failed.state.heldReady.value,true);
  assert.equal(failed.state.heldOrders.value,original);
  const loaded=loader(true); const next=loaded.run(); loaded.resolve([]); await next;
  assert.deepEqual(loaded.state.heldOrders.value,[]);
  assert.equal(loaded.state.heldReady.value,true);
  const blocked=loader(true); blocked.state.busy.value=true; await blocked.run(); assert.equal(blocked.reads(),0);
});
async function render(props) {
  const content=source.split('<UiDialog :open="heldOpen" title="掛單清單"')[1].split('</UiDialog>')[0].split('@close="!busy && (heldOpen = false)">')[1];
  const {descriptor}=parse(`<script setup>defineProps(['heldError','heldLoadError','heldLoading','heldReady','heldOrders','busy','cancelHeld'])</script><template>${content}</template>`);
  const compiled=compileScript(descriptor,{id:'held-list',inlineTemplate:true});
  const code=ts.transpileModule(compiled.content,{compilerOptions:{module:ts.ModuleKind.ESNext}}).outputText.replace(/from ["']vue["']/g,`from ${JSON.stringify(import.meta.resolve('vue'))}`);
  const {default:Component}=await import('data:text/javascript;base64,'+Buffer.from(code).toString('base64'));
  const app = createSSRApp({render:()=>h(Component,props)});
  app.component('UiState', (await import(await component('ui/UiState'))).default);
  app.component('ListSkeleton', (await import(await component('ListSkeleton'))).default);
  return renderToString(app);
}
test('清單模板載入中不顯示錯誤或重試，失敗才顯示；時間與摘要可辨識且不顯示 UUID',async()=>{
  const props={heldReady:true,heldOrders:[{id:'7e1a8fa0-8407-4816-b716-17c57c1a7517',createdAt:'2026-12-21T10:00:00Z',lines:[{name:'紅茶',quantity:2}]}],busy:false};
  const loading=await render({...props,heldLoading:true});
  assert.match(loading,/正在讀取掛單/);
  assert.match(loading,/class="held-loading" role="status" aria-busy="true"/);
  assert.doesNotMatch(loading,/role="alert"|重試|7e1a8fa0|掛單編號/);
  assert.match(loading,/紅茶 × 2/);
  assert.match(loading,/<time datetime="2026-12-21T10:00:00Z"/);
  const failed=await render({...props,heldLoading:false,heldLoadError:'無法讀取'});
  assert.match(failed,/role="alert" class="error">無法讀取/);
  assert.match(failed,/重試讀取掛單/); assert.match(failed,/紅茶 × 2/);
  const empty=await render({heldReady:false,heldOrders:[],heldLoading:true}); assert.doesNotMatch(empty,/尚無掛單/);
});

test('曾讀到 0 筆、再讀取失敗時只顯示錯誤與重試，不可顯示「尚無掛單」',async()=>{
  const empty={heldReady:true,heldOrders:[],busy:false,heldLoading:false};
  assert.match(await render(empty),/尚無掛單/);
  const failed=await render({...empty,heldLoadError:'無法讀取'});
  assert.match(failed,/role="alert" class="error">無法讀取/);
  assert.match(failed,/重試讀取掛單/);
  assert.doesNotMatch(failed,/尚無掛單/);
});
test('初次載入只顯示一次讀取文字（骨架），不重複播報',async()=>{
  const html=await render({heldReady:false,heldOrders:[],heldLoading:true});
  assert.equal(html.match(/>正在讀取掛單…</g).length,1);
});
