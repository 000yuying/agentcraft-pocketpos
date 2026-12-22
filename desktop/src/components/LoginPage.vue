<script setup lang="ts">
import { Delete, Moon, Sun } from '@lucide/vue';
import { computed, nextTick, onMounted, onUnmounted, ref } from 'vue';
import { editPin, pinLogin, pinUnavailableMessage, type PinFailure } from '../pinLogin';
import PinFeedback from './PinFeedback.vue';
// 錯誤只接受未來後端回傳；本版不產生驗證結果或鎖定次數。
const failure = ref<PinFailure | null>(null);
const props = defineProps<{ dark: boolean; error: string; canRetry?: boolean; retrying?: boolean }>();
const emit = defineEmits<{ theme: []; clearPassword: []; retry: [] }>();
const retryButton = ref<HTMLButtonElement | null>(null);
const data = pinLogin.load();
const accountMode = ref(matchMedia('(max-width:639px)').matches);
const pin = ref(''), forgot = ref(false), now = ref(new Date());
const title = ref<HTMLElement | null>(null);
defineExpose({ focusTitle: () => title.value?.focus(), focusRetry: () => retryButton.value?.focus() });
// 重試中保留焦點，因此只擋重複送出、不停用按鈕。
function retry() { if (!props.retrying) emit('retry'); }
const time = computed(() => now.value.toLocaleTimeString('zh-TW', { hour: '2-digit', minute: '2-digit', hour12: false }));
const date = computed(() => now.value.toLocaleDateString('zh-TW', { month: 'long', day: 'numeric', weekday: 'long' }));
let timer: ReturnType<typeof setInterval>;
onMounted(() => { timer = setInterval(() => { now.value = new Date(); }, 1000); });
onUnmounted(() => clearInterval(timer));
async function switchMode() {
  accountMode.value = !accountMode.value; pin.value = ''; forgot.value = false;
  emit('clearPassword');
  await nextTick(); title.value?.focus();
}
function pinKeys(event: KeyboardEvent) {
  if (event.ctrlKey || event.metaKey || event.altKey || !(/^\d$/.test(event.key) || event.key === 'Backspace')) return;
  event.preventDefault(); pin.value = editPin(pin.value, event.key);
}
</script>

<template>
  <main class="pin-login">
    <aside class="login-context">
      <header class="login-brand"><span class="brand">pocket<span>pos</span></span>
        <button type="button" :aria-pressed="dark" aria-label="切換深色模式" @click="emit('theme')"><component :is="dark ? Sun : Moon" :stroke-width="1.8" aria-hidden="true" /></button>
      </header>
      <div class="login-clock">
        <p>{{ data.storeName ?? '店名尚未設定' }} · {{ data.registerName ?? '收銀機編號尚未設定' }}</p>
        <time :datetime="now.toISOString()">{{ time }}</time><p>{{ date }}</p>
      </div>
      <section aria-labelledby="staff-title">
        <h2 id="staff-title">誰要開始收銀？</h2>
        <div class="employee-grid">
          <button v-for="employee in data.employees" :key="employee.id" type="button" disabled class="employee-card">
            <span class="employee-avatar">{{ employee.name.slice(0, 1) }}</span><span>{{ employee.name }}<small>{{ employee.role }}</small></span>
          </button>
        </div>
        <p v-if="!data.employees.length" class="login-note">尚無可用的員工清單。請先使用已建立的帳號登入。</p>
      </section>
      <div class="login-note"><strong>開班前提醒</strong><p>請連線登入。交易保存在目前瀏覽器，清除資料前請先備份。</p></div>
      <button type="button" class="text-button" :aria-expanded="forgot" aria-controls="pin-help" @click="forgot = !forgot">忘記 PIN？找店長重設</button>
      <p v-if="forgot" id="pin-help" role="status">請聯絡店長。此版本尚未提供 PIN 設定與重設，請改用既有帳號密碼登入。</p>
    </aside>
    <section class="login-entry" :aria-labelledby="accountMode ? 'account-title' : 'pin-title'">
      <div class="login-entry-inner">
        <h1 :id="accountMode ? 'account-title' : 'pin-title'" ref="title" tabindex="-1">{{ accountMode ? '收銀員登入' : '輸入 4 位數 PIN' }}</h1>
        <p v-if="error" class="error" role="alert">{{ error }}</p>
        <button v-if="canRetry" ref="retryButton" type="button" class="session-retry" :aria-disabled="retrying || undefined" :aria-busy="retrying || undefined" @click="retry">重新確認登入狀態</button>
        <p v-if="canRetry" class="session-retry-status" role="status">{{ retrying ? '正在重新連線…' : '' }}</p>
        <div v-if="accountMode" class="account-entry"><slot /></div>
        <div v-else class="pin-entry" @keydown="pinKeys">
          <p id="pin-availability" class="login-note">{{ pinUnavailableMessage }}</p>
          <div class="pin-field" tabindex="0" role="group" aria-label="4 位數 PIN 輸入區" aria-describedby="pin-availability pin-count">
            <span v-for="index in 4" :key="index" class="pin-dot" :class="{ filled: index <= pin.length }" aria-hidden="true"></span>
          </div>
          <p id="pin-count" class="pin-count" aria-live="polite">已輸入 {{ pin.length }} 位，共 4 位</p>
          <div class="pin-keypad" role="group" aria-label="PIN 數字鍵盤">
            <button v-for="key in ['1','2','3','4','5','6','7','8','9','Clear','0','Backspace']" :key="key" type="button" :aria-label="key === 'Clear' ? '清除全部' : key === 'Backspace' ? '刪除一位' : `數字 ${key}`" @click="pin = editPin(pin, key)"><Delete v-if="key === 'Backspace'" :stroke-width="1.8" aria-hidden="true" /><template v-else>{{ key === 'Clear' ? '清除' : key }}</template></button>
          </div>
          <PinFeedback :failure="failure" />
          <button class="primary" type="button" disabled aria-describedby="pin-availability">PIN 登入尚未開放</button>
          <p class="login-note">剩餘次數與鎖定狀態尚未提供。此處不進行 PIN 驗證，請勿輸入實際 PIN。</p>
        </div>
        <button type="button" class="text-button login-mode" @click="switchMode">{{ accountMode ? '查看 PIN 登入' : '改用帳號密碼登入' }}</button>
      </div>
    </section>
  </main>
