<template>
  <div class="w-full h-full flex-col">
    <h1 class="text-title">{{ heading }}</h1>
    <button @click="demoRefresh()">Refresh</button>
    <button @click="demoSelectTab('home')">Home</button>
    <button @click="inventoryOpen(0)">Open</button>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import type { HomePageProps } from "@/generated/page-props";

interface LocalEntry {
  label: string;
  active: boolean;
}

type Tab = "home" | "inventory";

defineProps<HomePageProps>();
let tab: Tab = "home";
const heading = computed(() => tab);
</script>

<style>
@utility codegen-card {
  @apply flex;
}
</style>
