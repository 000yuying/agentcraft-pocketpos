import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createServer } from 'vite';
import ts from 'typescript';
import { createSSRApp, h } from 'vue';
import { renderToString } from 'vue/server-renderer';
import { errorPages, pageForPath, withoutTrailingSlash } from '../src/errorPages.ts';
import { checkSession } from '../src/sessionCheck.ts';
import { roleLabels } from '../src/session.ts';

test('客顯網址結尾有斜線也開客顯，不會落到收銀台或 404', async () => {
  for (const path of ['/customer-display', '/customer-display/', '/customer-display//']) {
    assert.equal(pageForPath(path), 'app'); assert.equal(withoutTrailingSlash(path), '/customer-display');
  }
  assert.equal(withoutTrailingSlash('/'), '/'); assert.equal(pageForPath('/customer-display/other'), '404');
  const main = await readFile(new URL('../src/main.ts', import.meta.url), 'utf8');
  assert.match(main, /const pathname = withoutTrailingSlash\(window\.location\.pathname\)/);
  assert.match(main, /if \(pathname === "\/customer-display"\)/);
});

test('老闆帳號登入後顯示老闆，不會誤標為收銀員', async () => {
  assert.deepEqual(roleLabels, { owner: '老闆', manager: '店長', cashier: '收銀員' });
  const source = await readFile(new URL('../src/App.vue', import.meta.url), 'utf8');
  assert.equal(source.match(/\{\{ roleLabels\[user\.role\] \}\}/g)?.length, 2);
});

test('未知網址歸類為 404，既有首頁與登入保持可用', () => {
  for (const path of ['/', '/login', '/login/', '/index.html', '/customer-display']) assert.equal(pageForPath(path), 'app');
  for (const path of ['/products/latte-2025', '/login/other', '/unknown']) assert.equal(pageForPath(path), '404');
});

test('四種錯誤頁不偽造服務資料，顯示的按鈕都可以按', async () => {
  const server = await createServer({ server: { middlewareMode: true }, appType: 'custom' });
  try {
    const { default: ErrorPage } = await server.ssrLoadModule('/src/components/ErrorPage.vue');
    const render = props => renderToString(createSSRApp({ render: () => h(ErrorPage, props) }));
    for (const kind of Object.keys(errorPages)) {
      const html = await render({ kind, path: '/products/latte-2025' });
      assert.ok(html.includes(errorPages[kind].title));
      assert.match(html, /aria-labelledby="error-title"/);
      assert.doesNotMatch(html, / disabled|尚未提供|E500-7F3A|王店長|12\/15|已通知|資料沒有遺失/);
      assert.equal(html.includes('/products/latte-2025'), kind === '404');
      assert.equal(html.includes('回到首頁'), kind === '404' || kind === '500' || kind === '403');
      assert.equal(html.includes('重新整理</button>'), kind !== '404');
    }
    // 重試中只用 aria-disabled，按鈕停用會讓焦點遺失。
    const html = await render({ kind: '500', retrying: true });
    assert.match(html, /aria-disabled="true"/);
    assert.match(html, /正在重新連線/);
    assert.match(await render({ kind: '500', retryFailed: true }), /重試後仍無法完成/);
  } finally { await server.close(); }
});

test('登入檢查分類：5xx、403 顯示錯誤頁；連不上與 401 各自提示，斷線不當成 500', async (t) => {
  const original = { fetch: globalThis.fetch, document: globalThis.document };
  t.after(() => Object.assign(globalThis, original));
  globalThis.document = { cookie: '' };
  const answer = async (status, body = {}) => {
    globalThis.fetch = async () => status === 0 ? Promise.reject(new TypeError('Failed to fetch')) : new Response(JSON.stringify(body), { status });
    return checkSession();
  };
  for (const status of [500, 502, 503, 504]) assert.deepEqual(await answer(status), { state: 'error', kind: '500' });
  assert.deepEqual(await answer(403), { state: 'error', kind: '403' });
  const down = await answer(0), expired = await answer(401);
  assert.equal(down.state, 'notice'); assert.equal(down.retry, true); assert.match(down.message, /連不上伺服器/);
  assert.equal(expired.state, 'notice'); assert.equal(expired.retry, false); assert.match(expired.message, /重新登入/);
  assert.notEqual(down.message, expired.message);
  assert.deepEqual(await answer(200, { user: null }), { state: 'ok', user: null });
  // 回應不是 JSON 也不算伺服器錯誤或斷線。
  globalThis.fetch = async () => new Response('<html>', { status: 200 });
  assert.equal((await checkSession()).state, 'notice');
});

