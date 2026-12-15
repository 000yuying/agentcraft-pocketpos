<script setup lang="ts">withDefaults(defineProps<{tone?:'neutral'|'success'|'warning'|'danger'}>(),{tone:'neutral'});</script>
<template><span class="ac-badge" :class="tone"><slot /></span></template>
