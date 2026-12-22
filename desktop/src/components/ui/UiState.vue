<script setup lang="ts">
import { LoaderCircle, Package, Search, WifiOff, Wrench } from "@lucide/vue";
import UiButton from './UiButton.vue';
defineProps<{kind:'empty'|'loading'|'offline'|'404'|'500'; title:string; description:string; action:string}>();
defineEmits<{action:[]}>();
</script>
<template><section class="ac-state" :class="{'is-empty': kind==='empty'}" :aria-busy="kind==='loading'"><component :is="{empty:Package,loading:LoaderCircle,offline:WifiOff,'404':Search,'500':Wrench}[kind]" :size="52" :stroke-width="1.8" aria-hidden="true" :class="{'ac-spinner':kind==='loading'}" /><h2>{{title}}</h2><p>{{description}}</p><div v-if="kind==='loading'" class="ac-skeleton" aria-hidden="true"></div><slot name="action"><UiButton :loading="kind==='loading'" @click="$emit('action')">{{action}}</UiButton></slot></section></template>