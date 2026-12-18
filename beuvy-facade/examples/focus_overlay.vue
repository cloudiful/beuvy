<template>
  <FocusScope :autofocus="true" class="w-full h-full flex flex-col gap-4 items-center justify-center bg-[#e2e8f0]">
    <h1 class="text-[24px] font-bold">Pause menu · Vue</h1>
    <p>{{ status }}</p>
    <button class="button-root w-[180px]" @click="settings()">Settings</button>
    <Overlay :open="settingsOpen" @dismiss="back()" class="absolute w-[360px] flex flex-col gap-4 p-4 bg-[#ffffff] rounded-panel">
      <h1 class="text-[20px] font-bold">Settings</h1>
      <button class="button-root" @click="reset()">Reset to defaults</button>
      <button class="button-root" @click="back()">Back</button>
    </Overlay>
    <Overlay :open="confirmOpen" @dismiss="back()" class="absolute w-[320px] flex flex-col gap-4 p-4 bg-[#ffffff] rounded-panel">
      <p>Restore the default settings?</p>
      <button class="button-root" @click="back()">Cancel</button>
      <button class="button-root" @click="applyReset()">Restore</button>
    </Overlay>
  </FocusScope>
</template>
