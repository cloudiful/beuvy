export function GearButton(props: { name: string }) {
  return (
    <button className="button-root w-[240px]" onClick={() => equip(props.name)}>Equip {props.name}</button>
  );
}
