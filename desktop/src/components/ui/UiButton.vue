<script setup lang="ts">
withDefaults(defineProps<{ variant?: 'primary'|'secondary'|'icon'|'key'; disabled?: boolean; loading?: boolean; label?: string; payment?: boolean; pin?: boolean }>(), {variant:'primary'});
</script>
<template><button type="button" class="ac-button" :class="[variant, {payment, pin}]" :disabled="disabled || loading" :aria-busy="loading || undefined" :aria-label="label"><span v-if="loading" aria-hidden="true">◌ </span><slot /></button></template>
