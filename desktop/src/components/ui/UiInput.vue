<script setup lang="ts">
import { TriangleAlert } from "@lucide/vue";
defineProps<{ id: string; label: string; error?: string; disabled?: boolean; placeholder?: string }>();
const model = defineModel<string>();
</script>
<template><div class="ac-field"><label :for="id">{{ label }}</label><input :id="id" v-model="model" :disabled="disabled" :placeholder="placeholder" :aria-invalid="!!error" :aria-describedby="error ? id+'-error' : undefined" /><p v-if="error" :id="id+'-error'" class="ac-error"><TriangleAlert :stroke-width="1.8" aria-hidden="true" /> {{ error }}</p></div></template>
