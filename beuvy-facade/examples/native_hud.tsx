export default function NativeHud() {
  return (
    <HudPanel className="w-[340px] flex flex-col gap-3 p-4 rounded-panel" variant={tone} onToggle={() => toggleTone()}>
      <slot name="header"><h1 className="text-[20px] font-bold">Native HUD · TSX</h1></slot>
      <p>Click the title to change both panels</p>
      <p>Health + shield</p>
      <StatusBar className="w-full h-[20px]" current={health} max={100} shield={25} />
      <p>Cooldown</p>
      <Cooldown className="w-full h-[12px]" remaining={remaining} duration={5} />
      <p>Charge</p>
      <Progress className="w-full h-[12px]" value={charge} />
    </HudPanel>
  );
}
