<template>
  <div class="w-full h-full flex-col">
    <h1 class="text-title">{{ title }}</h1>
    <p class="text-body">{{ summary }}</p>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";

const props = defineProps<{ title: string; description: string }>();

let expanded = false;
const summary = computed(() => (expanded ? props.title : "collapsed"));
</script>

<style>
@utility minimal-settings {
  @apply flex;
}
</style>
