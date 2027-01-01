<script setup lang="ts">
import { ArrowLeft } from "@lucide/vue";
import { computed, onUnmounted, ref, watch } from "vue";
import ListSkeleton from "./ListSkeleton.vue";
import UiButton from "./ui/UiButton.vue";
import UiDialog from "./ui/UiDialog.vue";
import UiState from "./ui/UiState.vue";
import { historyFilters, historyPath, methodLabels, refundFailure, shortId, type HistoryFilter, type ServerTransaction } from "../history";
import { SessionError, sessionRequest } from "../session";

const props = defineProps<{ online: boolean; /** 收銀員只查得到自己的交易 */ ownOnly: boolean; /** 有開班才會計入日結 */ onShift: boolean; /** 上傳成功的筆數，變動時重新查詢 */ uploaded: number }>();
const emit = defineEmits<{ refunded: [] }>();
const rows = ref<ServerTransaction[]>([]), total = ref(0), page = ref(1), search = ref(""), filter = ref<HistoryFilter>("all");
const loading = ref(false), loaded = ref(false), error = ref(""), selectedId = ref<number | null>(null);
const perPage = 50;
const pages = computed(() => Math.max(1, Math.ceil(total.value / perPage)));
const selected = computed(() => rows.value.find((row) => row.id === selectedId.value) ?? null);
const money = (value: number) => "$" + value.toLocaleString("zh-TW");
const time = (value: string) => new Date(value).toLocaleString("zh-TW", { month: "numeric", day: "numeric", hour: "2-digit", minute: "2-digit", hour12: false });
const names = (row: ServerTransaction) => row.lines.map((line) => (line.quantity > 1 ? `${line.name} ×${line.quantity}` : line.name)).join("、");

// 只採用最後一次查詢的結果，避免較慢的舊回應蓋掉新的。
let latest = 0;
async function load() {
  if (!props.online) return;
  const request = ++latest;
  loading.value = true;
  try {
    const body = await sessionRequest(historyPath(search.value, filter.value, page.value));
    if (request !== latest) return;
    rows.value = body.data; total.value = body.total; loaded.value = true; error.value = "";
    if (!selected.value) selectedId.value = null;
  } catch (cause) {
    if (request === latest) error.value = cause instanceof Error ? cause.message : "讀取交易失敗。";
  } finally { if (request === latest) loading.value = false; }
}
let typing: ReturnType<typeof setTimeout> | undefined;
watch(search, () => { clearTimeout(typing); typing = setTimeout(() => { page.value = 1; void load(); }, 300); });
function pick(key: HistoryFilter) { filter.value = key; page.value = 1; void load(); }
function clear() { search.value = ""; pick("all"); }
function turn(delta: number) { page.value += delta; void load(); }
watch(() => [props.online, props.uploaded], () => void load(), { immediate: true });
onUnmounted(() => { clearTimeout(typing); latest++; });

