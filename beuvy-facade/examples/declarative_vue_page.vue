<template>
  <main class="w-full h-full flex flex-col overflow-hidden bg-[#f1f5f9]">
    <header class="w-full shrink-0 flex flex-col gap-2 p-4 bg-[#ffffff] border-b border-[#e2e8f0]">
      <div class="flex flex-col gap-2" :class="language === 'en' ? '' : 'hidden'">
        <h1>{{ props.title }}</h1>
        <p>{{ props.subtitle }}</p>
        <p>Status: {{ ui.status }}</p>
        <button class="button-root w-[170px]" @click="language = 'zh'">中文</button>
      </div>
      <div class="flex flex-col gap-2" :class="language === 'zh' ? '' : 'hidden'">
        <h1>Beuvy 声明式示例</h1>
        <p>Vue 风格模板、Rust 属性与动作分发</p>
        <p>运行状态：{{ ui.status }}</p>
        <button class="button-root w-[170px]" @click="language = 'en'">English</button>
      </div>
    </header>

    <section class="flex-1 min-h-0 w-full overflow-y-scroll flex flex-col items-center p-4">
      <div class="flex flex-col gap-4 w-full max-w-[700px] border rounded-panel p-4 bg-[#ffffff]">
        <section class="flex flex-col gap-2" :class="language === 'en' ? '' : 'hidden'">
          <section class="flex gap-2 flex-wrap">
            <button
              class="button-root w-[170px]"
              @click="localTab = 'overview'"
              :class="localTab === 'overview' ? 'bg-[#dbeafe] border-[#60a5fa]' : ''"
            >
              Local Overview
            </button>
            <button
              class="button-root w-[170px]"
              @click="localTab = 'inventory'"
              :class="localTab === 'inventory' ? 'bg-[#dbeafe] border-[#60a5fa]' : ''"
            >
              Local Inventory
            </button>
            <button class="button-root w-[170px]" @click="setStatus('Ready')">Set Ready</button>
            <button class="button-root w-[170px]" @click="setStatus('Busy')">Set Busy</button>
          </section>

          <input v-model="ui.search" placeholder="Filter items" size="32" />

          <p v-if="ui.search === ''">Type a keyword to filter the list.</p>
          <p v-else>Search: {{ ui.search }}</p>

          <p>Trip schedule</p>
          <input type="date" name="trip-date" v-model="ui.trip_date" min="2024-01-01" max="2024-12-31" />
          <input type="time" name="trip-time" v-model="ui.trip_time" min="08:00" max="18:00" step="900" />
          <input type="date" name="return-date" value="2024-06-01" min="2024-01-01" max="2024-12-31" disabled />
          <p>Selected: {{ ui.trip_date }} {{ ui.trip_time }}</p>

          <ul v-if="localTab === 'inventory'" class="flex flex-col gap-2">
            <li v-for="item in props.items">
              {{ item.name }}: {{ item.count }}
            </li>
          </ul>
          <p v-else>Switch to inventory to see Rust-provided data.</p>

          <table class="flex flex-col gap-2 w-full max-w-[700px] border rounded-panel p-2">
            <caption class="text-[12px] text-secondary">Inventory — {{ props.title }} — {{ props.items.length }} items</caption>
            <thead class="flex flex-col">
              <tr class="grid grid-cols-[48px_1fr_84px_120px] gap-2 items-center">
                <th class="text-left">No.</th>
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
                    <span v-if="item.count === 0">Empty</span>
                    <span v-else>{{ item.count }}</span>
                  </td>
                  <td>
                    <button class="button-root w-full" @click="setStatus('Busy')">Set Busy</button>
                  </td>
                </tr>
              </template>
              <tr class="grid grid-cols-[200px_1fr_96px] gap-2 items-center">
                <td colspan="3" class="text-center bg-[#f1f5f9] rounded-panel p-1">Summary: {{ props.subtitle }} — {{ props.items.length }} rows</td>
              </tr>
            </tbody>
            <tfoot class="flex flex-col">
              <tr class="grid grid-cols-[48px_1fr_84px_120px] gap-2 items-center">
                <td>{{ props.items.length }}</td>
                <td colspan="3" :class="props.items.length === 0 ? 'opacity-50' : 'bg-[#dbeafe]'">Total — {{ props.title }}</td>
              </tr>
            </tfoot>
          </table>
        </section>

        <section class="flex flex-col gap-2" :class="language === 'zh' ? '' : 'hidden'">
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

          <p>行程安排</p>
          <input type="date" name="trip-date" v-model="ui.trip_date" min="2024-01-01" max="2024-12-31" />
          <input type="time" name="trip-time" v-model="ui.trip_time" min="08:00" max="18:00" step="900" />
          <input type="date" name="return-date" value="2024-06-01" min="2024-01-01" max="2024-12-31" disabled />
          <p>已选：{{ ui.trip_date }} {{ ui.trip_time }}</p>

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
        </section>
      </div>
    </section>

    <footer class="w-full shrink-0 flex flex-col gap-2 p-4 bg-[#ffffff] border-t border-[#e2e8f0]">
      <div class="flex flex-col gap-2" :class="language === 'en' ? '' : 'hidden'">
        <p class="text-[12px] text-secondary">Footer — {{ props.title }} — {{ props.items.length }} items</p>
      </div>
      <div class="flex flex-col gap-2" :class="language === 'zh' ? '' : 'hidden'">
        <p class="text-[12px] text-secondary">页脚 — {{ props.title }} — 共 {{ props.items.length }} 项</p>
      </div>
    </footer>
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
let language = "en";
let localTab: LocalTab = "overview";
</script>
