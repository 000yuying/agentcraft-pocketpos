<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { sessionRequest, type Cashier } from "./session";
const user = ref<Cashier | null>(null), checking = ref(true), loginBusy = ref(false);
const account = ref(""), password = ref(""), loginError = ref("");
async function login() {
  if (loginBusy.value) return;
  loginBusy.value = true; loginError.value = "";
  try {
    await sessionRequest("/pos-session");
    user.value = (await sessionRequest("/pos-session", "POST", { email: account.value.trim().toLowerCase(), password: password.value })).user;
    history.replaceState(null, "", "/"); await load();
  } catch (cause) { loginError.value = cause instanceof Error ? cause.message : "登入失敗。"; }
  finally { password.value = ""; loginBusy.value = false; }
}
async function logout() {
  loginError.value = ""; error.value = ""; notice.value = "";
  user.value = null; cart.value = []; paid.value = ""; receipts.value = []; ready.value = false;
  history.replaceState(null, "", "/login");
  try { await sessionRequest("/pos-session", "DELETE"); }
  catch { loginError.value = "已本機鎖定；後端登出未完成，請恢復連線後按「撤銷後端登入」。"; }
}
async function authorizeManager() {
  if (user.value?.role !== "manager") throw new Error("權限不足，僅店長可操作。");
  await sessionRequest("/pos-manager");
}
import {
  products,
  makeReceipt,
  type CartLine,
  type Product,
  type Receipt,
} from "./checkout";
import { readBackup, writeBackup } from "./backups";
import { readReceipts, saveReceipt, restoreReceipts } from "./receipts";
const cart = ref<CartLine[]>([]),
  paid = ref(""),
  receipts = ref<Receipt[]>([]),
  busy = ref(false),
  ready = ref(false),
  error = ref(""),
  notice = ref("");
const total = computed(() =>
  cart.value.reduce((sum, line) => sum + line.price * line.quantity, 0)
);
const money = (value: number) =>
  new Intl.NumberFormat("zh-TW", {
    style: "currency",
    currency: "TWD",
    maximumFractionDigits: 0,
  }).format(value);
