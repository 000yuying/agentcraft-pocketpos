<script setup lang="ts">
import { ref } from 'vue';
import ErrorPage from './ErrorPage.vue';
import type { ErrorKind } from '../errorPages';
defineProps<{ kind: ErrorKind; preview?: boolean }>();
const dark = ref(false);
try { dark.value = localStorage.getItem('pocketpos-theme') === 'dark'; } catch {}
document.documentElement.dataset.theme = dark.value ? 'dark' : 'light';
function toggleTheme() {
  dark.value = !dark.value;
  document.documentElement.dataset.theme = dark.value ? 'dark' : 'light';
  try { localStorage.setItem('pocketpos-theme', dark.value ? 'dark' : 'light'); } catch {}
}
const path = window.location.pathname;
function goHome() { window.location.assign('/'); }
function reload() { window.location.reload(); }
</script>
<template>
  <ErrorPage :kind="kind" :dark="dark" :path="path" @theme="toggleTheme" @home="goHome" @retry="reload">
    <p v-if="preview" role="note">開發預覽，並非實際服務狀態。</p>
  </ErrorPage>
</template>
