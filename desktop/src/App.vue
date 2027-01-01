<script setup lang="ts">
import { Archive, ClipboardCheck, Banknote, Check, CreditCard, Delete, LayoutGrid, LogOut, Minus, Moon, Plus, ReceiptText, Search, Smartphone, Sun, Wifi, WifiOff, X } from "@lucide/vue";
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import { roleLabels, expectUser, SessionError, sessionRequest, type Cashier } from "./session";
import ListSkeleton from "./components/ListSkeleton.vue";
import UiState from "./components/ui/UiState.vue";
import UiDialog from "./components/ui/UiDialog.vue";
import { assertEmptyCart, pendingHeldNotice, readHeldOrders, saveHeldOrder, takeHeldOrder, type HeldOrder } from "./heldOrders";
import ShiftClose from "./components/ShiftClose.vue";
import TransactionHistory from "./components/TransactionHistory.vue";
import LoginPage from "./components/LoginPage.vue";
import { publishCustomerDisplay } from "./customerDisplay";
import ErrorPage from "./components/ErrorPage.vue";
import { checkSession } from "./sessionCheck";
const user = ref<Cashier | null>(null), checking = ref(true), loginBusy = ref(false);
import { loadDemo, type Demo } from "./demo";
const demo = ref<Demo | null>(null);
// 立即生效，登入後的第一個請求就會帶上使用者。
watch(user, () => expectUser(user.value?.id ?? null), { flush: "sync" });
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
// 登入狀態檢查的錯誤只在尚未登入時出現，收銀畫面開啟後不會被錯誤頁取代。
const sessionProblem = ref<"500" | "403" | null>(null), sessionRetrying = ref(false), sessionRetryFailed = ref(false), canRecheck = ref(false);
const loginPage = ref<InstanceType<typeof LoginPage> | null>(null);
function focusWorkspace() {
  const heading = document.querySelector<HTMLElement>(".topbar h1");
  if (heading) { heading.tabIndex = -1; heading.focus(); }
}
// 只有最後一次檢查的結果有效：使用者返回、登入、登出或重新檢查後，較舊的結果一律丟棄。
let sessionSequence = 0;
function discardSessionCheck() { sessionSequence++; sessionRetrying.value = false; sessionRetryFailed.value = false; }
async function verifySession(retry = false) {
  if (sessionRetrying.value || loginBusy.value) return;
  const sequence = ++sessionSequence;
  if (retry) { sessionRetrying.value = true; sessionRetryFailed.value = false; }
  const outcome = await checkSession();
  if (sequence !== sessionSequence) return;
  sessionRetrying.value = false;
  // 收銀畫面開啟後，任何檢查結果都不可把它換掉。
  if (user.value) return;
  checking.value = false;
  if (outcome.state === "error") {
    sessionRetryFailed.value = retry && sessionProblem.value === outcome.kind;
    sessionProblem.value = outcome.kind;
    loginError.value = ""; canRecheck.value = false;
    return;
  }
  sessionProblem.value = null;
  loginError.value = outcome.state === "notice" ? outcome.message : "";
  canRecheck.value = outcome.state === "notice" && outcome.retry;
  if (outcome.state === "ok") user.value = outcome.user;
  if (!user.value) {
    history.replaceState(null, "", "/login");
    // 原本在錯誤頁，換到登入頁時接住焦點。
    if (retry && !canRecheck.value) { await nextTick(); loginPage.value?.focusTitle(); }
    else if (retry) { await nextTick(); loginPage.value?.focusRetry(); }
    return;
  }
  rememberSession(true);
  if (retry) { await nextTick(); focusWorkspace(); }
  await load();
}
async function leaveErrorPage() {
  discardSessionCheck();
  sessionProblem.value = null;
  loginError.value = "尚未確認登入狀態，可重新確認或直接登入。"; canRecheck.value = true;
  history.replaceState(null, "", "/login");
  await nextTick(); loginPage.value?.focusTitle();
}
async function login() {
  if (loginBusy.value) return;
  loginBusy.value = true; loginError.value = "";
  discardSessionCheck();
  try {
    await sessionRequest("/pos-session");
    user.value = (await sessionRequest("/pos-session", "POST", { email: account.value.trim().toLowerCase(), password: password.value })).user;
    rememberSession(true);
    canRecheck.value = false; sessionProblem.value = null;
    history.replaceState(null, "", "/"); await load();
  } catch (cause) { loginError.value = cause instanceof Error ? cause.message : "登入失敗。"; }
  finally { password.value = ""; loginBusy.value = false; }
}
async function logout() {
  discardSessionCheck();
  const waiting = uploadState.value.pending;
  heldOpen.value = false; heldOrders.value = []; heldReady.value = false;
  loginError.value = ""; canRecheck.value = false; error.value = ""; notice.value = "";
  lastReceipt.value = null; paymentMethod.value = "cash"; billOpen.value = false; page.value = "checkout"; user.value = null; cart.value = []; paid.value = ""; receipts.value = []; uploads.value = []; ready.value = false;
  if (waiting) loginError.value = `還有 ${waiting} 筆交易待上傳，已保存在此裝置；用同一個帳號登入後會自動補傳。`;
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
import { readReceipts, readUploads, restoreReceipts, saveReceipt, saveUpload } from "./receipts";
import type { CurrentShift, ShiftResult } from "./shifts";
import { newUpload, uploadLabel, uploadPending, uploadSummary, type Upload, type UploadStop } from "./uploads";
const billOpen = ref(false), billPanel = ref<HTMLElement | null>(null), billTrigger = ref<HTMLButtonElement | null>(null);
const mobile = ref(matchMedia("(max-width:639px)").matches);
const mobileQuery = matchMedia("(max-width:639px)");
function resizeBill() { mobile.value = mobileQuery.matches; if (!mobile.value) billOpen.value = false; }
mobileQuery.addEventListener("change", resizeBill);
onUnmounted(() => mobileQuery.removeEventListener("change", resizeBill));
async function openBill() { billOpen.value = true; await nextTick(); billPanel.value?.querySelector<HTMLButtonElement>(".close-bill")?.focus(); }
async function closeBill() { billOpen.value = false; await nextTick(); billTrigger.value?.focus(); }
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
import { keypadInput, changeState, availableMethod, paymentOptions, type PaymentMethod } from "./payment";
const paymentMethod = ref<PaymentMethod>("cash");
const lastReceipt = ref<Receipt | null>(null);
const methods = computed(() => paymentOptions(online.value));
const change = computed(() => changeState(total.value, paid.value, paymentMethod.value));
const keys = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "00", "0", "⌫"];
const quantity = (id: string) => cart.value.find(line => line.id === id)?.quantity ?? 0;
const historySource = ref<"server" | "local">("server");
const page = ref("checkout"), search = ref(""), category = ref("全部");
const online = ref(navigator.onLine);
const theme = ref("light");
try { theme.value = localStorage.getItem("pocketpos-theme") === "dark" ? "dark" : "light"; } catch {}
document.documentElement.dataset.theme = theme.value;
function toggleTheme() {
  theme.value = theme.value === "dark" ? "light" : "dark";
  document.documentElement.dataset.theme = theme.value;
  try { localStorage.setItem("pocketpos-theme", theme.value); } catch { /* 儲存不可用時仍可切換。 */ }
}
const reconnected = ref(false);
const pageTitle = ref<HTMLElement | null>(null), searchInput = ref<HTMLInputElement | null>(null);
// 提示或空狀態的按鈕按下後會消失，焦點要交給仍在畫面上的元素。
async function dismissReconnected() { reconnected.value = false; await nextTick(); pageTitle.value?.focus(); }
async function showAllProducts() { search.value = ""; category.value = "全部"; await nextTick(); searchInput.value?.focus(); }
function updateOnline() { if (!online.value && navigator.onLine) reconnected.value = true; if (!navigator.onLine) reconnected.value = false; online.value = navigator.onLine; paymentMethod.value = availableMethod(paymentMethod.value, online.value); }
window.addEventListener("online", updateOnline); window.addEventListener("offline", updateOnline);