function add(product: Product) {
  notice.value = "";
  const line = cart.value.find((item) => item.id === product.id);
  if (line) {
    if (line.quantity < 99) line.quantity++;
  } else cart.value.push({ ...product, quantity: 1 });
}
async function load() {
  try {
    receipts.value = await readReceipts();
    ready.value = true;
    error.value = "";
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : "本機儲存無法使用。";
  }
}
async function checkout() {
  if (!user.value || busy.value || !ready.value) return;
  busy.value = true;
  error.value = "";
  notice.value = "";
  try {
    if (!/^\d+$/.test(paid.value)) throw new Error("請輸入整數實收金額。");
    const receipt = makeReceipt(
      cart.value,
      Number(paid.value),
      crypto.randomUUID(),
      new Date().toISOString()
    );
    await saveReceipt(receipt);
    receipts.value.unshift(receipt);
    cart.value = [];
    paid.value = "";
    notice.value = `交易已儲存在此裝置，找零 ${money(receipt.change)}。`;
  } catch (cause) {
    error.value = cause instanceof Error ? cause.message : "交易未儲存。";
  } finally {
    busy.value = false;
  }
}
async function backup() {
  error.value = "";
  try {
    await authorizeManager();
    const rows = await readReceipts();
    const url = URL.createObjectURL(new Blob([writeBackup(rows)], { type: "application/json" }));
    const link = document.createElement("a");
    link.href = url; link.download = "pocketpos-receipts.json"; link.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
    notice.value = `已匯出 ${rows.length} 筆本機交易；匯出不代表已同步至後端。`;
  } catch (cause) { error.value = cause instanceof Error ? cause.message : "備份失敗。"; }
}
async function restore(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file || busy.value) return;
  busy.value = true; error.value = ""; notice.value = "";
  try {
    await authorizeManager();
    if (file.size > 5 * 1024 * 1024) throw new Error("備份超過 5 MiB。");
    const rows = readBackup(await file.text());
    const added = await restoreReceipts(rows);
    await load();
    notice.value = `還原完成，新增 ${added} 筆、略過 ${rows.length - added} 筆相同交易。`;
  } catch (cause) { error.value = cause instanceof Error ? cause.message : "還原失敗。"; }
  finally { busy.value = false; input.value = ""; }
}
onMounted(async () => {
  try { user.value = (await sessionRequest("/pos-session")).user; if (user.value) await load(); }
  catch { loginError.value = "請先啟動本機後端以驗證登入。"; }
  finally { checking.value = false; if (!user.value) history.replaceState(null, "", "/login"); }
});
</script>
<template>
  <header>
    <a href="#main" class="brand">PocketPOS <span>本機收銀</span></a
    ><span class="badge">離線交易驗證版</span>
  </header>
  <main v-if="checking"><p>正在驗證登入…</p></main>
  <main v-else-if="!user" class="panel">
    <h1>收銀員登入</h1>
    <p>開班需連上本機後端登入。請使用自行建立的帳號。</p>
    <p v-if="loginError" role="alert">{{ loginError }}</p>
    <form @submit.prevent="login">
      <label for="account">帳號</label><input id="account" v-model="account" required autocomplete="username" />
      <label for="password">密碼</label><input id="password" v-model="password" type="password" required autocomplete="current-password" />
      <button :disabled="loginBusy">登入</button>
    </form>
    <button @click="logout">撤銷後端登入</button>
  </main>
  <main v-else id="main">
    <p>{{ user.name }} · {{ user.role === "manager" ? "店長" : "收銀員" }} <button :disabled="busy" @click="logout">登出並鎖定</button></p>
    <section class="intro">
      <p class="eyebrow">POS-S003 / LOCAL CHECKOUT</p>
      <h1>從選商品到完成結帳。</h1>
      <p>
        使用示範商品練習現金結帳。交易只存在此瀏覽器的
        IndexedDB，尚未同步至正式後端；不處理真實金流或發票。
      </p>
    </section>
    <p v-if="error" role="alert" class="error">
      {{ error }} <button v-if="!ready" @click="load">重試本機儲存</button>
    </p>
    <p v-if="notice" role="status" class="success">{{ notice }}</p>
    <div class="layout">
      <section aria-labelledby="catalog-title" class="panel">
        <h2 id="catalog-title">商品</h2>
        <div class="products">
          <button
            v-for="product in products"
            :key="product.id"
            class="product"
            :disabled="busy"
            @click="add(product)"
          >
            <strong>{{ product.name }}</strong
            ><span>{{ money(product.price) }}</span
            ><small>加入購物車 ＋</small>
          </button>
        </div>
      </section>
      <section aria-labelledby="cart-title" class="panel">
        <h2 id="cart-title">購物車</h2>
        <p v-if="!cart.length">點選商品開始結帳。</p>
        <ul class="cart">
          <li v-for="line in cart" :key="line.id">
            <div>
              <strong>{{ line.name }}</strong>
              <p>{{ money(line.price) }} × {{ line.quantity }}</p>
            </div>
            <div class="actions">
              <button
                :disabled="busy"
                :aria-label="`減少${line.name}`"
                @click="
                  line.quantity > 1
                    ? line.quantity--
                    : cart.splice(cart.indexOf(line), 1)
                "
              >
                −</button
              ><button
                :disabled="busy || line.quantity >= 99"
                :aria-label="`增加${line.name}`"
                @click="line.quantity++"
              >
                ＋
              </button>
            </div>
          </li>
        </ul>
        <p class="total">
          <span>應收總額</span><strong>{{ money(total) }}</strong>
        </p>
        <form @submit.prevent="checkout">
          <label for="paid">現金實收（新臺幣整數）</label
          ><input
            id="paid"
            v-model="paid"
            :disabled="busy"
            inputmode="numeric"
            autocomplete="off"
            placeholder="例如 100"
          /><button class="primary" :disabled="busy || !ready || !cart.length">
            {{ busy ? "儲存交易中…" : "確認收款並儲存交易" }}
          </button>
        </form>
        <small>完成儲存後才清空購物車。結帳前請核對金額；本輪不含退款。</small>
      </section>
    </div>
    <section class="panel history" aria-labelledby="history-title">
      <div class="section-heading">
        <h2 id="history-title">此裝置交易紀錄</h2>
        <span>{{ receipts.length }} 筆</span>
      </div>
      <p>
        重新整理後可查閱已儲存交易。下載備份可在另一個瀏覽器還原；相同交易不重複匯入，衝突則整批取消。匯出及還原均不代表正式後端已收件。
      </p>
      <button v-if="user.role === 'manager'" :disabled="busy || !ready || !receipts.length" @click="backup">下載交易備份</button>
      <label v-if="user.role === 'manager'" for="restore">還原交易備份（最多 5 MiB）</label>
      <input v-if="user.role === 'manager'" id="restore" type="file" accept="application/json,.json" :disabled="busy || !ready" @change="restore" />
      <p v-if="ready && !receipts.length">尚無交易。</p>
      <article v-for="receipt in receipts" :key="receipt.id" class="receipt">
        <div>
          <strong>{{ money(receipt.total) }}</strong
          ><span>{{
            new Date(receipt.createdAt).toLocaleString("zh-TW")
          }}</span>
        </div>
        <p>
          {{
            receipt.lines
              .map((line) => `${line.name} × ${line.quantity}`)
              .join("、")
          }}
        </p>
        <p>
          實收 {{ money(receipt.paid) }} · 找零 {{ money(receipt.change) }} ·
          僅本機保存
        </p>
        <small>交易編號 {{ receipt.id }}</small>
      </article>
    </section>
  </main>
  <footer>PocketPOS · 獨立本機流程，正式同步與原生封裝待驗證。</footer>
