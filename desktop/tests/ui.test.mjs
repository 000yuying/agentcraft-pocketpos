import test from 'node:test';
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {parse,compileScript} from '@vue/compiler-sfc';
import ts from 'typescript';
import {createSSRApp,h} from 'vue';
import {renderToString} from 'vue/server-renderer';

async function component(name) {
  const filename=new URL(`../src/components/ui/${name}.vue`,import.meta.url);
  const {descriptor}=parse(await readFile(filename,'utf8'));
  const compiled=compileScript(descriptor,{id:name,inlineTemplate:true});
  let code=ts.transpileModule(compiled.content,{compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022}}).outputText;
  code=code.replace(/from ['"]@lucide\/vue['"]/g,`from ${JSON.stringify(import.meta.resolve('@lucide/vue'))}`);
  code=code.replace(/from ['"]vue['"]/g,`from ${JSON.stringify(import.meta.resolve('vue'))}`);
  for(const match of [...code.matchAll(/from ['"]\.\/(Ui\w+)\.vue['"]/g)]) {
    const child=await moduleUrl(match[1]);
    code=code.replace(match[0],`from ${JSON.stringify(child)}`);
  }
  return code;
}
async function moduleUrl(name){return 'data:text/javascript;base64,'+Buffer.from(await component(name)).toString('base64');}
async function render(name,props={},slot='範例') {
  const {default:Component}=await import(await moduleUrl(name));
  return renderToString(createSSRApp({render:()=>h(Component,props,()=>slot)}));
}

test('按鈕保留原生鍵盤語意、圖示名稱與載入防重複操作',async()=>{
  const html=await render('UiButton',{variant:'icon',label:'關閉',loading:true});
  assert.match(html,/type="button"/); assert.match(html,/disabled/);
  assert.match(html,/aria-busy="true"/); assert.match(html,/aria-label="關閉"/);
});
test('輸入標籤、錯誤訊息與停用狀態正確連結',async()=>{
  const html=await render('UiInput',{id:'amount',label:'實收',error:'金額不足',disabled:true,modelValue:'50'});
  for(const pattern of [/for="amount"/,/id="amount"/,/aria-invalid="true"/,/aria-describedby="amount-error"/,/id="amount-error"/,/disabled/,/value="50"/]) assert.match(html,pattern);
});
test('導覽三種變體保留選取、停用與可存取名稱',async()=>{
  for(const variant of ['tabs','sidebar','bottom']){
    const html=await render('UiNavigation',{variant,label:'付款方式',modelValue:'cash',items:[{id:'cash',label:'現金'},{id:'card',label:'信用卡',disabled:true}]});
    assert.match(html,/aria-label="付款方式"/);assert.match(html,/aria-current="page"/);assert.match(html,/disabled/);
  }
});
test('提示列及狀態頁具文字、狀態語意與載入提示',async()=>{
  assert.match(await render('UiAlert',{tone:'danger'}),/role="alert"/);
  assert.match(await render('UiAlert',{tone:'info'}),/role="status"/);
  for(const kind of ['empty','loading','offline','404','500']){
    const html=await render('UiState',{kind,title:'狀態',description:'說明',action:'重試'});
    assert.match(html,/狀態/); assert.match(html,/說明/);assert.match(html,/重試/);
    if(kind==='loading'){assert.match(html,/aria-busy="true"/);assert.match(html,/disabled/);}
  }
  assert.match(await render('UiDialog',{open:false,title:'確認'}),/<dialog[^>]*aria-label="確認"/);
  for(const name of ['UiBadge','UiPanel','UiTopbar']) assert.match(await render(name),/範例/);
});
const css=await readFile(new URL('../src/styles/tokens.css',import.meta.url),'utf8');
const light={},dark={};
let theme=light;
for(const block of css.matchAll(/([^{}]+)\{([^{}]*)\}/g)){
  theme=block[1].includes('dark') ? dark : light;
  for(const m of block[2].matchAll(/(--ac-[\w-]+):\s*([^;]+);/g))theme[m[1]]=m[2];
}
function luminance(hex){const rgb=hex.slice(1).match(/../g).map(x=>parseInt(x,16)/255).map(v=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4);return rgb[0]*.2126+rgb[1]*.7152+rgb[2]*.0722;}
function contrast(a,b){const values=[luminance(a),luminance(b)].sort((a,b)=>b-a);return (values[0]+.05)/(values[1]+.05);}
test('淺深色文字配對均達 4.5:1，焦點線達 3:1',()=>{
  for(const tokens of [light,{...light,...dark}]){
    for(const [fg,bg] of [['text','surface'],['text-muted','surface'],['on-primary','primary'],['brand-text','brand-soft'],['success','success-bg'],['warning','warning-bg'],['danger','danger-bg'],['info','info-bg'],['disabled-text','disabled-bg']]){
      const ratio=contrast(tokens['--ac-'+fg],tokens['--ac-'+bg]);
      assert.ok(ratio>=4.5,`${fg}/${bg}: ${ratio.toFixed(2)}`);
    }
    assert.ok(contrast(tokens['--ac-focus'],tokens['--ac-surface'])>=3);
  }
});
test('設計稿主要數值與刻意保留的無障礙值',()=>{
  assert.equal(light['--ac-danger'],'#B42323');assert.equal(dark['--ac-primary'],'#FF7A2F');
  assert.equal(dark['--ac-border'],'rgba(255,255,255,.08)');
  assert.equal(light['--ac-brand-soft'],'#FFF1E8');assert.equal(dark['--ac-brand-text'],'#FFC08F');
  assert.equal(light['--ac-focus'],'#1F6AB0');assert.equal(dark['--ac-focus'],'#6CB6FF');
});

test('Lucide 渲染具有統一筆畫與隱藏語意，載入保留尺寸並尊重減少動態設定',async()=>{
  for(const [name,props] of [['UiButton',{loading:true}],['UiAlert',{tone:'warning'}],['UiState',{kind:'offline',title:'離線',description:'說明',action:'重試'}]]){
    const html=await render(name,props);
    for(const pattern of [/<svg/,/stroke="currentColor"/,/stroke-width="1.8"/,/stroke-linecap="round"/,/stroke-linejoin="round"/,/aria-hidden="true"/]) assert.match(html,pattern);
  }
  const html=await render('UiButton',{loading:true});
  assert.match(html,/ac-spinner/);assert.match(html,/ac-button-content-loading/);
  const ui=await readFile(new URL('../src/styles/ui.css',import.meta.url),'utf8');
  assert.match(ui,/@keyframes ac-spin/);assert.match(ui,/@media\(prefers-reduced-motion:reduce\)\{\.ac-spinner\{animation:none\}\}/);
});
test('介面不再使用文字符號圖示或自繪 SVG（品牌除外）',async()=>{
  const {readdir}=await import('node:fs/promises');
  async function walk(dir){
    for(const entry of await readdir(dir,{withFileTypes:true})){
      const file=new URL(entry.name+(entry.isDirectory()?'/':''),dir);
      if(entry.isDirectory()) await walk(file);
      else if(/\.(vue|ts)$/.test(entry.name)){
        const source=await readFile(file,'utf8');
        assert.doesNotMatch(source,/[▦♙✓◷▥⌂⚙▣▯☁◌▤≡⇄◉⚠ⓘ☀☾□＄＋−✕]/,file.pathname);
        for(const svg of source.matchAll(/<svg\b[^>]*>/g)) assert.match(svg[0],/class="logo"/);
        assert.doesNotMatch(source,/>\s*{{\s*key\s*}}\s*<\/button>/);
      }
    }
  }
  await walk(new URL('../src/',import.meta.url));
});
test('本機字型檔與授權存在，font-face 使用正確路徑及 Latin 範圍',async()=>{
  const fontCss=await readFile(new URL('../src/styles/fonts.css',import.meta.url),'utf8');
  const main=await readFile(new URL('../src/main.ts',import.meta.url),'utf8');
  assert.match(main,/import "\.\/styles\/fonts.css"/);
  for(const slug of ['inter','jetbrains-mono']){
    const filename=`${slug}-latin-wght-normal.woff2`;
    const bytes=await readFile(new URL(`../public/fonts/${filename}`,import.meta.url));
    assert.equal(bytes.subarray(0,4).toString(),'wOF2');
    assert.ok((await readFile(new URL(`../public/fonts/${slug}-LICENSE.txt`,import.meta.url),'utf8')).includes('SIL OPEN FONT LICENSE'));
    assert.ok(fontCss.includes(`url("/fonts/${filename}")`));
  }
  for(const block of fontCss.matchAll(/@font-face\s*\{([^}]+)\}/g)){
    assert.match(block[1],/font-weight:100 900/);assert.match(block[1],/font-display:swap/);
    assert.match(block[1],/unicode-range:U\+0000-00FF/);
  }
  assert.match(css,/--ac-font:"Inter"/);assert.match(css,/--ac-font-mono:"JetBrains Mono"/);
  assert.doesNotMatch(fontCss,/https?:/);
});
