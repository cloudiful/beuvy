<template>
  <div class="w-full h-full flex-col">
    <h1 class="text-title">{{ heading }}</h1>
    <p class="text-body">{{ label }}</p>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";

defineProps<{ title: string; count: number }>();

let label = "ready";
const heading = computed(() => label);
</script>

<style>
@utility minimal-home {
  @apply flex;
}
</style>
