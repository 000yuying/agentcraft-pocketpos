<script setup lang="ts">
import { computed, ref } from "vue";
import { Minus, Plus } from "@lucide/vue";
import UiPanel from "./ui/UiPanel.vue";
import UiButton from "./ui/UiButton.vue";
import { countCash, denominations } from "../cashCount";
import { SessionError, sessionRequest } from "../session";
import { closeBlockers, countedDenominations, differenceNote, differenceReasons, openingCash, salesTotal, type CurrentShift, type ShiftResult } from "../shifts";

const props = defineProps<{
  /** undefined 是尚未讀到，null 是確定沒有開班。 */
  shift: CurrentShift | null | undefined;
  error: string; online: boolean; pending: number; rejected: number; held: number; uploading: boolean;
  /** 送出期間切換頁面時本元件會卸載，emit 不再送達；結果改用函式直接交給主畫面。 */
  lock: (busy: boolean) => void;
  save: (shift: CurrentShift | null, result: ShiftResult | null) => void;
  /** 日結已送出但沒收到結果，交給主畫面查證。 */
  uncertain: (id: number) => void;
}>();
const emit = defineEmits<{ refresh: []; upload: []; held: []; checkout: [] }>();
const result = defineModel<ShiftResult | null>("result", { required: true });

const counts = ref(denominations.map(() => "0")), reason = ref(""), opening = ref("");
const busy = ref(false), message = ref("");
const total = computed(() => countCash(counts.value));
const amount = computed(() => openingCash(opening.value));
const difference = computed(() => (props.shift && total.value !== null ? total.value - props.shift.expected_cash : null));
const blockers = computed(() => closeBlockers(props));
const needsReason = computed(() => !!difference.value && !reason.value);
const money = (value: number) => (value < 0 ? "-" : "") + "$" + Math.abs(value).toLocaleString("zh-TW");
const signed = (value: number) => (value > 0 ? "+" : "") + money(value);
const time = (value: string) => new Date(value).toLocaleString("zh-TW", { month: "numeric", day: "numeric", hour: "2-digit", minute: "2-digit", hour12: false });
const summary = computed(() => {
  if (!props.shift) return [];
  const { cash, card, mobile } = props.shift.sales, all = salesTotal(props.shift);
  return [
    { label: "本班營業額", value: all.total, note: `${all.count} 筆交易` },
    { label: "現金", value: cash.total, note: `${cash.count} 筆` },
    { label: "信用卡", value: card.total, note: `${card.count} 筆 · 收單機構對帳` },
    { label: "行動支付", value: mobile.total, note: `${mobile.count} 筆 · 收單機構對帳` },
  ];
});
const otherCash = computed(() => (props.shift ? props.shift.cash_net - props.shift.sales.cash.total + props.shift.cash_refunds : 0));

