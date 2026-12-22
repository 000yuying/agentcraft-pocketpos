<script setup lang="ts">
// 面向顧客的副螢幕：唯讀，沒有任何可操作交易或進入後台的元件。
import { Check } from "@lucide/vue";
import { computed, nextTick, onMounted, onUnmounted, ref } from "vue";
import { CHANNEL_NAME, createReceiver, type DisplayState } from "../customerDisplay";
import "../styles/tokens.css";
import "../styles/customer-display.css";

const state = ref<DisplayState>({ stage: "idle" }), connected = ref(false), fresh = ref<string[]>([]);
const list = ref<HTMLElement | null>(null);
const money = (value: number) =>
  new Intl.NumberFormat("zh-TW", { style: "currency", currency: "TWD", maximumFractionDigits: 0 }).format(value);
const count = computed(() => state.value.stage === "order" ? state.value.lines.reduce((n, line) => n + line.quantity, 0) : 0);
const heading = computed(() => !connected.value ? "等待收銀台連線" :
  ({ idle: "", order: "正在為您結帳", pay: "收款中", done: "交易完成" })[state.value.stage]);

async function apply(next: DisplayState, online: boolean) {
  connected.value = online;
  if (JSON.stringify(next) === JSON.stringify(state.value)) return;
  const before = state.value.stage === "order" ? state.value.lines : [];
  fresh.value = next.stage !== "order" ? [] : next.lines
    .filter(line => before.length
      ? line.quantity > (before.find(old => old.id === line.id)?.quantity ?? 0)
      : next.lines.length === 1 && line.quantity === 1)
    .map(line => line.id);
  state.value = next;
  await nextTick();
  list.value?.querySelector(".is-fresh")?.scrollIntoView({ block: "nearest" });
}

// 配色跟隨收銀台的淺色／深色設定。
function applyTheme() {
  let theme = "light";
  try { theme = localStorage.getItem("pocketpos-theme") === "dark" ? "dark" : "light"; } catch {}
  document.documentElement.dataset.theme = theme;
}

let receiver: ReturnType<typeof createReceiver> | undefined, timer: ReturnType<typeof setInterval> | undefined;
onMounted(() => {
  document.title = "PocketPOS 客顯螢幕";
  applyTheme();
  window.addEventListener("storage", applyTheme);
  if (typeof BroadcastChannel === "undefined") return;
  receiver = createReceiver(new BroadcastChannel(CHANNEL_NAME), apply);
  receiver.tick();
  timer = setInterval(() => {
    if (state.value.stage === "done" && Date.now() >= state.value.expiresAt) apply({ stage: "idle" }, connected.value);
    receiver?.tick();
  }, 1000);
});
onUnmounted(() => { clearInterval(timer); receiver?.close(); window.removeEventListener("storage", applyTheme); });
</script>

<template>
  <div class="cd">
    <header class="cd-header">
      <svg class="logo" width="36" height="36" viewBox="0 0 48 48" aria-hidden="true"><rect x="5" y="17" width="38" height="26" rx="9" fill="var(--ac-primary)"/><circle cx="24" cy="15" r="10" fill="var(--ac-logo-coin)"/><path d="M14.2 17a10 10 0 0 0 19.6 0z" fill="var(--ac-logo-coin-shade)"/></svg>
      <b>PocketPOS</b>
      <span role="status">{{ heading }}</span>
    </header>

    <main v-if="state.stage === 'order'" class="cd-order">
      <section class="cd-panel cd-items" aria-labelledby="cd-order-title">
        <div class="cd-title"><h1 id="cd-order-title">您的訂單</h1><span>共 {{ count }} 件 · 請確認品項與數量</span></div>
        <ul ref="list">
          <li v-for="line in state.lines" :key="line.id" :class="{ 'is-fresh': fresh.includes(line.id) }">
            <span class="cd-name"><strong>{{ line.name }}</strong><small>{{ money(line.price) }} / 份</small></span>
            <span v-if="fresh.includes(line.id)" class="cd-fresh">剛加入</span>
            <span class="cd-quantity">× {{ line.quantity }}</span>
            <span class="cd-subtotal">{{ money(line.price * line.quantity) }}</span>
          </li>
        </ul>
      </section>
      <section class="cd-panel cd-total"><strong>應付</strong><b>{{ money(state.total) }}</b></section>
    </main>

    <main v-else-if="state.stage === 'pay'" class="cd-pay">
      <section>
        <span class="cd-muted">應付金額</span>
        <b class="cd-amount">{{ money(state.total) }}</b>
        <span class="cd-chip is-brand">現金</span>
        <h1>請將現金交給店員</h1>
        <p class="cd-muted">付款完成後這裡會自動更新。</p>
      </section>
      <dl class="cd-panel">
        <div><dt>實收</dt><dd>{{ money(state.paid) }}</dd></div>
        <div v-if="state.paid >= state.total" class="is-change"><dt>找零</dt><dd>{{ money(state.paid - state.total) }}</dd></div>
        <div v-else class="is-short"><dt>還差</dt><dd>{{ money(state.total - state.paid) }}</dd></div>
      </dl>
    </main>

    <main v-else-if="state.stage === 'done'" class="cd-done">
      <span class="cd-check"><Check :size="44" :stroke-width="1.8" aria-hidden="true" /></span>
      <h1>付款完成，謝謝光臨</h1>
      <div class="cd-panel cd-change"><span class="cd-muted">找零</span><b>{{ money(state.change) }}</b></div>
      <dl>
        <div class="cd-panel"><dt>合計</dt><dd>{{ money(state.total) }}</dd></div>
        <div class="cd-panel"><dt>實收</dt><dd>{{ money(state.paid) }}</dd></div>
      </dl>
    </main>

    <main v-else class="cd-idle">
      <span class="cd-muted">歡迎光臨</span>
      <h1>今天想喝點什麼？</h1>
      <p><span class="cd-muted">目前收款方式</span><span class="cd-chip">現金</span></p>
    </main>
  </div>
</template>
