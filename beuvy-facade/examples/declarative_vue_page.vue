<template>
  <main class="w-full h-full flex flex-col overflow-hidden bg-[#f1f5f9]">
    <header class="w-full shrink-0 flex justify-center px-4 py-2 bg-[#ffffff] border-b border-[#e2e8f0]">
      <div class="w-full max-w-[980px] flex items-center gap-3">
        <h1 class="text-[20px] font-bold flex-1">Beuvy · Vue</h1>
        <div class="flex items-center gap-3" :class="language === 'en' ? '' : 'hidden'">
          <p class="text-secondary">Status: {{ ui.status }}</p>
          <button class="button-root w-[100px]" @click="language = 'zh'">中文</button>
        </div>
        <div class="flex items-center gap-3" :class="language === 'zh' ? '' : 'hidden'">
          <p class="text-secondary">运行状态：{{ ui.status }}</p>
          <button class="button-root w-[100px]" @click="language = 'en'">English</button>
        </div>
      </div>
    </header>
    <section class="flex-1 min-h-0 w-full overflow-y-scroll flex flex-col items-center p-4">
      <div class="w-full max-w-[980px] flex flex-wrap items-start gap-4" :class="language === 'en' ? '' : 'hidden'">
        <section class="w-full max-w-[376px] flex flex-col gap-3 border border-[#e2e8f0] rounded-panel p-4 bg-[#ffffff]">
          <p class="text-[18px] font-bold">Trip schedule</p>
          <p class="text-secondary">Departure date</p>
          <input type="date" name="trip-date" v-model="ui.trip_date" min="2024-01-01" max="2024-12-31" />
          <p class="text-secondary">Departure time</p>
          <input type="time" name="trip-time" v-model="ui.trip_time" min="08:00" max="18:00" step="900" />
          <p class="text-secondary">Return date · locked</p>
          <input type="date" name="return-date" value="2024-06-01" min="2024-01-01" max="2024-12-31" disabled />
          <p class="bg-[#eff6ff] rounded-panel p-2">Selected: {{ ui.trip_date }} · {{ ui.trip_time }}</p>
          <div class="grid grid-cols-2 gap-2">
            <button class="button-root" @click="setStatus('Ready')">Set Ready</button>
            <button class="button-root" @click="setStatus('Busy')">Set Busy</button>
          </div>
        </section>
        <section class="w-[588px] max-w-full flex flex-col gap-3 border border-[#e2e8f0] rounded-panel p-4 bg-[#ffffff]">
          <p class="text-[18px] font-bold">Inventory · {{ props.items.length }}</p>
          <div class="grid grid-cols-2 gap-2">
            <button class="button-root" @click="localTab = 'overview'" :class="localTab === 'overview' ? 'bg-[#dbeafe] border-[#60a5fa]' : ''">Table</button>
            <button class="button-root" @click="localTab = 'inventory'" :class="localTab === 'inventory' ? 'bg-[#dbeafe] border-[#60a5fa]' : ''">List</button>
          </div>
          <input class="input-root w-full" v-model="ui.search" placeholder="Item name" size="32" />
          <ul class="flex flex-col gap-2" :class="localTab === 'inventory' ? '' : 'hidden'">
            <li v-for="item in props.items">{{ item.name }}: {{ item.count }}</li>
          </ul>
          <table class="flex flex-col gap-2 w-full" :class="localTab === 'overview' ? '' : 'hidden'">
            <caption class="text-[12px] text-secondary">{{ ui.search }}</caption>
            <thead class="flex flex-col bg-[#f1f5f9] rounded-panel py-2">
              <tr class="grid grid-cols-[48px_1fr_84px_120px] gap-2 items-center">
                <th class="text-center">No.</th><th>Item</th><th class="text-center">Count</th><th class="text-center">Action</th>
              </tr>
            </thead>
            <tbody class="flex flex-col gap-2">
              <template v-for="(item, index) in props.items">
                <tr class="grid grid-cols-[48px_1fr_84px_120px] gap-2 items-center">
                  <td class="text-center text-secondary">{{ index }}</td>
                  <td>{{ item.name }}</td>
                  <td class="flex justify-center"><span v-if="item.count === 0">Empty</span><span v-else>{{ item.count }}</span></td>
                  <td><button class="button-root w-full" @click="setStatus('Busy')">Set Busy</button></td>
                </tr>
              </template>
            </tbody>
            <tfoot class="flex flex-col border-t border-[#e2e8f0] pt-2">
              <tr class="grid grid-cols-4"><td colspan="4">Total: {{ props.items.length }}</td></tr>
            </tfoot>
          </table>
        </section>
      </div>
      <div class="w-full max-w-[980px] flex flex-wrap items-start gap-4" :class="language === 'zh' ? '' : 'hidden'">
        <section class="w-full max-w-[376px] flex flex-col gap-3 border border-[#e2e8f0] rounded-panel p-4 bg-[#ffffff]">
          <p class="text-[18px] font-bold">行程安排</p>
          <p class="text-secondary">出发日期</p>
          <input type="date" name="trip-date" v-model="ui.trip_date" min="2024-01-01" max="2024-12-31" />
          <p class="text-secondary">出发时间</p>
          <input type="time" name="trip-time" v-model="ui.trip_time" min="08:00" max="18:00" step="900" />
          <p class="text-secondary">返程日期 · 已锁定</p>
          <input type="date" name="return-date" value="2024-06-01" min="2024-01-01" max="2024-12-31" disabled />
          <p class="bg-[#eff6ff] rounded-panel p-2">已选：{{ ui.trip_date }} · {{ ui.trip_time }}</p>
          <div class="grid grid-cols-2 gap-2">
            <button class="button-root" @click="setStatus('就绪')">设为就绪</button>
            <button class="button-root" @click="setStatus('忙碌')">设为忙碌</button>
          </div>
        </section>
        <section class="w-[588px] max-w-full flex flex-col gap-3 border border-[#e2e8f0] rounded-panel p-4 bg-[#ffffff]">
          <p class="text-[18px] font-bold">库存 · {{ props.items.length }}</p>
          <div class="grid grid-cols-2 gap-2">
            <button class="button-root" @click="localTab = 'overview'" :class="localTab === 'overview' ? 'bg-[#dbeafe] border-[#60a5fa]' : ''">表格</button>
            <button class="button-root" @click="localTab = 'inventory'" :class="localTab === 'inventory' ? 'bg-[#dbeafe] border-[#60a5fa]' : ''">列表</button>
          </div>
          <input class="input-root w-full" v-model="ui.search" placeholder="物品名称" size="32" />
          <ul class="flex flex-col gap-2" :class="localTab === 'inventory' ? '' : 'hidden'">
            <li v-for="item in props.items">{{ item.name }}：{{ item.count }}</li>
          </ul>
          <table class="flex flex-col gap-2 w-full" :class="localTab === 'overview' ? '' : 'hidden'">
            <caption class="text-[12px] text-secondary">{{ ui.search }}</caption>
            <thead class="flex flex-col bg-[#f1f5f9] rounded-panel py-2">
              <tr class="grid grid-cols-[48px_1fr_84px_120px] gap-2 items-center">
                <th class="text-center">序号</th><th>物品</th><th class="text-center">数量</th><th class="text-center">操作</th>
              </tr>
            </thead>
            <tbody class="flex flex-col gap-2">
              <template v-for="(item, index) in props.items">
                <tr class="grid grid-cols-[48px_1fr_84px_120px] gap-2 items-center">
                  <td class="text-center text-secondary">{{ index }}</td>
                  <td>{{ item.name }}</td>
                  <td class="flex justify-center"><span v-if="item.count === 0">空</span><span v-else>{{ item.count }}</span></td>
                  <td><button class="button-root w-full" @click="setStatus('忙碌')">设为忙碌</button></td>
                </tr>
              </template>
            </tbody>
            <tfoot class="flex flex-col border-t border-[#e2e8f0] pt-2">
              <tr class="grid grid-cols-4"><td colspan="4">总计：{{ props.items.length }}</td></tr>
            </tfoot>
          </table>
        </section>
      </div>
    </section>
    <footer class="w-full shrink-0 flex justify-center py-2">
      <p class="text-[12px] text-secondary" :class="language === 'en' ? '' : 'hidden'">{{ props.subtitle }}</p>
      <p class="text-[12px] text-secondary" :class="language === 'zh' ? '' : 'hidden'">Vue 风格模板、Rust 属性与动作分发</p>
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