const app = await readFile(new URL('../src/App.vue', import.meta.url), 'utf8');
// 取出 App.vue 裡登入檢查、返回、登入與登出的實際程式，讓它們共用同一份狀態。
const slice = (from, to) => app.slice(app.indexOf(from), app.indexOf(to));
const sessionCode = ts.transpileModule(
  slice('function focusWorkspace()', 'async function authorizeManager()'),
  { compilerOptions: { target: ts.ScriptTarget.ESNext } },
).outputText;
function verifier(outcomes, extra = {}) {
  const initial = {
    user: null, checking: true, loginBusy: false, loginError: '', sessionProblem: null, sessionRetrying: false, sessionRetryFailed: false, canRecheck: false, loginPage: null,
    account: '', password: '', heldOpen: false, heldOrders: [], heldReady: false, error: '', notice: '', lastReceipt: null, paymentMethod: 'cash', billOpen: false, page: 'checkout', cart: [], paid: '', receipts: [], uploads: [], uploadState: { pending: 0 }, ready: false, ...extra,
  };
  const state = Object.fromEntries(Object.entries(initial).map(([name, value]) => [name, { value }]));
  const calls = { load: 0, checks: 0 };
  const server = { login: async () => ({ user: null }) };
  const helpers = {
    checkSession: async () => { calls.checks++; return outcomes.shift(); },
    sessionRequest: async (_path, method) => method === 'POST' ? server.login() : { user: null },
    document: { querySelector: () => null }, history: { replaceState() {} }, nextTick: async () => {}, rememberSession: () => {}, load: async () => { calls.load++; },
  };
  const actions = new Function(...Object.keys(state), ...Object.keys(helpers), `${sessionCode}\nreturn { verifySession, leaveErrorPage, login, logout };`)(
    ...Object.values(state), ...Object.values(helpers));
  return { state, calls, server, ...actions, run: actions.verifySession };
}
/** 手動決定何時回應的檢查結果。 */
function pending() {
  let resolve;
  return { outcome: new Promise(done => { resolve = done; }), resolve };
}
const failed = { state: 'error', kind: '500' }, forbidden = { state: 'error', kind: '403' };

