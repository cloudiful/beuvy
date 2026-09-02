<template>
  <main class="flex flex-col gap-5">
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

    <table class="flex flex-col">
      <thead>
        <tr>
          <th>Item</th>
          <th>Count</th>
        </tr>
      </thead>
      <tbody>
        <template v-for="item in props.items">
          <tr>
            <td>{{ item.name }}</td>
            <td>{{ item.count }}</td>
          </tr>
        </template>
      </tbody>
      <tfoot>
        <tr>
          <td>Total</td>
          <td>{{ props.items.length }}</td>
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