const refunding = ref<ServerTransaction | null>(null), account = ref(""), password = ref(""), busy = ref(false), refundError = ref("");
function ask() { refunding.value = selected.value; refundError.value = ""; password.value = ""; }
function dismiss() { if (!busy.value) { refunding.value = null; password.value = ""; } }
// 每次退款操作一個編號，回應遺失後重按沿用；別台裝置已退款時後端才分得出來。
const refundKeys = new Map<number, string>();
async function refund() {
  const row = refunding.value;
  if (!row || busy.value || !account.value.trim() || !password.value) return;
  busy.value = true; refundError.value = "";
  if (!refundKeys.has(row.id)) refundKeys.set(row.id, crypto.randomUUID());
  try {
    const saved: ServerTransaction = await sessionRequest(`/pos-transactions/${row.id}/refund`, "POST", { manager_account: account.value, manager_password: password.value, request_key: refundKeys.get(row.id) });
    rows.value = rows.value.map((item) => (item.id === saved.id ? saved : item));
    refunding.value = null; account.value = "";
    emit("refunded");
  } catch (cause) {
    refundError.value = refundFailure(cause);
    if (cause instanceof SessionError && cause.status === 409) void load();
  } finally { password.value = ""; busy.value = false; }
}
</script>
<template>
  <div class="history" :class="{ 'has-detail': selected }">
    <section class="history-list" aria-label="交易清單">
      <label class="history-search">搜尋交易<input v-model="search" type="search" placeholder="單號開頭或金額" autocomplete="off" /></label>
      <div class="history-filters" role="group" aria-label="篩選交易">
        <button v-for="item in historyFilters" :key="item.key" :aria-pressed="filter === item.key" @click="pick(item.key)">{{ item.label }}</button>
      </div>
      <p v-if="!online" class="history-note" role="status">目前離線，恢復連線後才能查詢與退款。</p>
      <p v-else-if="error" class="error" role="alert">{{ error }} <button @click="load">重新讀取</button></p>
      <ListSkeleton v-if="loading && !loaded" label="正在讀取交易…" />
      <template v-if="loaded">
        <p class="history-count" role="status">共 {{ total }} 筆{{ ownOnly ? '，只含你自己的交易' : '' }}</p>
        <UiState v-if="!rows.length && !loading" kind="empty" :title="search || filter !== 'all' ? '找不到符合的交易' : '尚無交易'" :description="search || filter !== 'all' ? '請換個單號、金額或篩選條件。' : '結帳並上傳後會出現在這裡。'" :action="search || filter !== 'all' ? '清除條件' : '重新讀取'" @action="clear" />
        <ul>
          <li v-for="row in rows" :key="row.id">
            <button class="history-row" :aria-current="selectedId === row.id ? 'true' : undefined" @click="selectedId = row.id">
              <time :datetime="row.sold_at">{{ time(row.sold_at) }}</time>
              <span class="history-names"><strong>{{ names(row) }}</strong><small>{{ shortId(row.receipt_id) }}</small></span>
              <span class="history-tag" :data-tone="row.refund ? 'refunded' : row.payment_method">{{ row.refund ? '已退款' : methodLabels[row.payment_method] }}</span>
              <span class="history-amount" :class="{ 'is-refunded': row.refund }">{{ money(row.total) }}</span>
            </button>
          </li>
        </ul>
        <nav v-if="pages > 1" class="history-pages" aria-label="交易分頁"><UiButton variant="secondary" :disabled="page <= 1 || loading" @click="turn(-1)">上一頁</UiButton><span>{{ page }}／{{ pages }}</span><UiButton variant="secondary" :disabled="page >= pages || loading" @click="turn(1)">下一頁</UiButton></nav>
      </template>
    </section>
    <section v-if="selected" class="history-detail" aria-label="交易明細">
      <UiButton class="history-back" variant="secondary" @click="selectedId = null"><ArrowLeft :size="18" :stroke-width="1.8" aria-hidden="true" /> 回清單</UiButton>
      <header><h2>{{ shortId(selected.receipt_id) }}</h2><span class="history-tag" :data-tone="selected.refund ? 'refunded' : 'done'">{{ selected.refund ? '已退款' : '已完成' }}</span><p>{{ time(selected.sold_at) }} · {{ selected.cashier.name }}</p></header>
      <div class="ac-panel history-lines">
        <div v-for="line in selected.lines" :key="line.id"><span>{{ line.name }}</span><small>× {{ line.quantity }}</small><span>{{ money(line.price * line.quantity) }}</span></div>
        <div class="is-total"><span>合計</span><small></small><span>{{ money(selected.total) }}</span></div>
      </div>
      <div class="ac-panel history-fact"><small>付款方式</small><strong>{{ methodLabels[selected.payment_method] }} · 收 {{ money(selected.paid) }}<template v-if="selected.change"> 找 {{ money(selected.change) }}</template></strong></div>
      <div v-if="selected.refund" class="ac-panel history-fact"><small>退款</small><strong>{{ money(selected.refund.amount) }} · {{ time(selected.refund.refunded_at) }}</strong><p>{{ selected.refund.approved_by.name }} 核准{{ selected.payment_method !== 'cash' ? '' : selected.refund.shift_id ? '，已從班次的應有現金扣除' : '，當時未開班，沒有計入日結' }}。</p></div>
      <p class="receipt-id">交易編號 {{ selected.receipt_id }}</p>
      <button v-if="!selected.refund" class="history-refund" :disabled="!online" @click="ask">退款（需店長密碼）</button>
    </section>
    <section v-else class="history-detail is-empty"><p>點選左側的交易查看明細。</p></section>

    <UiDialog :open="!!refunding" title="退款" @close="dismiss">
      <form v-if="refunding" class="refund-form" @submit.prevent="refund">
        <p><strong>{{ money(refunding.total) }}</strong>，整筆退款，完成後不能復原。</p>
        <p v-if="refunding.payment_method === 'cash'">{{ onShift ? '請從錢櫃退還現金，金額會從本班應有現金扣除。' : '你目前沒有開班，這筆退款不會計入日結。' }}</p>
        <p v-else>這裡只記錄退款，請另外在刷卡機或支付平台完成退刷。</p>
        <label>店長帳號<input v-model="account" autocomplete="off" autocapitalize="none" :disabled="busy" required /></label>
        <label>店長密碼<input v-model="password" type="password" autocomplete="off" :disabled="busy" required /></label>
        <p v-if="refundError" class="error" role="alert">{{ refundError }}</p>
        <div class="refund-actions"><UiButton variant="secondary" :disabled="busy" @click="dismiss">取消</UiButton><button type="submit" class="history-refund" :disabled="busy || !online || !account.trim() || !password">{{ busy ? '退款中…' : `確認退款 ${money(refunding.total)}` }}</button></div>
      </form>
    </UiDialog>
  </div>
