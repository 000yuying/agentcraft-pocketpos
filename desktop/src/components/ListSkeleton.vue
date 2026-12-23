<script setup lang="ts">
defineProps<{ label: string }>();
</script>
<template>
  <section class="list-skeleton" aria-busy="true" :aria-label="label" role="status">
    <p>{{ label }}</p>
    <div v-for="row in 3" :key="row" class="skeleton-row" aria-hidden="true">
      <span></span><span></span><span></span>
    </div>
  </section>
</template>
