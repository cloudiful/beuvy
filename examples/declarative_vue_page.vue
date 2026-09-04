<template>
  <main class="flex flex-col gap-4 w-[700px] h-[580px] p-4">
    <section class="flex flex-col gap-2">
      <h1>{{ props.title }}</h1>
      <p>{{ props.subtitle }}</p>
      <p>运行状态：{{ ui.status }}</p>
    </section>

    <section class="flex gap-2 flex-wrap">
      <button
        class="button-root w-[170px]"
        @click="localTab = 'overview'"
        :class="localTab === 'overview' ? 'bg-[#dbeafe] border-[#60a5fa]' : ''"
      >
        本地总览
      </button>
      <button
        class="button-root w-[170px]"
        @click="localTab = 'inventory'"
        :class="localTab === 'inventory' ? 'bg-[#dbeafe] border-[#60a5fa]' : ''"
      >
        本地库存
      </button>
      <button class="button-root w-[170px]" @click="setStatus('就绪')">设为就绪</button>
      <button class="button-root w-[170px]" @click="setStatus('忙碌')">设为忙碌</button>
    </section>

    <input v-model="ui.search" placeholder="筛选物品" size="32" />

    <p v-if="ui.search === ''">输入关键词筛选列表。</p>
    <p v-else>搜索：{{ ui.search }}</p>

    <ul v-if="localTab === 'inventory'" class="flex flex-col gap-2">
      <li v-for="item in props.items">
        {{ item.name }}：{{ item.count }}
      </li>
    </ul>
    <p v-else>切换到库存查看 Rust 提供的数据。</p>

    <table class="flex flex-col gap-2 w-full max-w-[700px] border rounded-panel p-2">
      <caption class="text-[12px] text-secondary">库存 — {{ props.title }} — 共 {{ props.items.length }} 项</caption>
      <thead class="flex flex-col">
        <tr class="grid grid-cols-[48px_1fr_84px_120px] gap-2 items-center">
          <th class="text-left">序号</th>
          <th class="text-left">物品</th>
          <th class="text-center">数量</th>
          <th class="text-center">操作</th>
        </tr>
      </thead>
      <tbody class="flex flex-col gap-1">
        <template v-for="(item, index) in props.items">
          <tr class="grid grid-cols-[48px_1fr_84px_120px] gap-2 items-center">
            <td class="text-secondary">{{ index }}</td>
            <td :class="item.count > 3 ? 'bg-[#dbeafe]' : ''">{{ item.name }}</td>
            <td class="flex justify-center">
              <span v-if="item.count === 0">空</span>
              <span v-else>{{ item.count }}</span>
            </td>
            <td>
              <button class="button-root w-full" @click="setStatus('忙碌')">设为忙碌</button>
            </td>
          </tr>
        </template>
        <tr class="grid grid-cols-[200px_1fr_96px] gap-2 items-center">
          <td colspan="3" class="text-center bg-[#f1f5f9] rounded-panel p-1">合计备注：{{ props.subtitle }} — 共 {{ props.items.length }} 行</td>
        </tr>
      </tbody>
      <tfoot class="flex flex-col">
        <tr class="grid grid-cols-[48px_1fr_84px_120px] gap-2 items-center">
          <td>{{ props.items.length }}</td>
          <td colspan="3" :class="props.items.length === 0 ? 'opacity-50' : 'bg-[#dbeafe]'">总计 — {{ props.title }}</td>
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
