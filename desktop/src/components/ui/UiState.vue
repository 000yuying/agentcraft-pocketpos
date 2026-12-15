<script setup lang="ts">
import UiButton from './UiButton.vue';
defineProps<{kind:'empty'|'loading'|'offline'|'404'|'500'; title:string; description:string; action:string}>();
defineEmits<{action:[]}>();
</script>
<template><section class="ac-state" :aria-busy="kind==='loading'"><span aria-hidden="true">{{ {empty:'□',loading:'◌',offline:'☁',404:'?',500:'⚠'}[kind] }}</span><h2>{{title}}</h2><p>{{description}}</p><div v-if="kind==='loading'" class="ac-skeleton" aria-hidden="true"></div><slot name="action"><UiButton :loading="kind==='loading'" @click="$emit('action')">{{action}}</UiButton></slot></section></template>