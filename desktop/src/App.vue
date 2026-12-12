<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref } from "vue";
import { sessionRequest, type Cashier } from "./session";
const user = ref<Cashier | null>(null), checking = ref(true), loginBusy = ref(false);
import { loadDemo, type Demo } from "./demo";
const demo = ref<Demo | null>(null);
const previousSession = ref(false);
try { previousSession.value = sessionStorage.getItem("pocketpos-pending-session") === "true"; } catch {}
function rememberSession(value: boolean) {
  previousSession.value = value;
  try {
    if (value) sessionStorage.setItem("pocketpos-pending-session", "true");
    else sessionStorage.removeItem("pocketpos-pending-session");
  } catch {}
}
const copyStatus = ref("");
async function copyDemoPassword() {
  if (!demo.value?.password) return;
  try { await navigator.clipboard.writeText(demo.value.password); copyStatus.value = "密碼已複製。"; }
  catch { copyStatus.value = "無法複製，請點選角色帶入帳密。"; }
}
const account = ref(""), password = ref(""), loginError = ref("");
async function login() {
  if (loginBusy.value) return;
  loginBusy.value = true; loginError.value = "";
  try {
    await sessionRequest("/pos-session");
    user.value = (await sessionRequest("/pos-session", "POST", { email: account.value.trim().toLowerCase(), password: password.value })).user;
    rememberSession(true);
    history.replaceState(null, "", "/"); await load();
  } catch (cause) { loginError.value = cause instanceof Error ? cause.message : "登入失敗。"; }
  finally { password.value = ""; loginBusy.value = false; }
}
async function logout() {
  loginError.value = ""; error.value = ""; notice.value = "";
  billOpen.value = false; page.value = "checkout"; user.value = null; cart.value = []; paid.value = ""; receipts.value = []; ready.value = false;
  history.replaceState(null, "", "/login");
  try { await sessionRequest("/pos-session", "DELETE"); rememberSession(false); }
  catch { loginError.value = "已本機鎖定；後端登出未完成，請恢復連線後按「清除上次登入狀態」。"; }
}
async function authorizeManager() {
  if (user.value?.role !== "manager") throw new Error("權限不足，僅店長可操作。");
  await sessionRequest("/pos-manager");
}
import {
  makeReceipt,
  type CartLine,
  type Product,
  type Receipt,
} from "./checkout";
import { products, categories, productPhoto } from "./catalog";
import "./styles/tokens.css";
import "./styles/app.css";
import { readBackup, writeBackup } from "./backups";
import { readReceipts, saveReceipt, restoreReceipts } from "./receipts";
const billOpen = ref(false), billPanel = ref<HTMLElement | null>(null), billTrigger = ref<HTMLButtonElement | null>(null);
const mobile = ref(matchMedia("(max-width:639px)").matches);
const mobileQuery = matchMedia("(max-width:639px)");
function resizeBill() { mobile.value = mobileQuery.matches; if (!mobile.value) billOpen.value = false; }
mobileQuery.addEventListener("change", resizeBill);
onUnmounted(() => mobileQuery.removeEventListener("change", resizeBill));
async function openBill() { billOpen.value = true; await nextTick(); billPanel.value?.querySelector<HTMLButtonElement>(".close-bill")?.focus(); }
function closeBill() { billOpen.value = false; billTrigger.value?.focus(); }
function billKeys(event: KeyboardEvent) {
  if (!mobile.value || !billOpen.value) return;
  if (event.key === "Escape") { event.preventDefault(); closeBill(); }
  if (event.key === "Tab") {
    const controls = Array.from(billPanel.value?.querySelectorAll<HTMLElement>("button:not(:disabled), input:not(:disabled)") || []);
    const first = controls[0], last = controls[controls.length - 1];
    if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last?.focus(); }
    else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first?.focus(); }
  }
}
const page = ref("checkout"), search = ref(""), category = ref("全部");
const online = ref(navigator.onLine);
const systemTheme = matchMedia("(prefers-color-scheme: dark)");
const theme = ref("light");
let manualTheme = false;
try { const saved = localStorage.getItem("pocketpos-theme"); manualTheme = saved === "dark" || saved === "light"; theme.value = manualTheme ? saved! : systemTheme.matches ? "dark" : "light"; } catch { theme.value = systemTheme.matches ? "dark" : "light"; }
document.documentElement.dataset.theme = theme.value;
function toggleTheme() {
  manualTheme = true; theme.value = theme.value === "dark" ? "light" : "dark";
  document.documentElement.dataset.theme = theme.value;
  try { localStorage.setItem("pocketpos-theme", theme.value); } catch { /* 儲存不可用時仍可切換。 */ }
}
function followTheme() { if (!manualTheme) { theme.value = systemTheme.matches ? "dark" : "light"; document.documentElement.dataset.theme = theme.value; } }
function updateOnline() { online.value = navigator.onLine; }
window.addEventListener("online", updateOnline); window.addEventListener("offline", updateOnline);
systemTheme.addEventListener("change", followTheme);
onUnmounted(() => { window.removeEventListener("online", updateOnline); window.removeEventListener("offline", updateOnline); systemTheme.removeEventListener("change", followTheme); });
const filteredProducts = computed(() => products.filter(product => (category.value === "全部" || product.category === category.value) && product.name.includes(search.value.trim())));
const changePreview = computed(() => /^\d+$/.test(paid.value) && Number.isSafeInteger(Number(paid.value)) && Number(paid.value) >= total.value ? money(Number(paid.value) - total.value) : "待輸入足額現金");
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
    closeBill();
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
  void loadDemo().then(value => { demo.value = value; });
  try { user.value = (await sessionRequest("/pos-session")).user; if (user.value) { rememberSession(true); await load(); } }
  catch { loginError.value = "請先啟動本機後端以驗證登入。"; }
  finally { checking.value = false; if (!user.value) history.replaceState(null, "", "/login"); }
});
</script>
<template>
  <p v-if="demo" class="demo-banner" role="status">這是示範環境，資料每 {{ demo.reset_minutes }} 分鐘重置；請勿輸入真實資料。</p>
  <main v-if="checking" class="login"><p role="status">正在驗證登入…</p></main>
  <main v-else-if="!user" class="login">
    <section class="login-card">
      <div class="brand"><b class="brand-mark">P</b><span>PocketPOS</span></div>
      <h1>收銀員登入</h1><p>開班前請連線，使用已建立的帳號登入。</p>
      <p v-if="loginError" role="alert" class="error">{{ loginError }}</p>
      <section v-if="demo" aria-label="示範帳號">
        <p>選擇角色即可帶入帳密。交易保存在目前瀏覽器。</p>
        <button v-for="item in demo.accounts" :key="item.email" type="button" class="text-button" :disabled="!demo.password" @click="account = item.email; password = demo.password ?? ''">
          {{ item.label }}：{{ item.role === 'manager' ? '收銀、交易紀錄、備份與還原' : '收銀與交易紀錄' }}
        </button>
        <button v-if="demo.password" type="button" class="text-button" @click="copyDemoPassword">複製密碼</button>
        <p v-else role="status">示範帳密尚未設定完成。</p>
        <p role="status">{{ copyStatus }}</p>
      </section>
      <form @submit.prevent="login">
        <label for="account">帳號</label><input id="account" v-model="account" required autocomplete="username" />
        <label for="password">密碼</label><input id="password" v-model="password" type="password" required autocomplete="current-password" />
        <button class="primary" :disabled="loginBusy">{{ loginBusy ? '登入中…' : '登入' }}</button>
      </form>
      <details v-if="previousSession">
        <summary>登入遇到問題</summary>
        <p id="revoke-help">離線登出後，恢復連線時可清除上次登入狀態。完成後會撤銷後端工作階段，需要重新登入；本機交易仍會保留。</p>
        <button class="text-button" aria-describedby="revoke-help" @click="logout">清除上次登入狀態</button>
      </details>
      <button class="login-theme" aria-label="切換深色模式" :aria-pressed="theme === 'dark'" @click="toggleTheme">{{ theme === 'dark' ? '☀' : '☾' }}</button>
    </section>
  </main>
  <div v-else class="workspace">
    <nav :inert="mobile && billOpen" class="rail" aria-label="主要導覽">
      <div class="brand rail-brand" aria-label="PocketPOS"><b class="brand-mark">P</b><span>PocketPOS</span></div>
      <button :aria-current="page === 'checkout' ? 'page' : undefined" @click="page = 'checkout'"><span aria-hidden="true">▦</span>收銀</button>
      <button :aria-current="page === 'history' ? 'page' : undefined" @click="page = 'history'"><span aria-hidden="true">▤</span>交易紀錄</button>
      <button v-if="user.role === 'manager'" :aria-current="page === 'backup' ? 'page' : undefined" @click="page = 'backup'"><span aria-hidden="true">⇩</span>備份還原</button>
      <button :disabled="busy" aria-label="登出並鎖定" @click="logout"><span aria-hidden="true">⇥</span>登出</button>
    </nav>
    <main class="content" :inert="mobile && billOpen">
      <header class="topbar">
        <h1>{{ page === 'checkout' ? '收銀台' : page === 'history' ? '交易紀錄' : '備份還原' }}</h1>
        <label v-if="page === 'checkout'" class="search">搜尋商品<input v-model="search" type="search" placeholder="輸入商品名稱" /></label>
        <span class="connection" :class="online ? 'connected' : 'offline'">{{ online ? '● 連線中' : '○ 離線中' }}</span>
        <span class="user">{{ user.name }}<small>{{ user.role === 'manager' ? '店長' : '收銀員' }}</small></span>
        <button aria-label="切換深色模式" :aria-pressed="theme === 'dark'" @click="toggleTheme">{{ theme === 'dark' ? '☀' : '☾' }}</button>
      </header>
      <p v-if="error && !billOpen" role="alert" class="error">{{ error }} <button v-if="!ready" @click="load">重試本機儲存</button></p>
      <p v-if="notice" role="status" class="success">{{ notice }}</p>
      <template v-if="page === 'checkout'">
        <div class="categories" aria-label="商品分類"><button v-for="item in categories" :key="item" :aria-pressed="category === item" @click="category = item">{{ item }}</button></div>
        <div class="catalog-scroll"><section class="products" aria-label="商品">
          <button v-for="product in filteredProducts" :key="product.id" class="product" :disabled="busy" @click="add(product)">
            <span class="photo"><img :src="productPhoto(product.id)" alt="" width="480" height="480" loading="lazy" decoding="async" /></span><strong>{{ product.name }}</strong><span class="price">{{ money(product.price) }}</span>
          </button>
        </section>
        <div v-if="!filteredProducts.length" class="empty"><h2>找不到商品</h2><p>請換個關鍵字，或查看全部分類。</p><button @click="search = ''; category = '全部'">查看全部商品</button></div></div>
      </template>
      <section v-else-if="page === 'history'" class="panel">
        <h2>此裝置交易 · {{ receipts.length }} 筆</h2>
        <div v-if="ready && !receipts.length" class="empty"><p>尚無交易，完成收款後可在這裡查閱。</p><button @click="page = 'checkout'">回收銀台開始第一筆</button></div>
        <article v-for="receipt in receipts" :key="receipt.id" class="receipt">
          <div class="row"><strong>{{ money(receipt.total) }}</strong><time :datetime="receipt.createdAt">{{ new Date(receipt.createdAt).toLocaleString('zh-TW') }}</time></div>
          <p>{{ receipt.lines.map(line => `${line.name} × ${line.quantity}`).join('、') }}</p>
          <p>實收 {{ money(receipt.paid) }} · 找零 {{ money(receipt.change) }}</p><span class="local-badge">僅本機保存</span>
          <small class="receipt-id">交易編號 {{ receipt.id }}</small>
        </article>
      </section>
      <section v-else-if="page === 'backup' && user.role === 'manager'" class="panel backup">
        <h2>交易備份與還原</h2>
        <p>每次操作需連線確認店長權限。下載備份可在另一個瀏覽器還原；相同交易不重複匯入，編號相同但內容不同則整批取消，不覆寫原紀錄。</p>
        <p>最多 5 MiB、10,000 筆。匯出及還原均不代表正式後端已收件。</p>
        <button :disabled="busy || !ready || !receipts.length" @click="backup">下載交易備份</button>
        <label for="restore">還原交易備份（最多 5 MiB）</label><input id="restore" type="file" accept="application/json,.json" :disabled="busy || !ready" @change="restore" />
        <p v-if="busy" role="status">正在還原交易，請稍候…</p>
      </section>
      <details class="about"><summary>關於此示範</summary><p>PocketPOS 本機收銀驗證版。交易僅存在此瀏覽器，尚未同步正式後端。不處理真實金流或發票；原生封裝、離線冷啟動與退款待驗證。</p></details>
    </main>
    <div v-if="mobile && billOpen" class="bill-backdrop" @click="closeBill"></div>
    <div v-if="page === 'checkout'" class="bill-summary" :inert="billOpen"><span v-if="cart.length">{{ cart.reduce((sum, line) => sum + line.quantity, 0) }} 件 · <strong>合計 {{ money(total) }}</strong></span><span v-else>尚未加入商品</span><button ref="billTrigger" class="primary" :disabled="!cart.length" @click="openBill">查看帳單</button></div>
    <aside ref="billPanel" :class="{ 'is-open': billOpen }" :role="mobile ? 'dialog' : undefined" :aria-modal="mobile && billOpen ? true : undefined" @keydown="billKeys" v-if="page === 'checkout'" class="bill" aria-labelledby="bill-title">
      <button class="close-bill" @click="closeBill">關閉帳單</button>
      <div class="row"><h2 id="bill-title">本筆帳單</h2><span>{{ cart.reduce((sum, line) => sum + line.quantity, 0) }} 件</span></div>
      <div class="cart-scroll"><p v-if="!cart.length" class="empty">帳單還是空的<br />點選左方商品開始結帳。</p>
      <ul class="cart"><li v-for="line in cart" :key="line.id">
        <div class="row"><strong>{{ line.name }}</strong><strong>{{ money(line.price * line.quantity) }}</strong></div>
        <div class="row"><small>{{ money(line.price) }}／份</small><div class="actions">
          <button :disabled="busy" :aria-label="`減少${line.name}`" @click="line.quantity > 1 ? line.quantity-- : cart.splice(cart.indexOf(line), 1)">−</button><span>{{ line.quantity }}</span>
          <button :disabled="busy || line.quantity >= 99" :aria-label="`增加${line.name}`" @click="line.quantity++">＋</button>
        </div></div>
      </li></ul></div>
      <p v-if="mobile && billOpen && error" role="alert" class="error">{{ error }}</p>
      <div class="payment"><p class="total row"><span>合計</span><strong>{{ money(total) }}</strong></p>
        <form @submit.prevent="checkout">
          <label for="paid">現金實收（新臺幣整數）</label><input id="paid" v-model="paid" :disabled="busy" inputmode="numeric" autocomplete="off" placeholder="輸入實收金額" />
          <div class="quick"><button v-for="amount in [0, 100, 500, 1000]" :key="amount" type="button" :disabled="busy" @click="paid = String(amount || total)">{{ amount ? `$${amount}` : '剛好' }}</button></div>
          <p class="row change" :class="changePreview === '待輸入足額現金' ? 'pending' : 'sufficient'"><span>找零</span><strong>{{ changePreview === '待輸入足額現金' ? changePreview : `足額 · ${changePreview}` }}</strong></p>
          <button class="primary" :disabled="busy || !ready || !cart.length">{{ busy ? '儲存交易中…' : `收款 ${money(total)}` }}</button>
        </form><small>完成儲存後才清空帳單，收款前請核對金額。</small>
      </div>
    </aside>
  </div>
</template>
