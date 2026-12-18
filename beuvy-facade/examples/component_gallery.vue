<template>
  <FocusScope :autofocus="true" class="w-full h-full flex flex-col items-center justify-center gap-4 bg-[#eef2f8]">
    <header class="w-[960px] flex items-center gap-3">
      <h1 class="text-[24px] font-bold flex-1">Beuvy · Field kit / Vue</h1>
      <Badge size="small" variant="success"><span class="text-[#ffffff]">Online</span></Badge>
      <button class="button-root w-[128px]" @click="openReset()">Reset kit</button>
    </header>
    <div class="flex items-start gap-4">
      <section class="w-[460px] flex flex-col gap-4 p-4 bg-[#ffffff] rounded-panel border border-[#dbe3ee]">
        <p class="text-[18px] font-bold">Quick access</p>
        <div class="flex items-center gap-3">
          <Tooltip text="Equip a health potion"><ItemSlot icon="HP" :count="8" :selected="equipped" @activate="equip()" /></Tooltip>
          <ItemSlot icon="MP" :count="3" />
          <SkillSlot icon="S" keyHint="Q" :remaining="remaining" :duration="5" :disabled="locked" @activate="cast()" />
          <p class="text-secondary">Select S for a 5s cooldown</p>
        </div>
        <div class="flex items-center gap-3">
          <DragSource id="Potion" kind="item" @cancel="cancelDrag()" class="bg-[#e0f2fe] rounded-panel p-3"><span>Drag potion</span></DragSource>
          <DropTarget accepts="item" @drop="equip()" class="border border-[#60a5fa] rounded-panel p-3"><span>{{ target }}</span></DropTarget>
        </div>
        <div class="flex items-center gap-3">
          <Switch :checked="hints" @change="toggleHints()" size="small" />
          <span>Show tips</span>
        </div>
        <UiTransition :show="hints" effect="slide" :duration="180">
          <p class="text-secondary">Drag the potion or click HP to equip it.</p>
        </UiTransition>
        <div class="flex items-center gap-3">
          <Popover>
            <slot name="trigger"><p class="p-2 bg-[#eef2ff] rounded-panel">Details</p></slot>
            <slot name="content"><p>Potions restore 50 HP.</p></slot>
          </Popover>
          <ContextMenu>
            <slot name="trigger"><p class="p-2 bg-[#eef2ff] rounded-panel">Right-click options</p></slot>
            <slot name="content"><button class="button-root" @click="openReset()">Reset kit</button></slot>
          </ContextMenu>
        </div>
      </section>
      <section class="w-[484px] flex flex-col gap-3 p-4 bg-[#ffffff] rounded-panel border border-[#dbe3ee]">
        <p class="text-[18px] font-bold">Supplies · 10,000 crates</p>
        <Tabs>
          <slot name="header">
            <Tab :active="list" @select="listView()">List</Tab>
            <Tab :active="grid" @select="gridView()">Grid</Tab>
          </slot>
          <slot name="content">
            <UiTransition :show="list" :duration="0">
              <VirtualList :itemHeight="36" class="w-[438px] h-[252px]">
                <template v-for="item in items" :key="item.id"><p class="w-full p-2 bg-[#f1f5f9]">{{ item.name }}</p></template>
              </VirtualList>
            </UiTransition>
            <UiTransition :show="grid" :duration="0">
              <VirtualGrid :columns="4" :rowHeight="42" class="w-[438px] h-[252px]">
                <template v-for="item in items" :key="item.id"><p class="p-2 bg-[#e0f2fe] rounded-panel">{{ item.code }}</p></template>
              </VirtualGrid>
            </UiTransition>
          </slot>
        </Tabs>
      </section>
    </div>
    <Toast :text="notice" :timeout="3" />
    <Dialog :open="dialog" @dismiss="closeReset()" class="w-[320px] gap-3">
      <p class="font-bold">Restore the default kit?</p>
      <button class="button-root" @click="closeReset()">Cancel</button>
      <button class="button-root" @click="resetKit()">Restore</button>
    </Dialog>
  </FocusScope>
</template>