test('重試中按「回到登入頁」後，較慢的 5xx／403 結果不可換掉登入表單', async () => {
  for (const late of [failed, forbidden]) {
    const slow = pending();
    const { state, run, leaveErrorPage } = verifier([slow.outcome], { sessionProblem: '500', checking: false });
    const retry = run(true);
    await leaveErrorPage();
    const message = state.loginError.value;
    assert.equal(state.sessionRetrying.value, false);
    slow.resolve(late); await retry;
    assert.equal(state.sessionProblem.value, null);
    assert.equal(state.loginError.value, message);
    assert.equal(state.canRecheck.value, true);
  }
});
test('返回登入頁後可立刻再檢查，舊結果不可覆蓋新結果', async () => {
  const slow = pending();
  const { state, calls, run, leaveErrorPage } = verifier([slow.outcome, { state: 'ok', user: null }], { sessionProblem: '500', checking: false });
  const old = run(true);
  await leaveErrorPage();
  await run(true);
  assert.equal(calls.checks, 2);
  slow.resolve(failed); await old;
  assert.equal(state.sessionProblem.value, null);
  assert.equal(state.loginError.value, '');
});
test('送出登入後，先前的檢查結果一律作廢（登入成功或失敗）', async () => {
  for (const succeeds of [true, false]) {
    const slow = pending();
    const user = { id: 1, name: '測試', role: 'cashier' };
    const { state, server, run, leaveErrorPage, login } = verifier([slow.outcome, slow.outcome], { sessionProblem: '500', checking: false });
    const first = run(true);
    await leaveErrorPage();
    const second = run(true);
    server.login = async () => { if (succeeds) return { user }; throw new Error('登入失敗，請確認帳號與密碼。'); };
    await login();
    slow.resolve(failed); await Promise.all([first, second]);
    assert.equal(state.sessionProblem.value, null);
    assert.equal(state.sessionRetrying.value, false);
    assert.equal(state.user.value, succeeds ? user : null);
    assert.equal(state.loginError.value, succeeds ? '' : '登入失敗，請確認帳號與密碼。');
  }
});
test('登入送出中不啟動新的檢查', async () => {
  const { calls, run } = verifier([failed], { loginBusy: true, checking: false });
  await run(true);
  assert.equal(calls.checks, 0);
});
test('清除上次登入狀態後，進行中的檢查結果作廢', async () => {
  const slow = pending();
  const { state, run, logout } = verifier([slow.outcome], { checking: false, canRecheck: true });
  const retry = run(true);
  await logout();
  slow.resolve(failed); await retry;
  assert.equal(state.sessionProblem.value, null);
});

test('重試失敗保留錯誤頁，重試成功清除舊錯誤並載入收銀資料', async () => {
  const user = { id: 1, name: '測試', role: 'cashier' };
  const { state, run, calls } = verifier([{ state: 'error', kind: '500' }, { state: 'error', kind: '500' }, { state: 'ok', user }]);
  await run(); assert.equal(state.sessionProblem.value, '500'); assert.equal(state.sessionRetryFailed.value, false); assert.equal(state.checking.value, false);
  await run(true); assert.equal(state.sessionProblem.value, '500'); assert.equal(state.sessionRetryFailed.value, true);
  await run(true); assert.equal(state.sessionProblem.value, null); assert.equal(state.sessionRetryFailed.value, false);
  assert.equal(state.user.value, user); assert.equal(calls.load, 1);
});
test('收銀畫面已開啟時，任何檢查結果都不可換成錯誤頁或登入頁', async () => {
  const user = { id: 1 };
  const { state, run, calls } = verifier([{ state: 'error', kind: '500' }], { user, checking: false });
  await run(true);
  assert.equal(state.user.value, user); assert.equal(state.sessionProblem.value, null); assert.equal(calls.load, 0);
});

test('錯誤頁使用的淺深文字及按鈕配色達 4.5:1', async () => {
  const css = await readFile(new URL('../src/styles/tokens.css', import.meta.url), 'utf8');
  const light = {}, dark = {};
  for (const block of css.matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
    const target = block[1].includes('dark') ? dark : light;
    for (const item of block[2].matchAll(/--ac-([\w-]+):\s*(#[\da-fA-F]{6});/g)) target[item[1]] = item[2];
  }
  function luminance(hex) {
    const rgb = hex.slice(1).match(/../g).map(v => parseInt(v,16)/255).map(v => v <= .04045 ? v/12.92 : ((v+.055)/1.055)**2.4);
    return rgb[0]*.2126 + rgb[1]*.7152 + rgb[2]*.0722;
  }
  for (const tokens of [light, {...light,...dark}]) {
    for (const [fg,bg] of [['text','bg'],['text-muted','bg'],['danger','bg'],['warning','bg'],['warning','warning-bg'],['info','info-bg'],['text-muted','key'],['disabled-text','disabled-bg'],['on-primary','primary']]) {
      const values = [luminance(tokens[fg]),luminance(tokens[bg])].sort((a,b)=>b-a);
      assert.ok((values[0]+.05)/(values[1]+.05) >= 4.5, `${fg}/${bg}`);
    }
  }
});
