<script setup lang="ts">
import { X } from "@lucide/vue";
import {ref,watch,nextTick,onUnmounted} from 'vue';
import UiButton from './UiButton.vue';
const props=defineProps<{open:boolean; title:string}>();
const emit=defineEmits<{close:[]}>();
const dialog=ref<HTMLDialogElement>();
let previous:HTMLElement|null=null;
watch(()=>props.open,async open=>{await nextTick(); if(open){previous=document.activeElement as HTMLElement; dialog.value?.showModal();} else {dialog.value?.close(); previous?.focus();}},{immediate:true});
onUnmounted(()=>{dialog.value?.close(); previous?.focus();});
</script>
<template><dialog ref="dialog" class="ac-dialog" :aria-label="title" @cancel.prevent="emit('close')"><header><h2>{{title}}</h2><UiButton variant="icon" label="關閉對話框" @click="emit('close')"><X :stroke-width="1.8" aria-hidden="true" /></UiButton></header><slot /></dialog></template>