function step(index: number, delta: number) {
  const next = Number(counts.value[index]) + delta;
  if (Number.isSafeInteger(next) && next >= 0) {
    const candidate = [...counts.value];
    candidate[index] = String(next);
    if (countCash(candidate) !== null) counts.value = candidate;
  }
}
const failure = (cause: unknown) => {
  const status = cause instanceof SessionError ? cause.status : 0;
  if (status === 401 || status === 419) return "登入已過期，請重新登入後再試。";
  return status ? `伺服器沒有完成這項操作（HTTP ${status}），請稍後再試。` : "連不上伺服器，請確認網路後再試。";
};
// 重試時沿用同一個編號，回應遺失也不會開出兩個班次。
let openKey = "";
async function open() {
  if (busy.value || amount.value === null) return;
  busy.value = true; props.lock(true); message.value = "";
  try {
    // 可能已在其他裝置或分頁開班，沿用既有班次。
    const existing = (await sessionRequest("/pos-shifts/current")).shift;
    if (!existing) {
      openKey ||= crypto.randomUUID();
      await sessionRequest("/pos-shifts", "POST", { request_key: openKey, opening_cash: amount.value });
    }
    const shift: CurrentShift = existing ?? (await sessionRequest("/pos-shifts/current")).shift;
    openKey = ""; opening.value = "";
    counts.value = denominations.map(() => "0"); reason.value = "";
    props.save(shift, null);
    if (existing) message.value = "你已經開過班，沿用原本的班次與零用金。";
  } catch (cause) {
    // 409：上一次其實已開班成功，但零用金不同。
    if (cause instanceof SessionError && cause.status === 409) openKey = "";
    message.value = failure(cause);
  } finally { busy.value = false; props.lock(false); }
}
async function close() {
  const shift = props.shift;
  if (busy.value || !shift || total.value === null || blockers.value.length || needsReason.value) return;
  busy.value = true; props.lock(true); message.value = "";
  let sent = false;
  try {
    const latest: CurrentShift | null = (await sessionRequest("/pos-shifts/current")).shift;
    if (latest?.id === shift.id && latest.expected_cash !== shift.expected_cash) {
      props.save(latest, null);
      message.value = "本班金額剛更新，請重新核對差額後再確認。";
      return;
    }
    sent = true;
    const closed: ShiftResult = await sessionRequest(`/pos-shifts/${shift.id}/close`, "POST", {
      counts: countedDenominations(counts.value),
      difference_reason: difference.value ? reason.value : null,
    });
    await sessionRequest(`/pos-shifts/${shift.id}/end`, "POST");
    props.save(null, closed);
  } catch (cause) {
    message.value = failure(cause);
    // 伺服器可能已完成日結，只是回應沒有送達。
    const status = cause instanceof SessionError ? cause.status : 0;
    if (sent && (!status || status >= 500)) props.uncertain(shift.id);
  } finally { busy.value = false; props.lock(false); }
}
</script>
<template>
  <section class="shift-close" aria-label="交班日結">
    <UiPanel v-if="result" class="shift-card">
      <h2>已日結</h2>
      <p class="close-help">{{ time(result.closed_at) }} 完成，本班交易已鎖定。</p>
      <dl>
        <dt>開班零用金</dt><dd>{{ money(result.reconciliation.opening_cash) }}</dd>
        <dt>應有現金</dt><dd>{{ money(result.reconciliation.expected_cash) }}</dd>
        <dt>實點現金</dt><dd>{{ money(result.reconciliation.counted_cash) }}</dd>
        <template v-if="result.reconciliation.difference_reason"><dt>差額原因</dt><dd>{{ result.reconciliation.difference_reason }}</dd></template>
      </dl>
      <div class="close-difference" :class="result.reconciliation.difference ? 'is-off' : 'is-even'"><span>差額</span><strong>{{ signed(result.reconciliation.difference) }}</strong><p>{{ differenceNote(result.reconciliation.difference) }}</p></div>
      <UiButton variant="secondary" @click="result = null">開新的班次</UiButton>
    </UiPanel>
    <UiPanel v-else-if="shift === undefined || (error && !shift)" class="shift-card">
      <h2>{{ error ? '讀不到班次' : online ? '正在讀取班次…' : '目前離線' }}</h2>
      <p :role="error ? 'alert' : 'status'" class="close-help">{{ error || (online ? '請稍候。' : '恢復連線後會自動讀取班次。') }}</p>
      <UiButton v-if="error" variant="secondary" :disabled="!online" @click="emit('refresh')">重新讀取</UiButton>
    </UiPanel>
    <UiPanel v-else-if="shift === null" class="shift-card">
      <h2>開班</h2>
      <p class="close-help">先清點錢櫃裡的零用金。開班後的現金交易會自動計入應有現金。</p>
      <form @submit.prevent="open">
        <label>開班零用金<input v-model="opening" inputmode="numeric" autocomplete="off" placeholder="例如 3000" :aria-invalid="!!opening && amount === null" aria-describedby="opening-error" /></label>
        <p id="opening-error" role="alert" :class="{ error: !!opening && amount === null }">{{ opening && amount === null ? '請輸入 0 以上的整數金額。' : '' }}</p>
      </form>
      <p v-if="message" role="alert" class="error">{{ message }}</p>
      <UiButton :disabled="amount === null || !online" :loading="busy" @click="open">{{ online ? '開班' : '離線中，無法開班' }}</UiButton>
    </UiPanel>
    <template v-else>
      <p class="close-help">{{ time(shift.opened_at) }} 開班 · 班次 {{ shift.id }}</p>
      <div class="close-summary">
        <UiPanel v-for="row in summary" :key="row.label"><span>{{ row.label }}</span><strong>{{ money(row.value) }}</strong><small>{{ row.note }}</small></UiPanel>
      </div>
      <div class="close-columns">
        <UiPanel class="close-count">
          <h2>清點錢櫃現金</h2><p>逐一輸入各面額的張數或枚數</p>
          <div class="denom-heading"><span>面額</span><span>數量</span><span>小計</span></div>
          <div v-for="(face, index) in denominations" :key="face" class="denom-row">
            <span class="denom-face"><b>{{ face.toLocaleString('zh-TW') }}</b><small>{{ face >= 100 ? '紙鈔' : '硬幣' }}</small></span>
            <div class="denom-controls">
              <UiButton variant="icon" :label="face + ' 元減一'" :disabled="busy || !/^\d+$/.test(counts[index]!) || Number(counts[index]) <= 0" @click="step(index, -1)"><Minus :stroke-width="1.8" aria-hidden="true" /></UiButton>
              <input v-model="counts[index]" :disabled="busy" :aria-label="face + ' 元數量'" :aria-invalid="total === null" :aria-describedby="total === null ? 'count-error' : undefined" inputmode="numeric" autocomplete="off" />
              <UiButton variant="icon" :label="face + ' 元加一'" :disabled="busy || total === null || !Number.isSafeInteger((total ?? 0) + face)" @click="step(index, 1)"><Plus :stroke-width="1.8" aria-hidden="true" /></UiButton>
            </div>
            <span class="denom-subtotal">{{ /^\d+$/.test(counts[index]!) && Number.isSafeInteger(Number(counts[index]) * face) ? money(Number(counts[index]) * face) : '—' }}</span>
          </div>
          <p v-if="total === null" id="count-error" role="alert" class="error">請輸入非負整數數量，且合計不可超過安全整數範圍。</p>
        </UiPanel>
        <UiPanel class="close-reconcile">
          <h2>對帳</h2>
          <dl>
            <dt>開班零用金</dt><dd>{{ money(shift.opening_cash) }}</dd>
            <dt>加：現金收入</dt><dd>{{ money(shift.sales.cash.total) }}</dd>
            <dt>減：現金退款</dt><dd>{{ money(shift.cash_refunds) }}</dd>
            <template v-if="otherCash"><dt>其他現金異動</dt><dd>{{ signed(otherCash) }}</dd></template>
            <dt class="is-total">應有現金</dt><dd class="is-total">{{ money(shift.expected_cash) }}</dd>
            <dt class="is-total">實點現金</dt><dd class="is-total" aria-live="polite">{{ total === null ? '輸入有誤' : money(total) }}</dd>
          </dl>
          <div class="close-difference" :class="difference === null ? '' : difference ? 'is-off' : 'is-even'"><span>差額</span><strong>{{ difference === null ? '—' : signed(difference) }}</strong><p>{{ difference === null ? '請先修正清點數量' : differenceNote(difference) }}</p></div>
          <fieldset v-if="difference" class="close-pick" :disabled="busy"><legend>差額原因（必填）</legend><div class="close-reasons"><UiButton v-for="item in differenceReasons" :key="item" variant="secondary" :aria-pressed="reason === item" @click="reason = item">{{ item }}</UiButton></div></fieldset>
          <ul v-if="blockers.length" class="close-blockers" role="status">
            <li v-for="row in blockers" :key="row.key">{{ row.text }}<button v-if="row.key === 'pending' && online" :disabled="uploading" @click="emit('upload')">{{ uploading ? '上傳中…' : '立即補傳' }}</button><button v-if="row.key === 'held'" @click="emit('held')">查看掛單</button></li>
          </ul>
          <p v-if="rejected" class="close-help">此裝置有 {{ rejected }} 筆交易無法上傳，沒有計入應有現金，請先到「交易紀錄」核對原因。</p>
          <p class="close-help">信用卡與行動支付由收單機構另行對帳，這裡只清點現金。日結後本班交易不可再修改。</p>
          <p v-if="message" role="alert" class="error">{{ message }}</p>
          <UiButton :disabled="total === null || blockers.length > 0 || needsReason" :loading="busy" @click="close">{{ blockers.length ? '請先處理上方事項' : needsReason ? '請先選擇差額原因' : '確認日結' }}</UiButton>
        </UiPanel>
      </div>
    </template>
  </section>
