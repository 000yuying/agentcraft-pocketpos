<script setup lang="ts">
import { LoaderCircle, LockKeyhole, Moon, Search, Sun, Wrench } from '@lucide/vue';
import { nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import { errorPages, type ErrorKind } from '../errorPages';
import UiButton from './ui/UiButton.vue';
const props = defineProps<{ kind: ErrorKind; dark?: boolean; retrying?: boolean; retryFailed?: boolean; path?: string; homeLabel?: string }>();
const emit = defineEmits<{ retry: []; home: []; theme: [] }>();
const title = ref<HTMLElement | null>(null);
const previousTitle = typeof document === 'undefined' ? '' : document.title;
async function announce() {
  document.title = `${errorPages[props.kind].title}｜PocketPOS`;
  await nextTick(); title.value?.focus();
}
onMounted(announce);
watch(() => props.kind, announce);
onUnmounted(() => { document.title = previousTitle; });
// 重試中不用 disabled，按鈕停用會讓鍵盤焦點掉到 body。
function retry() { if (!props.retrying) emit('retry'); }
</script>
<template>
  <div class="error-page">
    <header class="error-header">
      <span class="error-brand" aria-label="PocketPOS"><svg class="logo" width="32" height="32" viewBox="0 0 48 48" aria-hidden="true"><rect x="5" y="17" width="38" height="26" rx="9" fill="var(--ac-primary)"/><circle cx="24" cy="15" r="10" fill="var(--ac-logo-coin)"/><path d="M14.2 17a10 10 0 0 0 19.6 0z" fill="var(--ac-logo-coin-shade)"/></svg><span>pocket<span class="error-brand-light">pos</span></span></span>
      <UiButton variant="icon" label="切換深色模式" :aria-pressed="dark" @click="$emit('theme')"><component :is="dark ? Sun : Moon" :size="22" :stroke-width="1.8" aria-hidden="true" /></UiButton>
    </header>
    <main class="error-body" :class="`error-${kind}`" aria-labelledby="error-title">
      <span class="error-icon"><component :is="kind === '404' ? Search : kind === '403' ? LockKeyhole : Wrench" :size="52" :stroke-width="1.8" aria-hidden="true" /></span>
      <b v-if="kind !== 'maintenance'" class="error-code">{{ kind }}</b>
      <h1 id="error-title" ref="title" tabindex="-1">{{ errorPages[kind].title }}</h1>
      <p>{{ errorPages[kind].description }}</p>
      <code v-if="kind === '404' && path" class="error-path">{{ path }}</code>
      <div class="error-actions">
        <template v-if="kind === '404'">
          <button type="button" class="ac-button primary" @click="$emit('home')">回到首頁</button>
        </template>
        <template v-else>
          <button type="button" class="ac-button primary" :aria-disabled="retrying || undefined" :aria-busy="retrying || undefined" @click="retry"><LoaderCircle v-if="retrying" class="ac-spinner" :stroke-width="1.8" aria-hidden="true" />重新整理</button>
          <button v-if="kind !== 'maintenance'" type="button" class="ac-button secondary" @click="$emit('home')">{{ homeLabel ?? '回到首頁' }}</button>
        </template>
      </div>
      <p class="error-status" role="status">{{ retrying ? '正在重新連線…' : retryFailed ? '重試後仍無法完成，請稍後再試。' : '' }}</p>
      <slot />
    </main>
  </div>
</template>
<style>
body{margin:0}
.error-page{min-height:100dvh;background:var(--ac-bg);color:var(--ac-text);font:14px/1.7 var(--ac-font)}
.error-page *{box-sizing:border-box}
.error-header{height:64px;border-bottom:1px solid var(--ac-border);background:var(--ac-surface);padding:0 32px;display:flex;align-items:center;justify-content:space-between}
.error-brand{display:flex;align-items:center;gap:10px;font-size:20px;font-weight:600;letter-spacing:-.04em}
.error-brand-light{font-weight:300}
.error-body{min-height:calc(100dvh - 64px);padding:48px 32px;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:14px;text-align:center}
.error-body h1{font-size:22px;line-height:1.4;margin:0}
/* 標題只由程式移入焦點供報讀，不可操作，因此不畫外框；按鈕的焦點框不受影響。 */
.error-body h1:focus{outline:none}
.error-body p{max-width:340px;margin:0;color:var(--ac-text-muted)}
.error-icon{width:104px;height:104px;border-radius:32px;display:flex;align-items:center;justify-content:center;background:var(--ac-brand-soft);color:var(--ac-primary)}
.error-code{font:700 44px/1.3 var(--ac-mono);letter-spacing:.04em;color:var(--ac-text-muted)}
.error-500 .error-icon{background:var(--ac-danger-bg);color:var(--ac-danger)}
.error-500 .error-code{color:var(--ac-danger)}
.error-403 .error-icon{background:var(--ac-warning-bg);color:var(--ac-warning)}
.error-403 .error-code{color:var(--ac-warning)}
.error-maintenance .error-icon{background:var(--ac-info-bg);color:var(--ac-info)}
.error-path{max-width:min(340px,100%);padding:6px 10px;border-radius:8px;background:var(--ac-key);color:var(--ac-text-muted);font:12px/1.6 var(--ac-mono);overflow-wrap:anywhere}
.error-actions{display:flex;gap:8px;justify-content:center;flex-wrap:wrap;max-width:100%}
.error-page .error-actions button{width:auto;max-width:100%;margin:0;padding-block:10px}
.error-actions button[aria-disabled="true"]{cursor:progress}
.error-status{min-height:1.7em}
@media(max-width:639px){.error-header{height:56px;padding:0 18px}.error-body{min-height:calc(100dvh - 56px);padding:24px 32px}.error-brand{font-size:18px}.error-brand svg{width:28px;height:28px}}
</style>
