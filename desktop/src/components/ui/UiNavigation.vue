<script setup lang="ts">
import type {Component} from 'vue';
withDefaults(defineProps<{items: {id:string;label:string;icon?:Component;disabled?:boolean}[]; modelValue:string; loading?:boolean; variant?:'tabs'|'sidebar'|'bottom'; label:string}>(),{variant:'tabs'});
const emit=defineEmits<{ 'update:modelValue':[value:string] }>();
</script>
<template><nav class="ac-navigation" :class="variant" :aria-label="label" :aria-busy="loading || undefined"><button v-for="item in items" :key="item.id" type="button" :disabled="item.disabled || loading" :aria-current="modelValue===item.id ? 'page' : undefined" @click="emit('update:modelValue',item.id)"><component v-if="item.icon" :is="item.icon" :stroke-width="1.8" aria-hidden="true" />{{item.label}}</button></nav></template>