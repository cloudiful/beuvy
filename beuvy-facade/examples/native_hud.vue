<template>
  <HudPanel class="w-[340px] flex flex-col gap-3 p-4 rounded-panel" :variant="tone" @toggle="toggleTone()">
    <slot name="header"><h1 class="text-[20px] font-bold">Native HUD · Vue</h1></slot>
    <p>Click the title to change both panels</p>
    <p>Health + shield</p>
    <StatusBar class="w-full h-[20px]" :current="health" :max="100" :shield="25" />
    <p>Cooldown</p>
    <Cooldown class="w-full h-[12px]" :remaining="remaining" :duration="5" />
    <p>Charge</p>
    <Progress class="w-full h-[12px]" :value="charge" />
  </HudPanel>
</template>
