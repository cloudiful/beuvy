<template>
  <main class="flex flex-col gap-4 w-[640px] max-h-[580px] overflow-hidden p-4">
    <section class="flex flex-col gap-2">
      <h1>{{ props.title }}</h1>
      <p>{{ props.subtitle }}</p>
      <p>Rust status: {{ ui.status }}</p>
    </section>

    <section class="flex gap-2 flex-wrap">
      <button
        class="button-root w-[170px]"
        @click="localTab = 'overview'"
        :class="localTab === 'overview' ? 'bg-[#dbeafe] border-[#60a5fa]' : ''"
      >
        Local overview
      </button>
      <button
        class="button-root w-[170px]"
        @click="localTab = 'inventory'"
        :class="localTab === 'inventory' ? 'bg-[#dbeafe] border-[#60a5fa]' : ''"
      >
        Local inventory
      </button>
      <button class="button-root w-[170px]" @click="setStatus('ready')">Rust set ready</button>
      <button class="button-root w-[170px]" @click="setStatus('busy')">Rust set busy</button>
    </section>

    <input v-model="ui.search" placeholder="Filter items" size="32" />

    <p v-if="ui.search === ''">Type to filter the list.</p>
    <p v-else>Search: {{ ui.search }}</p>

    <ul v-if="localTab === 'inventory'" class="flex flex-col gap-2">
      <li v-for="item in props.items">
        {{ item.name }} - {{ item.count }}
      </li>
    </ul>
    <p v-else>Switch to inventory to see the Rust-provided list.</p>

    <table class="flex flex-col gap-2 w-full max-w-[640px] overflow-hidden border rounded-panel p-2">
      <caption class="text-[12px] text-secondary">Inventory — {{ props.title }} — total {{ props.items.length }} items</caption>
      <thead class="flex flex-col">
        <tr class="grid grid-cols-[48px_1fr_84px_120px] gap-2 items-center">
          <th class="text-left">#</th>
          <th class="text-left">Item</th>
          <th class="text-center">Count</th>
          <th class="text-center">Action</th>
        </tr>
      </thead>
      <tbody class="flex flex-col gap-1">
        <template v-for="(item, index) in props.items">
          <tr class="grid grid-cols-[48px_1fr_84px_120px] gap-2 items-center">
            <td class="text-secondary">{{ index }}</td>
            <td :class="item.count > 3 ? 'bg-[#dbeafe]' : ''">{{ item.name }}</td>
            <td class="flex justify-center">
              <span v-if="item.count === 0">empty</span>
              <span v-else>{{ item.count }}</span>
            </td>
            <td>
              <button class="button-root w-full" @click="setStatus('busy')">Set busy</button>
            </td>
          </tr>
        </template>
        <tr class="grid grid-cols-[200px_1fr_96px] gap-2 items-center">
          <td colspan="3" class="text-center bg-[#f1f5f9] rounded-panel p-1">Spanned footer note for {{ props.subtitle }} — {{ props.items.length }} rows</td>
        </tr>
      </tbody>
      <tfoot class="flex flex-col">
        <tr class="grid grid-cols-[48px_1fr_84px_120px] gap-2 items-center">
          <td>{{ props.items.length }}</td>
          <td colspan="3" :class="props.items.length === 0 ? 'opacity-50' : 'bg-[#dbeafe]'">Total entries — {{ props.title }}</td>
        </tr>
      </tfoot>
    </table>
  </main>
</template>

<script setup lang="ts">
type LocalTab = "overview" | "inventory";

type InventoryItem = {
  name: string;
  count: number;
};

type DemoProps = {
  title: string;
  subtitle: string;
  items: InventoryItem[];
};

const props = defineProps<DemoProps>();
let localTab: LocalTab = "overview";
</script>
