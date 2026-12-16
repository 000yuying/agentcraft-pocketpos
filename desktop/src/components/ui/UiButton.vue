<script setup lang="ts">
import { LoaderCircle } from "@lucide/vue";
withDefaults(defineProps<{ variant?: 'primary'|'secondary'|'icon'|'key'; disabled?: boolean; loading?: boolean; label?: string; payment?: boolean; pin?: boolean }>(), {variant:'primary'});
</script>
<template><button type="button" class="ac-button" :class="[variant, {payment, pin}]" :disabled="disabled || loading" :aria-busy="loading || undefined" :aria-label="label"><LoaderCircle :stroke-width="1.8" aria-hidden="true" v-if="loading" class="ac-spinner"/><span :class="{'ac-button-content-loading':loading}"><slot /></span></button></template>
