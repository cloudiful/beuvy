import { GearButton } from './GearButton.tsx';

export default function Inventory() {
  return (
    <div className="w-full h-full flex flex-col items-center justify-center bg-[#f1f5f9]">
      <div className="flex flex-col gap-4 p-4 rounded-panel bg-[#ffffff]">
        <span>Player: {player.name}</span>
        <input type="text" placeholder="Player name" value={player.name} onInput={() => rename()} />
        {items.map(item => (
          <GearButton key={item.id} name={item.name} />
        ))}
        <span>Equipped: {ui.gear}</span>
      </div>
    </div>
  );
}
