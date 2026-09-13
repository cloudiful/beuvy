<template>
  <div class="w-full h-full flex-col">
    <h1 class="text-title">{{ props.title }}</h1>
    <ul class="flex-col">
      <li v-for="entry in props.entries">{{ entry.label }}</li>
    </ul>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import type { InventoryPageProps } from "@/generated/page-props";

const props = defineProps<InventoryPageProps>();

let filter = "all";
const heading = computed(() => filter);
</script>

<style>
@utility codegen-inventory {
  @apply flex;
}
</style>