</template>
<style scoped>
.shift-close{display:grid;align-content:start;gap:18px;overflow:auto;min-height:0;padding-bottom:24px;flex:1}
.close-help,.close-count>p,.close-summary small{color:var(--ac-text-muted);font-size:14px;line-height:1.7}
.close-summary{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:12px}
.close-summary section{display:flex;flex-direction:column;gap:6px;padding:16px}
.close-summary strong{font:700 24px var(--ac-mono)}
.close-columns{display:grid;grid-template-columns:minmax(0,1fr) 340px;gap:20px;align-items:start}
.close-count,.close-reconcile{padding:20px;min-width:0}
.close-count>h2{margin-bottom:4px}
.close-count>p{margin-bottom:12px}
.denom-heading,.denom-row{display:grid;grid-template-columns:110px minmax(160px,1fr) 100px;align-items:center;gap:10px}
.denom-heading{color:var(--ac-text-muted);font-size:12px;padding-bottom:10px}
.denom-heading span:nth-child(2){text-align:center}
.denom-heading span:last-child,.denom-subtotal{text-align:right}
.denom-row{border-top:1px solid var(--ac-border);padding:6px 0}
.denom-face{display:flex;align-items:center;gap:8px}
.denom-face b{background:var(--ac-brand-soft);color:var(--ac-brand-text);border-radius:4px;padding:4px;font:700 14px var(--ac-mono)}
.denom-face small{color:var(--ac-text-muted);font-size:12px}
.denom-controls{display:flex;align-items:center;justify-content:center;gap:6px}
.denom-controls input{width:64px;height:44px;margin:0;text-align:center;padding:4px;font-family:var(--ac-mono)}
.denom-subtotal{font-family:var(--ac-mono);overflow-wrap:anywhere}
.close-reconcile{display:grid;gap:16px}
.close-reconcile h2,.close-reconcile p{margin:0}
dl{display:grid;grid-template-columns:1fr auto;gap:14px;margin:0}
dd{margin:0;text-align:right;font-family:var(--ac-mono)}
dt{color:var(--ac-text-muted)}
.close-difference{text-align:center;background:var(--ac-key);padding:18px;border-radius:14px}
.close-difference strong{display:block;font:700 36px var(--ac-mono)}
.close-difference p{font-size:13px;color:var(--ac-text-muted)}
.close-pick{border:0;padding:0;margin:0;min-width:0}
.close-pick legend{font-size:13px;margin-bottom:8px;color:var(--ac-text-muted)}
.close-reasons{display:flex;flex-wrap:wrap;gap:6px}
@media(max-width:1199px){.close-columns{grid-template-columns:1fr}.close-summary{grid-template-columns:repeat(2,minmax(0,1fr))}}
@media(max-width:639px){.close-count,.close-reconcile{padding:12px}.denom-heading,.denom-row{grid-template-columns:70px minmax(150px,1fr);gap:8px}.denom-subtotal{grid-column:2}.denom-heading span:last-child{display:none}.denom-face{flex-direction:column;align-items:start}.denom-controls input{width:54px}.close-summary section{padding:12px}}
.close-pick .ac-button[aria-pressed=true]{background:var(--ac-text);color:var(--ac-surface);border-color:var(--ac-text)}
.close-difference.is-even{background:var(--ac-success-bg);color:var(--ac-success)}
.close-difference.is-off{background:var(--ac-warning-bg);color:var(--ac-warning)}
.close-difference.is-even p,.close-difference.is-off p{color:inherit}
.close-reconcile dt.is-total,.close-reconcile dd.is-total{color:var(--ac-text);font-weight:700}
.close-blockers{display:grid;gap:8px;margin:0;padding:12px;list-style:none;border-radius:12px;background:var(--ac-warning-bg);color:var(--ac-warning);font-size:14px;line-height:1.7}
.close-blockers button{min-height:44px;margin-left:8px;padding:4px 12px;border:1px solid currentColor;border-radius:8px;background:transparent;color:inherit}
.shift-card{display:grid;gap:16px;width:100%;max-width:480px;padding:24px;justify-self:center}
.shift-card h2,.shift-card p{margin:0}
.shift-card input{width:100%;height:48px;margin:6px 0 0;font-family:var(--ac-mono);font-size:18px}
</style>
