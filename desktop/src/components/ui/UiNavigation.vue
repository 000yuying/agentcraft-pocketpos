<script setup lang="ts">
withDefaults(defineProps<{items: {id:string;label:string;icon?:string;disabled?:boolean}[]; modelValue:string; loading?:boolean; variant?:'tabs'|'sidebar'|'bottom'; label:string}>(),{variant:'tabs'});
const emit=defineEmits<{ 'update:modelValue':[value:string] }>();
</script>
<template><nav class="ac-navigation" :class="variant" :aria-label="label" :aria-busy="loading || undefined"><button v-for="item in items" :key="item.id" type="button" :disabled="item.disabled || loading" :aria-current="modelValue===item.id ? 'page' : undefined" @click="emit('update:modelValue',item.id)"><span v-if="item.icon" aria-hidden="true">{{item.icon}}</span>{{item.label}}</button></nav></template>