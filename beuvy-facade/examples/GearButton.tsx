export function GearButton(props: { name: string }) {
  return (
    <button className="button-root w-[200px]" onClick={() => equip(props.name)}>
      Equip {props.name}
    </button>
  );
}
