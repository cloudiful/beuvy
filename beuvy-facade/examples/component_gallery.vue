<template>
  <FocusScope class="kit-page">
    <header class="kit-header">
      <div class="w-[6px] h-[28px] bg-[#4f46ca] rounded-pill" />
      <h1 class="kit-title">Field kit</h1>
      <span class="kit-note flex-1">Beuvy / Vue</span>
      <Badge class="kit-pill" size="small">Online</Badge>
      <button class="kit-reset" @click="openReset()">Reset kit</button>
    </header>
    <div class="flex items-start gap-4">
      <section class="kit-card w-[444px]">
        <div class="kit-section">
          <p class="kit-heading">Quick access</p>
          <div class="flex items-center gap-2">
            <span class="kit-note">Tips</span>
            <Switch :checked="hints" @change="toggleHints()" size="small" />
          </div>
        </div>
        <div class="flex justify-between">
          <div class="flex flex-col items-center gap-1 w-[110px]">
            <Tooltip text="Equip a health potion"><ItemSlot class="kit-icon bg-[#fff1f2] border-[#fecdd3] text-[#be3452]" icon="HP" :count="8" :selected="equipped" @activate="equip()" /></Tooltip>
            <span class="kit-note">Health</span>
          </div>
          <div class="flex flex-col items-center gap-1 w-[110px]">
            <ItemSlot class="kit-icon bg-[#eaf4ff] border-[#bfdbfe] text-[#2460ac]" icon="MP" :count="3" />
            <span class="kit-note">Mana</span>
          </div>
          <div class="flex flex-col items-center gap-1 w-[110px]">
            <SkillSlot class="kit-icon bg-[#f3efff] border-[#ddd6fe] text-[#6540b2]" icon="S" keyHint="Q" :remaining="remaining" :duration="5" :disabled="locked" @activate="cast()" />
            <span class="kit-note">Shield</span>
          </div>
        </div>
        <div class="flex items-center gap-3">
          <DragSource id="Potion" kind="item" @cancel="cancelDrag()" class="kit-drag"><span class="text-[#4338aa]">Drag potion</span></DragSource>
          <span class="text-[#64748b]">→</span>
          <DropTarget accepts="item" @drop="equip()" class="kit-target"><span class="text-[#4338aa]">{{ target }}</span></DropTarget>
        </div>
        <UiTransition :show="hints" effect="slide" :duration="180" class="flex flex-col gap-1 p-3 bg-[#f6f8fc] rounded-panel">
          <p class="kit-note">Drag a potion or select HP to equip it.</p>
          <p class="kit-note">Select Shield to start a 5s cooldown.</p>
        </UiTransition>
        <div class="flex-1" />
        <div class="flex items-center gap-3">
          <Popover>
            <slot name="trigger"><p class="kit-action text-[#4338aa]">Details</p></slot>
            <slot name="content"><p>Potions restore 50 HP.</p></slot>
          </Popover>
          <ContextMenu>
            <slot name="trigger"><p class="kit-action text-[#4338aa]">Right-click options</p></slot>
            <slot name="content"><button class="button-root" @click="openReset()">Reset kit</button></slot>
          </ContextMenu>
        </div>
      </section>
      <section class="kit-card w-[492px]">
        <div class="kit-section">
          <p class="kit-heading">Supplies</p>
          <span class="kit-note">10,000 stacks</span>
        </div>
        <Tabs>
          <slot name="header">
            <Tab class="w-[84px]" :active="list" @select="listView()">List</Tab>
            <Tab class="w-[84px]" :active="grid" @select="gridView()">Grid</Tab>
          </slot>
          <slot name="content">
            <UiTransition :show="list" :duration="0">
              <VirtualList :itemHeight="48" class="w-[442px] h-[288px]">
                <template v-for="item in items" :key="item.id">
                  <div class="kit-row"><span class="kit-note w-[76px]">{{ item.code }}</span><span class="flex-1">{{ item.name }}</span><span class="text-[14px] text-[#4338aa]">{{ item.quantity }}</span></div>
                </template>
              </VirtualList>
            </UiTransition>
            <UiTransition :show="grid" :duration="0">
              <VirtualGrid :columns="4" :rowHeight="72" class="w-[442px] h-[288px]">
                <template v-for="item in items" :key="item.id"><div class="kit-cell"><span class="kit-note">{{ item.code }}</span></div></template>
              </VirtualGrid>
            </UiTransition>
          </slot>
        </Tabs>
      </section>
    </div>
    <Toast class="bg-[#192a43] text-[#ffffff] border-0" :text="notice" :timeout="3" />
    <Dialog :open="dialog" @dismiss="closeReset()" class="w-[340px] gap-3">
      <p class="kit-heading">Reset field kit?</p>
      <p class="kit-note">This restores your default loadout.</p>
      <button class="button-root" @click="closeReset()">Cancel</button>
      <button class="button-root" @click="resetKit()">Restore defaults</button>
    </Dialog>
  </FocusScope>
</template>
