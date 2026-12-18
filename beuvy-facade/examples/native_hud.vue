<template>
  <HudPanel class="w-[400px] flex flex-col gap-3 p-[22px] rounded-[22px] border-[1px] border-[#2b4654]" :variant="tone" @toggle="toggleTone()">
    <slot name="header">
      <div class="w-full flex flex-row items-center justify-between">
        <h1 class="text-[30px] font-bold text-[#f4f8ff]">Native HUD</h1>
        <p class="text-[16px] font-bold text-[#62ead0] bg-[#153f43] px-3 py-1 rounded-pill">Vue</p>
      </div>
    </slot>
    <div class="w-full flex flex-col gap-3 p-4 bg-[#1d2c43] rounded-[14px]">
      <div class="w-full flex flex-row items-center justify-between">
        <p class="text-[17px] text-[#cbd9ed]">Health + shield</p>
        <p class="text-[22px] font-bold text-[#f4f8ff]">{{ healthLabel }}</p>
      </div>
      <StatusBar class="w-full h-[14px] rounded-pill bg-[#0a1527] text-[#40d8b7]" :current="health" :max="100" :shield="25" />
    </div>
    <div class="w-full flex flex-col gap-3 p-4 bg-[#1d2c43] rounded-[14px]">
      <div class="w-full flex flex-row items-center justify-between">
        <p class="text-[17px] text-[#cbd9ed]">Cooldown</p>
        <p class="text-[22px] font-bold text-[#f4f8ff]">{{ cooldownLabel }}</p>
      </div>
      <Cooldown class="w-full h-[10px] rounded-pill bg-[#0a1527] text-[#f5bb70]" :remaining="remaining" :duration="5" />
    </div>
    <div class="w-full flex flex-col gap-3 p-4 bg-[#1d2c43] rounded-[14px]">
      <div class="w-full flex flex-row items-center justify-between">
        <p class="text-[17px] text-[#cbd9ed]">Charge</p>
        <p class="text-[22px] font-bold text-[#f4f8ff]">{{ chargeLabel }}</p>
      </div>
      <Progress class="w-full h-[10px] rounded-pill bg-[#0a1527] text-[#ac9bff]" :value="charge" />
    </div>
    <p class="text-[14px] text-[#aabed6]">Click either title to switch both panels</p>
  </HudPanel>
</template>
