export default function NativeHud() {
  return (
    <HudPanel className="w-[400px] flex flex-col gap-3 p-[22px] rounded-[22px] border-[1px] border-[#304863]" variant={tone} onToggle={() => toggleTone()}>
      <slot name="header">
        <div className="w-full flex flex-row items-center justify-between">
          <h1 className="text-[30px] font-bold text-[#f4f8ff]">Native HUD</h1>
          <p className="text-[16px] font-bold text-[#79d4ff] bg-[#183a59] px-3 py-1 rounded-pill">TSX</p>
        </div>
      </slot>
      <div className="w-full flex flex-col gap-3 p-4 bg-[#1d2c43] rounded-[14px]">
        <div className="w-full flex flex-row items-center justify-between">
          <p className="text-[17px] text-[#cbd9ed]">Health + shield</p>
          <p className="text-[22px] font-bold text-[#f4f8ff]">{healthLabel}</p>
        </div>
        <StatusBar className="w-full h-[14px] rounded-pill bg-[#0a1527] text-[#55bfff]" current={health} max={100} shield={25} />
      </div>
      <div className="w-full flex flex-col gap-3 p-4 bg-[#1d2c43] rounded-[14px]">
        <div className="w-full flex flex-row items-center justify-between">
          <p className="text-[17px] text-[#cbd9ed]">Cooldown</p>
          <p className="text-[22px] font-bold text-[#f4f8ff]">{cooldownLabel}</p>
        </div>
        <Cooldown className="w-full h-[10px] rounded-pill bg-[#0a1527] text-[#f5bb70]" remaining={remaining} duration={5} />
      </div>
      <div className="w-full flex flex-col gap-3 p-4 bg-[#1d2c43] rounded-[14px]">
        <div className="w-full flex flex-row items-center justify-between">
          <p className="text-[17px] text-[#cbd9ed]">Charge</p>
          <p className="text-[22px] font-bold text-[#f4f8ff]">{chargeLabel}</p>
        </div>
        <Progress className="w-full h-[10px] rounded-pill bg-[#0a1527] text-[#ac9bff]" value={charge} />
      </div>
      <p className="text-[14px] text-[#aabed6]">Click either title to switch both panels</p>
    </HudPanel>
  );
}
