import test from "node:test";
import assert from "node:assert/strict";
import { expectUser, sessionRequest } from "../src/session.ts";

test("登入傳送同源 Cookie 及每次讀取的新 CSRF，不保存密碼", async () => {
  const oldFetch = globalThis.fetch;
  globalThis.document = { cookie: "XSRF-TOKEN=first%20token" };
  const requests = [];
  globalThis.fetch = async (path, options) => {
    requests.push({ path, options });
    return { ok: true, json: async () => ({ user: { role: "cashier" } }) };
  };
  try {
    await sessionRequest("/pos-session", "POST", { email: "test", password: "test-password-only" });
    document.cookie = "XSRF-TOKEN=rotated";
    await sessionRequest("/pos-session", "DELETE");
    assert.equal(requests[0].options.headers["X-XSRF-TOKEN"], "first token");
    assert.equal(requests[1].options.headers["X-XSRF-TOKEN"], "rotated");
    assert.equal(requests[0].options.credentials, "same-origin");
    assert.equal(requests[0].options.cache, "no-store");
    assert.equal(requests[1].options.body, undefined);
  } finally { globalThis.fetch = oldFetch; delete globalThis.document; }
});

for (const [status, message] of [[401, /重新登入/], [419, /已過期/], [422, /輸入格式/], [502, /本機服務/], [403, /權限不足/], [429, /稍後再試/]]) {
  test(`驗證錯誤 ${status} 轉為可顯示訊息`, async () => {
    const oldFetch = globalThis.fetch;
    globalThis.document = { cookie: "" };
    globalThis.fetch = async () => ({ ok: false, status });
    try { await assert.rejects(sessionRequest("/pos-session"), message); }
    finally { globalThis.fetch = oldFetch; delete globalThis.document; }
  });
}

test("登入後的請求附上畫面上的使用者，登入與登出除外", async () => {
  const oldFetch = globalThis.fetch;
  globalThis.document = { cookie: "" };
  const sent = [];
  globalThis.fetch = async (path, options) => { sent.push(options.headers["X-Pos-User"]); return { ok: true, json: async () => ({}) }; };
  try {
    expectUser(7);
    await sessionRequest("/pos-transactions", "POST", {});
    await sessionRequest("/pos-session", "DELETE");
    expectUser(null);
    await sessionRequest("/pos-transactions");
    assert.deepEqual(sent, ["7", undefined, undefined]);
  } finally { expectUser(null); globalThis.fetch = oldFetch; delete globalThis.document; }
});
