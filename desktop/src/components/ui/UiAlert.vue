<script setup lang="ts">
import { Info, TriangleAlert } from "@lucide/vue";defineProps<{tone:'warning'|'danger'|'info'}>();</script>
<template><div class="ac-alert" :class="tone" :role="tone==='danger' ? 'alert' : 'status'"><Info :stroke-width="1.8" aria-hidden="true" v-if="tone==='info'"/><TriangleAlert :stroke-width="1.8" aria-hidden="true" v-else/><div><slot /></div></div></template>