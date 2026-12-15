<script setup lang="ts">
import { pinFailureText, type PinFailure } from '../pinLogin';
defineProps<{ failure: PinFailure | null }>();
</script>
<template>
  <p v-if="failure" class="error" role="alert">{{ pinFailureText(failure) }}</p>
</template>