</template>
<style scoped>
.history{display:grid;grid-template-columns:minmax(0,5fr) minmax(0,6fr);gap:20px;align-items:start}
.history-list,.history-detail{min-width:0}
.history-search input{width:100%;height:48px;margin:6px 0 0}
.history-filters{display:flex;flex-wrap:wrap;gap:6px;margin:12px 0}
.history-filters button{min-height:44px;padding:0 16px;border:1px solid var(--ac-border);border-radius:22px;background:transparent;color:var(--ac-text);font-weight:600}
.history-filters button[aria-pressed=true]{background:var(--ac-text);color:var(--ac-surface);border-color:var(--ac-text)}
.history-note,.history-count,.history-detail p{color:var(--ac-text-muted);font-size:14px;line-height:1.7;margin:8px 0}
.history ul{list-style:none;margin:0;padding:0}
.history-row{display:grid;grid-template-columns:88px minmax(0,1fr) auto 84px;align-items:center;gap:12px;width:100%;min-height:64px;padding:10px 12px;border:0;border-top:1px solid var(--ac-border);border-left:4px solid transparent;border-radius:0;background:transparent;color:var(--ac-text);text-align:left;box-shadow:none}
.history-row[aria-current=true]{border-left-color:var(--ac-brand);background:var(--ac-key)}
.history-row time,.history-names small{color:var(--ac-text-muted);font:500 13px var(--ac-mono)}
.history-names{display:grid;gap:2px;min-width:0}
.history-names strong{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.history-tag{display:inline-block;padding:4px 8px;border-radius:6px;background:var(--ac-key);font-size:12px;font-weight:700;white-space:nowrap}
.history-tag[data-tone=card]{background:var(--ac-brand-soft);color:var(--ac-brand-text)}
.history-tag[data-tone=mobile]{color:var(--ac-info)}
.history-tag[data-tone=done]{background:var(--ac-success-bg);color:var(--ac-success)}
.history-tag[data-tone=refunded]{color:var(--ac-text-muted)}
.history-amount{text-align:right;font:700 16px var(--ac-mono)}
.history-amount.is-refunded{color:var(--ac-text-muted);text-decoration:line-through}
.history-pages{display:flex;align-items:center;justify-content:center;gap:12px;padding:16px 0}
.history-detail{display:grid;gap:12px}
.history-detail.is-empty{place-items:center;min-height:200px}
.history-detail header{display:flex;flex-wrap:wrap;align-items:center;gap:8px 12px}
.history-detail header h2{margin:0;font-family:var(--ac-mono)}
.history-detail header p{margin:0 0 0 auto}
.history-lines,.history-fact{padding:4px 20px;background:var(--ac-key);box-shadow:none}
.history-lines>div{display:grid;grid-template-columns:minmax(0,1fr) auto 90px;gap:12px;padding:14px 0;border-top:1px solid var(--ac-border)}
.history-lines>div:first-child{border-top:0}
.history-lines span:last-child{text-align:right;font-family:var(--ac-mono)}
.history-lines .is-total{font-weight:700}
.history-fact{display:grid;gap:4px;padding-block:14px}
.history-fact small{color:var(--ac-text-muted)}
.history-fact p{margin:0}
.history-refund{min-height:48px;padding:0 20px;justify-self:end;border:1px solid var(--ac-danger);border-radius:12px;background:transparent;color:var(--ac-danger);font-weight:700}
.history-refund:disabled{border-color:var(--ac-disabled-bg);background:var(--ac-disabled-bg);color:var(--ac-disabled-text);cursor:not-allowed}
.history-back{display:none;justify-self:start}
.refund-form{display:grid;gap:14px}
.refund-form p{margin:0;line-height:1.7}
.refund-form input{width:100%;height:48px;margin:6px 0 0}
.refund-actions{display:flex;flex-wrap:wrap;justify-content:flex-end;gap:8px}
@media(max-width:1023px){.history{grid-template-columns:1fr}.history.has-detail .history-list,.history-detail.is-empty{display:none}.history-back{display:inline-flex}}
@media(max-width:639px){.history-row{grid-template-columns:minmax(0,1fr) auto;gap:4px 12px;padding:12px 8px}.history-row time{grid-row:2}.history-tag{justify-self:end}.history-names{grid-column:1;grid-row:1}.history-amount{grid-column:2;grid-row:1}.history-row .history-tag{grid-column:2;grid-row:2}.history-detail header p{margin:0;width:100%}.history-refund{justify-self:stretch}.refund-actions>*{flex:1 1 140px}}
</style>