</template>

<style scoped>
.pin-login { display:grid; grid-template-columns:minmax(0,4fr) minmax(0,5fr); min-height:100dvh; }
.login-context { background:var(--ac-surface); border-right:var(--ac-line) solid var(--ac-border); padding:var(--ac-s8) var(--ac-s12); display:flex; flex-direction:column; gap:var(--ac-s6); }
.login-brand { display:flex; align-items:center; justify-content:space-between; gap:var(--ac-s4); }
.login-brand .brand { display:flex; align-items:baseline; font-size:var(--ac-text-2xl); }
.login-brand .brand span { font-size:inherit; margin:0; font-weight:400; color:inherit; }
.login-clock p { color:var(--ac-text-muted); margin:0; }
.login-clock time { font-size:var(--ac-s16); font-weight:300; font-variant-numeric:tabular-nums; }
.login-entry { display:grid; place-items:center; padding:var(--ac-s8); min-width:0; }
.login-entry-inner { width:100%; max-width:var(--ac-login); }
.login-entry h1 { font-size:var(--ac-text-xl); }
.login-note { background:var(--ac-key); padding:var(--ac-s4); border-radius:var(--ac-r3); color:var(--ac-text-muted); font-size:var(--ac-text-sm); }
.login-note p { margin:var(--ac-s2) 0 0; }
.employee-grid { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:var(--ac-s3); }
.employee-card { display:flex; align-items:center; gap:var(--ac-s3); text-align:left; }
.employee-card small { display:block; }
.employee-avatar { padding:var(--ac-s3); border-radius:50%; background:var(--ac-tint); }
.pin-field { display:flex; justify-content:center; gap:var(--ac-s6); padding:var(--ac-s4); border-radius:var(--ac-r2); }
.pin-field:focus-visible { outline:var(--ac-focus-width) solid var(--ac-focus); }
.pin-dot { width:var(--ac-s6); height:var(--ac-s6); border-radius:50%; border:var(--ac-focus-width) solid var(--ac-border-strong); }
.pin-dot.filled { background:var(--ac-text); border-color:var(--ac-text); }
.pin-count { text-align:center; font-size:var(--ac-text-sm); color:var(--ac-text-muted); }
.pin-keypad { display:grid; grid-template-columns:repeat(3,minmax(0,1fr)); gap:var(--ac-s3); margin-bottom:var(--ac-s6); }
.pin-keypad button { height:var(--ac-s16); background:var(--ac-key); border:0; box-shadow:var(--ac-key-shadow); font-size:var(--ac-text-xl); border-radius:var(--ac-r4); }
.login-mode { width:100%; }
.session-retry { width:100%; min-height:44px; }
.session-retry-status { min-height:1.7em; margin:var(--ac-s2) 0; color:var(--ac-text-muted); }
@media (max-width:1100px) { .login-context { padding:var(--ac-s6); gap:var(--ac-s4); } .login-entry { padding:var(--ac-s6); } }
@media (max-width:639px) { .pin-login { display:flex; flex-direction:column; } .login-context { padding:var(--ac-s4); gap:var(--ac-s3); border-right:0; border-bottom:var(--ac-line) solid var(--ac-border); } .login-clock time { font-size:var(--ac-text-2xl); } .login-context section,.login-context>.login-note { display:none; } .login-entry { padding:var(--ac-s6) var(--ac-s4); } }
</style>