</template>
<style>
:root {
  font-family: system-ui, -apple-system, sans-serif;
  color: #203039;
  background: #f2f5f4;
  font-synthesis: none;
  line-height: 1.65;
}
* {
  box-sizing: border-box;
}
body {
  margin: 0;
}
header {
  padding: 22px max(24px, calc((100vw - 1120px) / 2));
  display: flex;
  justify-content: space-between;
  gap: 16px;
  border-bottom: 1px solid #dbe4df;
  background: white;
}
.brand {
  font-weight: 800;
  font-size: 24px;
  color: #174e43;
  text-decoration: none;
}
.brand span {
  font-size: 14px;
  color: #64766e;
  margin-left: 12px;
}
.badge {
  align-self: center;
  border-radius: 20px;
  background: #e5f0e8;
  color: #285540;
  padding: 5px 12px;
  font-size: 13px;
}
main {
  max-width: 1168px;
  padding: 32px 24px;
  margin: auto;
}
.intro {
  max-width: 760px;
  margin-bottom: 30px;
}
.eyebrow {
  font-size: 12px;
  letter-spacing: 0.15em;
  color: #447565;
}
h1 {
  font-size: clamp(28px, 4vw, 42px);
  letter-spacing: -0.04em;
  line-height: 1.3;
  margin: 14px 0;
}
h2 {
  font-size: 20px;
  margin: 0 0 18px;
}
.layout {
  display: grid;
  grid-template-columns: 1.2fr 1fr;
  gap: 24px;
}
.panel {
  padding: 26px;
  background: white;
  border: 1px solid #dbe4df;
  border-radius: 18px;
}
.products {
  display: grid;
  gap: 14px;
}
.product {
  text-align: left;
  display: grid;
  grid-template-columns: 1fr auto;
  gap: 8px;
  background: #f6f9f7;
  padding: 22px;
}
.product small {
  grid-column: 1 / -1;
  color: #446e59;
}
button,
input {
  font: inherit;
  border: 1px solid #b5c8be;
  border-radius: 9px;
}
button {
  padding: 9px 14px;
  color: #244d3c;
  cursor: pointer;
  background: white;
}
button:hover {
  background: #eaf4ed;
}
button:focus-visible,
input:focus-visible,
a:focus-visible {
  outline: 3px solid #c28328;
  outline-offset: 3px;
}
button:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
input {
  padding: 12px;
  width: 100%;
  margin: 8px 0 16px;
}
.primary {
  background: #245d48;
  color: white;
  width: 100%;
  padding: 14px;
  margin-bottom: 14px;
}
.primary:hover {
  background: #164c38;
}
small {
  font-size: 12px;
  color: #65736a;
}
.cart {
  list-style: none;
  padding: 0;
  margin: 0;
}
.cart li {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  padding: 14px 0;
  border-bottom: 1px solid #edf0ec;
}
.cart p {
  margin: 4px 0;
}
.actions {
  display: flex;
  gap: 8px;
}
.actions button {
  min-width: 42px;
}
.total {
  display: flex;
  justify-content: space-between;
  font-size: 20px;
  margin: 24px 0;
}
.history {
  margin-top: 24px;
}
.section-heading {
  display: flex;
  justify-content: space-between;
}
.receipt {
  border-top: 1px solid #dbe4df;
  padding: 18px 0;
}
.receipt > div {
  display: flex;
  justify-content: space-between;
  gap: 16px;
}
.receipt p {
  margin: 6px 0;
}
.receipt small {
  overflow-wrap: anywhere;
}
.receipt span {
  font-size: 13px;
  color: #66796b;
}
.error,
.success {
  padding: 16px;
  border-radius: 10px;
}
.error {
  background: #fff0ec;
  color: #882d22;
}
.success {
  background: #dcefe3;
  color: #215237;
}
footer {
  text-align: center;
  padding: 24px;
  font-size: 12px;
  color: #637269;
}
@media (max-width: 720px) {
  header {
    padding: 16px;
    flex-wrap: wrap;
  }
  .brand span {
    display: none;
  }
  main {
    padding: 24px 16px;
  }
  .layout {
    grid-template-columns: 1fr;
  }
  .panel {
    padding: 20px;
  }
  .receipt > div {
    flex-direction: column;
    gap: 2px;
  }
}
</style>
