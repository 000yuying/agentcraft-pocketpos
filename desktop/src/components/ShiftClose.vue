<script setup lang="ts">
import { computed, ref } from "vue";
import { Minus, Plus } from "@lucide/vue";
import UiPanel from "./ui/UiPanel.vue";
import UiButton from "./ui/UiButton.vue";
import { countCash, denominations } from "../cashCount";
const counts = ref(denominations.map(() => "0"));
const total = computed(() => countCash(counts.value));
const money = (amount: number) => "$" + amount.toLocaleString("zh-TW");
function step(index: number, delta: number) {
  const next = Number(counts.value[index]) + delta;
  if (Number.isSafeInteger(next) && next >= 0) {
    const candidate = [...counts.value];
    candidate[index] = String(next);
    if (countCash(candidate) !== null) counts.value = candidate;
  }
}
</script>
<template>
  <section class="shift-close" aria-label="交班日結">
    <p class="close-help" id="close-unavailable">尚未連接本班資料：目前交易僅存本機，未綁定後端班次，無法核對應有現金或確認日結。以下清點只供試算，不會儲存；離開此頁即清除。</p>
    <div class="close-summary">
      <UiPanel v-for="label in ['本班營業額', '現金', '信用卡', '行動支付']" :key="label">
        <span>{{ label }}</span><strong>—</strong><small>尚未提供本班資料</small>
      </UiPanel>
    </div>
    <div class="close-columns">
      <UiPanel class="close-count">
        <h2>清點錢櫃現金</h2><p>逐一輸入各面額的張數或枚數</p>
        <div class="denom-heading"><span>面額</span><span>數量</span><span>小計</span></div>
        <div v-for="(face, index) in denominations" :key="face" class="denom-row">
          <span class="denom-face"><b>{{ face.toLocaleString('zh-TW') }}</b><small>{{ face >= 100 ? '紙鈔' : '硬幣' }}</small></span>
          <div class="denom-controls">
            <UiButton variant="icon" :label="face + ' 元減一'" :disabled="!/^\d+$/.test(counts[index]!) || Number(counts[index]) <= 0" @click="step(index, -1)"><Minus :stroke-width="1.8" aria-hidden="true" /></UiButton>
            <input v-model="counts[index]" :aria-label="face + ' 元數量'" :aria-invalid="total === null" :aria-describedby="total === null ? 'count-error' : undefined" inputmode="numeric" autocomplete="off" />
            <UiButton variant="icon" :label="face + ' 元加一'" :disabled="total === null || !Number.isSafeInteger((total ?? 0) + face)" @click="step(index, 1)"><Plus :stroke-width="1.8" aria-hidden="true" /></UiButton>
          </div>
          <span class="denom-subtotal">{{ /^\d+$/.test(counts[index]!) && Number.isSafeInteger(Number(counts[index]) * face) ? money(Number(counts[index]) * face) : '—' }}</span>
        </div>
        <p v-if="total === null" id="count-error" role="alert" class="error">請輸入非負整數數量，且合計不可超過安全整數範圍。</p>
      </UiPanel>
      <UiPanel class="close-reconcile">
        <h2>對帳</h2>
        <dl><template v-for="label in ['開班零用金', '現金收入', '現金退款', '應有現金']" :key="label"><dt>{{ label }}</dt><dd>尚未提供</dd></template>
          <dt>實點現金</dt><dd aria-live="polite">{{ total === null ? '輸入有誤' : money(total) }}</dd>
        </dl>
        <div class="close-difference"><span>差額</span><strong>—</strong><p>尚無應有現金，無法計算差額</p></div>
        <fieldset disabled aria-describedby="close-unavailable"><legend>差額原因（有差額時必填）</legend><div class="close-reasons"><UiButton v-for="reason in ['找錯錢', '退款未登錄', '零用金支出', '其他']" :key="reason" variant="secondary" disabled>{{ reason }}</UiButton></div></fieldset>
        <p class="close-help">尚未支援日結保存、鎖定本班交易或列印交班單。</p>
        <UiButton disabled aria-describedby="close-unavailable">確認日結（尚未開放）</UiButton>
      </UiPanel>
    </div>
  </section>
</template>
<style scoped>
.shift-close{display:grid;gap:18px;overflow:auto;min-height:0;padding-bottom:24px;flex:1}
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
dd{margin:0;font-family:var(--ac-mono)}
dt{color:var(--ac-text-muted)}
.close-difference{text-align:center;background:var(--ac-key);padding:18px;border-radius:14px}
.close-difference strong{display:block;font:700 36px var(--ac-mono)}
.close-difference p{font-size:13px;color:var(--ac-text-muted)}
fieldset{border:0;padding:0;margin:0;min-width:0}
legend{font-size:13px;margin-bottom:8px;color:var(--ac-text-muted)}
.close-reasons{display:flex;flex-wrap:wrap;gap:6px}
@media(max-width:1199px){.close-columns{grid-template-columns:1fr}.close-summary{grid-template-columns:repeat(2,minmax(0,1fr))}}
@media(max-width:639px){.close-count,.close-reconcile{padding:12px}.denom-heading,.denom-row{grid-template-columns:70px minmax(150px,1fr);gap:8px}.denom-subtotal{grid-column:2}.denom-heading span:last-child{display:none}.denom-face{flex-direction:column;align-items:start}.denom-controls input{width:54px}.close-summary section{padding:12px}}
</style>