onUnmounted(() => { window.removeEventListener("online", updateOnline); window.removeEventListener("offline", updateOnline); });
const filteredProducts = computed(() => products.filter(product => (category.value === "全部" || product.category === category.value) && product.name.includes(search.value.trim())));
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
publishCustomerDisplay(() => ({ signedIn: !!user.value, cart: cart.value, paid: paid.value, method: paymentMethod.value, receipt: lastReceipt.value }));
function add(product: Product) {
  notice.value = ""; lastReceipt.value = null;
  const line = cart.value.find((item) => item.id === product.id);
  if (line) {
    if (line.quantity < 99) line.quantity++;
  } else cart.value.push({ ...product, quantity: 1 });
}
const heldOrders = ref<HeldOrder[]>([]), heldReady = ref(false), heldOpen = ref(false), heldError = ref("");
const heldLoading = ref(false), heldLoadError = ref("");
const cancelHeld = ref<string | null>(null);
async function loadHeld() {
  if (heldLoading.value || busy.value) return;
  heldLoading.value = true; heldLoadError.value = "";
  try { heldOrders.value = await readHeldOrders(); heldReady.value = true; }
  catch (cause) { heldLoadError.value = cause instanceof Error ? cause.message : "讀取掛單失敗。"; }
  finally { heldLoading.value = false; }
}
async function showHeld() { heldOpen.value = true; cancelHeld.value = null; await loadHeld(); }
async function holdCart() {
  if (busy.value || heldLoading.value || !cart.value.length || !heldReady.value) return;
  busy.value = true; error.value = ""; notice.value = "";
  try {
    const order = { id: crypto.randomUUID(), createdAt: new Date().toISOString(), lines: cart.value.map(line => ({ ...line })) };
    await saveHeldOrder(order);
    heldOrders.value.unshift(order); cart.value = []; paid.value = ""; lastReceipt.value = null; paymentMethod.value = "cash";
    notice.value = "帳單已掛單，僅保存在此裝置。";
  } catch (cause) { error.value = cause instanceof Error ? cause.message : "掛單未儲存。"; }
  finally { busy.value = false; }
}
async function retrieveHeld(id: string, cancel = false) {
  if (busy.value || heldLoading.value || !heldReady.value) return;
  busy.value = true; heldError.value = "";
  try {
    if (!cancel) assertEmptyCart(cart.value);
    const row = await takeHeldOrder(id);
    heldOrders.value = heldOrders.value.filter(order => order.id !== id);
    cancelHeld.value = null;
    if (!cancel) {
      cart.value = row.lines; paid.value = ""; paymentMethod.value = "cash"; lastReceipt.value = null;
      page.value = "checkout"; heldOpen.value = false;
    }
    notice.value = cancel ? "掛單已取消。" : "已取回掛單，請核對帳單後繼續結帳。";
  } catch (cause) { heldError.value = cause instanceof Error ? cause.message : "掛單操作失敗。"; }
  finally { busy.value = false; }
}
const receiptsLoading = ref(false), receiptsFailed = ref(false);
async function load() {
  if (receiptsLoading.value) return;
  receiptsLoading.value = true;
  await loadHeld();
  try {
    receipts.value = await readReceipts();
    ready.value = true;
    receiptsFailed.value = false;
    error.value = "";
  } catch (cause) {
    receiptsFailed.value = true;
    error.value = cause instanceof Error ? cause.message : "本機儲存無法使用。";
  } finally { receiptsLoading.value = false; }
}
const uploads = ref<Upload[]>([]), uploading = ref(false), uploadStop = ref<UploadStop>(null), uploadedCount = ref(0);
const uploadState = computed(() => uploadSummary(uploads.value, user.value?.email ?? ""));
const uploadOf = (id: string) => uploadLabel(uploads.value.find((row) => row.receiptId === id));
const uploadNote = computed(() => {
  const { pending, rejected } = uploadState.value;
  if (!pending) return rejected ? `${rejected} 筆無法上傳，請到交易紀錄查看` : "交易會自動上傳";
  if (uploadStop.value === "login") return `${pending} 筆待上傳，請重新登入`;
  return uploading.value ? `正在上傳 ${pending} 筆交易…` : `${pending} 筆待上傳`;
});
// 上傳不影響收銀：交易一定先存在本機，失敗就留在待上傳，稍後再試。
let uploadAgain = false;
async function upload() {
  const account = user.value?.email;
  if (!account || !ready.value || !online.value) return;
  if (uploading.value) { uploadAgain = true; return; }
  uploading.value = true;
  const active = () => user.value?.email === account;
  try {
    do {
      uploadAgain = false;
      const rows = await readUploads();
      if (!active()) return;
      uploads.value = rows;
      if (!uploadState.value.pending) { uploadStop.value = null; continue; }
      // 其他分頁存下的交易不在這個分頁的清單裡，重新讀取才補傳得到。
      if (rows.some((row) => row.state === "pending" && !receipts.value.some((receipt) => receipt.id === row.receiptId))) {
        const saved = await readReceipts();
        if (!active()) return;
        receipts.value = saved;
      }
      uploadStop.value = await uploadPending({
        account, active, receipts: receipts.value, uploads: rows,
        send: (body) => sessionRequest("/pos-transactions", "POST", body),
        save: async (row) => {
          await saveUpload(row);
          if (active()) uploads.value = uploads.value.map((item) => (item.receiptId === row.receiptId ? row : item));
          if (row.state === "uploaded") uploadedCount.value++;
          // 被拒絕通常是班次已在別處日結，重新讀取才不會讓後面的交易也被拒絕。
          if (row.state === "rejected") void loadShift();
        },
      });
    } while (uploadAgain && active());
  } catch { uploadStop.value = "connection"; }
  finally { uploading.value = false; if (uploadAgain) { uploadAgain = false; void upload(); } }
}
watch([ready, online], () => { if (!online.value) uploadedCount.value = 0; void upload(); });
const uploadTimer = setInterval(() => { if (uploadState.value.pending && uploadStop.value !== "login") void upload(); }, 30000);
onUnmounted(() => clearInterval(uploadTimer));
/** undefined 是尚未讀到，null 是確定沒有開班。 */
const shift = ref<CurrentShift | null>(), shiftError = ref(""), shiftResult = ref<ShiftResult | null>(null);
/** 開班或日結送出期間暫停收款與登出，避免交易記到錯的班次、結果落到下一位使用者。 */
const shiftBusy = ref(false);
const lockShift = (busy: boolean) => { shiftBusy.value = busy; };
/** 日結已送出但沒收到結果的班次；確認前不收款，避免交易記到已日結的班次而被拒絕。 */
const closingId = ref<number | null>(null);
/** 沒有權限或登入過期時，重試也不會成功。 */
const shiftDenied = ref(false);
const confirmClose = (id: number) => { closingId.value = id; void loadShift(); };
// 開班或日結後，較早送出的查詢結果已過時，不採用。
let shiftVersion = 0;
function saveShift(next: CurrentShift | null, result: ShiftResult | null) {
  shiftVersion++;
  closingId.value = null;
  if (user.value) { shift.value = next; shiftResult.value = result; shiftError.value = ""; }
}
let shiftLoading: Promise<void> | null = null, shiftAgain = false;
/** 查詢途中又要求更新時再查一次，避免停在補傳完成前的舊金額。 */
function loadShift(): Promise<void> {
  if (!user.value || !online.value) return Promise.resolve();
  if (shiftLoading) { shiftAgain = true; return shiftLoading; }
  shiftLoading = (async () => {
    try { do { shiftAgain = false; await fetchShift(); } while (shiftAgain); }
    finally { shiftLoading = null; }
  })();
  return shiftLoading;
}
async function fetchShift() {
  const account = user.value?.email, version = shiftVersion;
  if (!account) return;
  const current = () => user.value?.email === account && version === shiftVersion;
  try {
    const body = await sessionRequest("/pos-shifts/current");
    const closing = closingId.value;
    if (closing && body.shift?.id !== closing) {
      const result = await sessionRequest(`/pos-shifts/${closing}/close`);
      await sessionRequest(`/pos-shifts/${closing}/end`, "POST");
      if (current()) { shiftDenied.value = false; saveShift(body.shift, result); }
      return;
    }
    if (current()) { closingId.value = null; shiftDenied.value = false; shift.value = body.shift; shiftError.value = ""; }
  } catch (cause) {
    if (current()) shiftDenied.value = cause instanceof SessionError && [401, 403, 419].includes(cause.status);
    if (current()) shiftError.value = cause instanceof SessionError && cause.status === 403 ? "這個帳號不能開班與日結，請使用收銀員或店長帳號。" : cause instanceof Error ? cause.message : "讀取班次失敗。";
  }
}
watch([ready, online], () => { if (!ready.value) { shift.value = undefined; shiftError.value = ""; shiftResult.value = null; closingId.value = null; shiftDenied.value = false; } else void loadShift(); });
watch(page, () => { if (page.value === "close") void loadShift(); });
// 讀不到班次或日結結果未確認時，持續重試。
const shiftTimer = setInterval(() => {
  if (!shiftBusy.value && !shiftLoading && !shiftDenied.value && (closingId.value || (shift.value === undefined && shiftError.value))) void loadShift();
}, 5000);
onUnmounted(() => clearInterval(shiftTimer));
watch(uploading, () => { if (!uploading.value && page.value === "close") void loadShift(); });
async function checkout() {
  if (!user.value || busy.value || !ready.value || paymentMethod.value !== "cash") return;
  if (shiftBusy.value) { error.value = "正在開班或日結，完成後再收款。"; return; }
  if (closingId.value) { error.value = shiftDenied.value ? "無法確認日結是否完成，請重新登入後再收款。" : "正在確認日結是否完成，確認後才能收款。"; return; }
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
    // 剛登入、班次還在讀取時稍候，避免漏記；逾時就先收錢，不擋結帳。
    if (shift.value === undefined && shiftLoading) await Promise.race([shiftLoading, new Promise((done) => setTimeout(done, 2000))]);
    const waiting = newUpload(receipt, user.value, shift.value?.id);
    await saveReceipt(receipt, waiting);
    receipts.value.unshift(receipt);
    uploads.value.push(waiting);
    lastReceipt.value = receipt;
    cart.value = [];
    paid.value = "";
    closeBill();
    notice.value = `交易已儲存在此裝置，找零 ${money(receipt.change)}。`;
    void upload();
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
  await verifySession();
});
</script>
<template>
  <p v-if="demo" class="demo-banner" aria-live="polite">這是示範環境，資料每 {{ demo.reset_minutes }} 分鐘重置；請勿輸入真實資料。</p>
  <main v-if="checking" class="login"><p aria-live="polite">正在驗證登入…</p></main>
  <ErrorPage v-else-if="sessionProblem && !user" :kind="sessionProblem" :dark="theme === 'dark'" :retrying="sessionRetrying" :retry-failed="sessionRetryFailed" home-label="回到登入頁" @theme="toggleTheme" @retry="verifySession(true)" @home="leaveErrorPage" />
  <LoginPage v-else-if="!user" ref="loginPage" :dark="theme === 'dark'" :error="loginError" :can-retry="canRecheck" :retrying="sessionRetrying" @retry="verifySession(true)" @theme="toggleTheme" @clear-password="password = ''">
      <p>開班前請連線，使用已建立的帳號登入。</p>
      <section v-if="demo" aria-label="示範帳號">
        <p>選擇角色即可帶入帳密。交易保存在目前瀏覽器。</p>
        <button v-for="item in demo.accounts" :key="item.email" type="button" class="text-button" :disabled="!demo.password" @click="account = item.email; password = demo.password ?? ''">
          {{ item.label }}：{{ item.role === 'manager' ? '收銀、交易紀錄、備份與還原' : '收銀與交易紀錄' }}
        </button>
        <button v-if="demo.password" type="button" class="text-button" @click="copyDemoPassword">複製密碼</button>
        <p v-else aria-live="polite">示範帳密尚未設定完成。</p>
        <p aria-live="polite">{{ copyStatus }}</p>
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
  </LoginPage>
  <div v-else class="workspace" :class="{ 'closing-workspace': page === 'close' }">
    <nav :inert="mobile && billOpen" class="rail" aria-label="主要導覽">
      <div class="brand rail-brand" aria-label="PocketPOS"><svg class="logo" width="44" height="44" viewBox="0 0 48 48" role="img" aria-label="PocketPOS"><rect x="5" y="17" width="38" height="26" rx="9" fill="var(--ac-primary)"/><circle cx="24" cy="15" r="10" fill="var(--ac-logo-coin)"/><path d="M14.2 17a10 10 0 0 0 19.6 0z" fill="var(--ac-logo-coin-shade)"/></svg></div>
      <button :aria-current="page === 'checkout' ? 'page' : undefined" @click="page = 'checkout'"><LayoutGrid :stroke-width="1.8" aria-hidden="true" :size="22"/>收銀</button>
      <button :aria-current="page === 'history' ? 'page' : undefined" @click="page = 'history'"><ReceiptText :stroke-width="1.8" aria-hidden="true" :size="22"/>交易紀錄</button>
      <button :aria-current="page === 'close' ? 'page' : undefined" @click="page = 'close'"><ClipboardCheck :stroke-width="1.8" aria-hidden="true" :size="22"/>日結</button>
      <button v-if="user.role === 'manager'" :aria-current="page === 'backup' ? 'page' : undefined" @click="page = 'backup'"><Archive :stroke-width="1.8" aria-hidden="true" :size="22"/>備份還原</button>
      <button :disabled="busy" @click="showHeld">掛單清單（{{ heldReady ? heldOrders.length : '—' }}）</button>
      <span class="role-badge">{{ roleLabels[user.role] }}</span>
      <button :disabled="busy || shiftBusy" aria-label="登出並鎖定" @click="logout"><LogOut :stroke-width="1.8" aria-hidden="true" :size="22"/>登出</button>
    </nav>
    <main class="content" :inert="mobile && billOpen">
      <header class="topbar">
        <h1 ref="pageTitle" tabindex="-1">{{ page === 'checkout' ? '收銀台' : page === 'history' ? '交易紀錄' : page === 'close' ? '交班日結' : '備份還原' }}</h1>
        <span class="connection" :class="online ? 'connected' : 'offline'" aria-live="polite"><component :is="online ? Wifi : WifiOff" :size="16" :stroke-width="1.8" aria-hidden="true" />{{ online ? '已連線' : '離線中' }}</span>
        <span v-if="online" class="network-note">{{ uploadNote }}</span>
        <label v-if="page === 'checkout'" class="search"><Search :stroke-width="1.8" aria-hidden="true" :size="22"/><input ref="searchInput" v-model="search" aria-label="搜尋商品" type="search" placeholder="搜尋商品" /></label>
        <span class="user">{{ user.name }}<small>{{ roleLabels[user.role] }}</small></span>
        <button aria-label="切換深色模式" :aria-pressed="theme === 'dark'" @click="toggleTheme"><component :is="theme==='dark' ? Sun : Moon" :stroke-width="1.8" aria-hidden="true" /></button>
      </header>
      <section v-if="!online || reconnected" class="network-banner" :class="online ? 'is-online' : 'is-offline'" role="status">
        <component :is="online ? Wifi : WifiOff" :size="20" :stroke-width="1.8" aria-hidden="true" />
        <div><strong>{{ online ? '瀏覽器已恢復連線' : '離線中 · 只能收現金' }}</strong><p v-if="online">{{ uploadState.pending ? uploadNote : uploadedCount ? `斷線期間的交易已補傳（${uploadedCount} 筆）。` : '沒有待上傳的交易。' }}</p><p v-else><span class="banner-detail">交易先存在此裝置，恢復連線後自動補傳。</span>請勿重新整理<span class="banner-detail">；備份與還原需連線驗權</span>。</p></div>
        <button v-if="online" @click="dismissReconnected">知道了</button>
      </section>
      <p v-if="error && !billOpen" role="alert" class="error">{{ error }} <button v-if="!ready || receiptsFailed" @click="load">重試本機儲存</button></p>
      <p v-if="notice" role="status" class="success">{{ notice }}</p>
      <p v-if="heldReady && heldOrders.length" class="held-notice" role="status">{{ pendingHeldNotice(heldOrders.length) }} <button :disabled="busy" @click="showHeld">去結帳或取消</button></p>
      <p v-if="!heldReady && heldLoading" class="held-loading" role="status">正在讀取掛單…</p>
      <p v-else-if="!heldReady && heldLoadError" class="error" role="alert">{{ heldLoadError }} <button :disabled="busy" @click="loadHeld">重試讀取掛單</button></p>
      <p v-if="page === 'checkout' && shift === null" class="held-notice shift-notice" role="status">尚未開班，現在結帳不會計入日結。 <button @click="page = 'close'">去開班</button></p>
      <p v-else-if="page === 'checkout' && shift === undefined && shiftError && !shiftDenied" class="held-notice shift-notice" role="status">無法確認班次，現在結帳可能不會計入日結；系統會持續重試。</p>
      <template v-if="page === 'checkout'">
        <div class="categories" aria-label="商品分類"><button v-for="item in categories" :key="item" :aria-pressed="category === item" @click="category = item">{{ item }} <span>{{ item === "全部" ? products.length : products.filter(p => p.category === item).length }}</span></button></div>
        <div class="catalog-scroll"><section class="products" aria-label="商品">
          <button v-for="product in filteredProducts" :key="product.id" :class="['product', { added: quantity(product.id) > 0 }]" :aria-label="`${product.name}，${money(product.price)}${quantity(product.id) ? `，已加入 ${quantity(product.id)} 份` : ''}`" :disabled="busy" @click="add(product)">
            <span class="photo"><img :src="productPhoto(product.id)" alt="" width="480" height="480" loading="lazy" decoding="async" /></span><span class="product-info"><strong>{{ product.name }}</strong><span class="price">{{ money(product.price) }}</span></span><span v-if="quantity(product.id)" class="quantity-badge" aria-hidden="true">{{ quantity(product.id) }}</span>
          </button>
        </section>
        <UiState v-if="!filteredProducts.length" kind="empty" title="找不到商品" description="請換個關鍵字，或查看全部分類。" action="查看全部商品" @action="showAllProducts" /></div>
      </template>
      <ShiftClose v-else-if="page === 'close'" v-model:result="shiftResult" :shift="shift" :error="shiftError" :online="online" :pending="uploadState.pending" :rejected="uploadState.rejected" :held="heldOrders.length" :uploading="uploading" :lock="lockShift" :save="saveShift" :uncertain="confirmClose" @refresh="loadShift" @upload="upload" @held="showHeld" @checkout="page = 'checkout'" />
      <section v-else-if="page === 'history'" class="panel">
        <div class="history-tabs" role="group" aria-label="交易來源">
          <button :aria-pressed="historySource === 'server'" @click="historySource = 'server'">所有交易</button>
          <button :aria-pressed="historySource === 'local'" @click="historySource = 'local'">此裝置{{ uploadState.pending + uploadState.rejected ? `（${uploadState.pending + uploadState.rejected} 筆未上傳）` : '' }}</button>
        </div>
        <TransactionHistory v-if="historySource === 'server'" :online="online" :own-only="user.role === 'cashier'" :on-shift="!!shift" :uploaded="uploads.filter(row => row.state === 'uploaded').length" @refunded="loadShift" />
        <template v-else>
        <h2>此裝置交易 · {{ ready && !receiptsFailed ? receipts.length : '—' }} 筆</h2>
        <div v-if="uploadState.pending || uploadState.rejected || uploadState.others" class="upload-status" role="status">
          <p v-if="uploadState.pending">{{ uploadNote }}<template v-if="!online">，恢復連線後自動補傳。</template><template v-else-if="uploadStop === 'connection'">。暫時連不上伺服器，每 30 秒會再試一次。</template><template v-else-if="uploadStop === 'login'">。登入已過期，登出後再用同一個帳號登入就會補傳。</template></p>
          <p v-if="uploadState.others">{{ uploadState.otherNames.join('、') }}有 {{ uploadState.others }} 筆待上傳，需由本人登入後補傳。</p>
          <p v-if="uploadState.rejected">{{ uploadState.rejected }} 筆無法上傳，請店長核對下方標示的原因。</p>
          <button v-if="online && uploadState.pending && uploadStop !== 'login'" :disabled="uploading" @click="upload">{{ uploading ? '上傳中…' : '立即補傳' }}</button>
        </div>
        <ListSkeleton v-if="receiptsLoading && !ready" label="正在讀取此裝置交易…" />
        <UiState v-if="ready && !receiptsLoading && !receiptsFailed && !receipts.length" kind="empty" title="尚無交易" description="完成收款後可在這裡查閱；只顯示此裝置的交易。" action="回收銀台開始第一筆" @action="page = 'checkout'" />
        <article v-for="receipt in receipts" :key="receipt.id" class="receipt">
          <div class="row"><strong>{{ money(receipt.total) }}</strong><time :datetime="receipt.createdAt">{{ new Date(receipt.createdAt).toLocaleString('zh-TW') }}</time></div>
          <p>{{ receipt.lines.map(line => `${line.name} × ${line.quantity}`).join('、') }}</p>
          <p>實收 {{ money(receipt.paid) }} · 找零 {{ money(receipt.change) }}</p><span class="local-badge" :data-tone="uploadOf(receipt.id).tone">{{ uploadOf(receipt.id).text }}</span>
          <small class="receipt-id">交易編號 {{ receipt.id }}</small>
        </article>
        </template>
      </section>
      <section v-else-if="page === 'backup' && user.role === 'manager'" class="panel backup">
        <h2>交易備份與還原</h2>
        <p>每次操作需連線確認店長權限。下載備份可在另一個瀏覽器還原；相同交易不重複匯入，編號相同但內容不同則整批取消，不覆寫原紀錄。</p>
        <p>最多 5 MiB、10,000 筆。匯出及還原均不代表正式後端已收件。</p>
        <button :disabled="!online || busy || !ready || !receipts.length" @click="backup">下載交易備份</button>
        <label for="restore">還原交易備份（最多 5 MiB）</label><input id="restore" type="file" accept="application/json,.json" :disabled="!online || busy || !ready" @change="restore" />
        <p v-if="busy" aria-live="polite">正在還原交易，請稍候…</p>
      </section>
      <details class="about"><summary>關於此示範</summary><p>PocketPOS 本機收銀驗證版。交易先存在此瀏覽器，再上傳到後端。不處理真實金流或發票，退款只留紀錄；原生封裝與離線冷啟動待驗證。</p></details>
    </main>
    <div v-if="mobile && billOpen" class="bill-backdrop" @click="closeBill"></div>
    <div v-if="page === 'checkout'" class="bill-summary" :inert="billOpen"><span v-if="cart.length">{{ cart.reduce((sum, line) => sum + line.quantity, 0) }} 件 · <strong>合計 {{ money(total) }}</strong></span><span v-else>{{ lastReceipt ? `上一筆找零 ${money(lastReceipt.change)}` : "尚未加入商品" }}</span><button ref="billTrigger" class="primary" :disabled="!cart.length && !lastReceipt" @click="openBill">{{ !cart.length && lastReceipt ? "查看收據" : "查看帳單" }}</button></div>
    <aside ref="billPanel" :class="{ 'is-open': billOpen }" :role="mobile ? 'dialog' : undefined" :aria-modal="mobile && billOpen ? true : undefined" @keydown="billKeys" v-if="page === 'checkout'" class="bill" aria-labelledby="bill-title">
      <button class="close-bill" @click="closeBill">關閉帳單</button>
      <div class="row"><h2 id="bill-title">本筆帳單</h2><span class="bill-count">{{ cart.reduce((sum, line) => sum + line.quantity, 0) }} 件</span></div>
      <div class="cart-scroll"><section v-if="!cart.length && lastReceipt" class="receipt-preview" aria-labelledby="preview-title">
        <div class="row"><h3 id="preview-title">收據預覽</h3><span class="wordmark">pocket<b>pos</b></span></div>
        <p>{{ new Date(lastReceipt.createdAt).toLocaleString('zh-TW') }}<br /><span :title="lastReceipt.id">交易編號 {{ lastReceipt.id.slice(0, 8) }}</span></p>
        <p v-for="line in lastReceipt.lines" :key="line.id" class="row"><span>{{ line.name }} × {{ line.quantity }}</span><strong>{{ money(line.price * line.quantity) }}</strong></p>
        <p class="row"><span>合計</span><strong>{{ money(lastReceipt.total) }}</strong></p><p class="row"><span>實收</span><strong>{{ money(lastReceipt.paid) }}</strong></p><p class="row"><span>找零</span><strong>{{ money(lastReceipt.change) }}</strong></p>
        <p><small>{{ uploadOf(lastReceipt.id).text }}，未連接收據印表機</small></p><button @click="lastReceipt = null">開始下一筆</button>
      </section><p v-else-if="!cart.length" class="empty">帳單還是空的，點左邊的商品加入帳單。</p>
      <ul class="cart"><li v-for="line in cart" :key="line.id">
        <img class="cart-photo" :src="productPhoto(line.id)" alt="" />
        <div class="cart-description"><strong>{{ line.name }}</strong><small>{{ money(line.price) }} / 份</small></div>
        <div class="actions">
          <button :disabled="busy" :aria-label="`減少${line.name}`" @click="line.quantity > 1 ? line.quantity-- : cart.splice(cart.indexOf(line), 1)"><Minus :stroke-width="1.8" aria-hidden="true" /></button><span>{{ line.quantity }}</span>
          <button :disabled="busy || line.quantity >= 99" :aria-label="`增加${line.name}`" @click="line.quantity++"><Plus :stroke-width="1.8" aria-hidden="true" /></button>
        </div>
        <strong class="cart-subtotal">{{ money(line.price * line.quantity) }}</strong>
      </li></ul></div>
      <p v-if="mobile && billOpen && error" role="alert" class="error">{{ error }}</p>
      <div class="payment"><p class="total row"><span>合計</span><strong>{{ money(total) }}</strong></p>
        <div class="payment-methods" role="group" aria-label="付款方式"><button v-for="method in methods" :key="method.id" type="button" :disabled="busy || method.disabled" :aria-pressed="paymentMethod === method.id" :aria-describedby="method.disabled ? 'offline-help' : undefined" @click="paymentMethod = method.id"><component :is="{cash:Banknote,card:CreditCard,mobile:Smartphone}[method.id]" :stroke-width="1.8" aria-hidden="true" />{{ method.name }}<small>{{ method.hint }}</small></button></div>
        <p v-if="!online" id="offline-help" class="payment-help">離線時只能收現金</p>
        <form @submit.prevent="checkout">
          <template v-if="paymentMethod === 'cash'"><template v-if="cart.length">
          <div class="paid-field"><label for="paid">現金實收</label><span class="paid-amount"><span aria-hidden="true">$</span><input id="paid" v-model="paid" :disabled="busy" inputmode="numeric" autocomplete="off" placeholder="0" /></span></div>
          <div class="quick"><button v-for="amount in [0, 300, 500, 1000]" :key="amount" type="button" :disabled="busy" @click="paid = String(amount || total)">{{ amount ? `$${amount}` : '剛好' }}</button></div>
          <div class="keypad"><button v-for="key in keys" :key="key" type="button" :aria-label="key === '⌫' ? '刪除一位' : key" :disabled="busy" @click="paid = keypadInput(paid, key)"><Delete :stroke-width="1.8" aria-hidden="true" v-if="key==='⌫'"/><template v-else>{{ key }}</template></button></div>
          </template></template>
          <section v-else class="remote-payment">
            <component :is="paymentMethod==='card' ? CreditCard : Smartphone" :size="48" :stroke-width="1.8" aria-hidden="true" />
            <h3>{{ paymentMethod === 'card' ? '信用卡收款尚未開放' : '行動支付尚未開放' }}</h3>
            <p>{{ paymentMethod === 'card' ? '這個版本還沒有串接刷卡機或金流服務，不會收集卡號。請改收現金。' : '這個版本還沒有串接任何行動支付服務。請改收現金。' }}</p>
            <strong>{{ money(total) }}</strong><button type="button" :disabled="busy" @click="paymentMethod = 'cash'">改收現金</button>
          </section>
          <p class="row change" :class="change.tone"><span><Check :stroke-width="1.8" aria-hidden="true" v-if="change.tone==='sufficient'"/><X :stroke-width="1.8" aria-hidden="true" v-else-if="change.tone==='insufficient'"/>{{ change.label }}</span><strong>{{ typeof change.value === 'number' ? money(change.value) : change.value }}</strong></p>
          <div class="held-payment-actions"><button type="button" :disabled="busy || heldLoading || !heldReady || !cart.length" @click="holdCart">掛單</button><button class="primary collect" :disabled="busy || !ready || !cart.length || paymentMethod !== 'cash'">{{ busy ? '儲存交易中…' : paymentMethod !== 'cash' ? (paymentMethod === 'card' ? '信用卡尚未開放' : '行動支付尚未開放') : !cart.length ? '尚未加入商品' : `收款 ${money(total)}` }}</button></div>
        </form><small>完成儲存後才清空帳單，收款前請核對金額。</small>
      </div>
    </aside>
    <UiDialog :open="heldOpen" title="掛單清單" @close="!busy && (heldOpen = false)">
      <p>僅本機保存；取回前請先處理目前帳單。</p>
      <p v-if="heldError" role="alert" class="error">{{ heldError }}</p>
      <p v-if="heldLoadError" role="alert" class="error">{{ heldLoadError }}</p>
      <button :disabled="busy || heldLoading" @click="loadHeld">{{ heldLoadError ? '重試讀取掛單' : '重新載入清單' }}</button>
      <p class="held-loading" role="status" :aria-busy="heldLoading">{{ heldLoading && heldReady ? '正在讀取掛單…' : ' ' }}</p>
      <ListSkeleton v-if="heldLoading && !heldReady" label="正在讀取掛單…" />
      <UiState v-if="heldReady && !heldLoading && !heldLoadError && !heldOrders.length" kind="empty" title="尚無掛單" description="在收銀台加入商品後，可掛單暫存於此裝置。" action="回收銀台" @action="heldOpen = false; page = 'checkout'" />
      <article v-for="order in heldOrders" :key="order.id" class="receipt">
        <time :datetime="order.createdAt">{{ new Date(order.createdAt).toLocaleString('zh-TW') }}</time>
        <p>{{ order.lines.map(line => `${line.name} × ${line.quantity}`).join('、') }}</p>
        <div class="held-actions"><button :disabled="busy || heldLoading || !heldReady" @click="retrieveHeld(order.id)">取回繼續結帳</button><button :disabled="busy || heldLoading || !heldReady" @click="cancelHeld = order.id">取消掛單</button></div>
        <div v-if="cancelHeld === order.id"><p>確定取消這筆掛單？取消後無法復原。</p><button :disabled="busy" @click="cancelHeld = null">保留掛單</button><button :disabled="busy" @click="retrieveHeld(order.id, true)">確定取消掛單</button></div>
      </article>
    </UiDialog>
  </div>
</template>
