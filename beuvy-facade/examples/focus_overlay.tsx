export default function PauseMenu() {
  return (
    <FocusScope autofocus className="w-full h-full flex flex-col gap-4 items-center justify-center bg-[#e2e8f0]">
      <h1 className="text-[24px] font-bold">Pause menu · TSX</h1>
      <p>{status}</p>
      <button className="button-root w-[180px]" onClick={() => settings()}>Settings</button>
      <Overlay open={settingsOpen} onDismiss={() => back()} className="absolute w-[360px] flex flex-col gap-4 p-4 bg-[#ffffff] rounded-panel">
        <h1 className="text-[20px] font-bold">Settings</h1>
        <button className="button-root" onClick={() => reset()}>Reset to defaults</button>
        <button className="button-root" onClick={() => back()}>Back</button>
      </Overlay>
      <Overlay open={confirmOpen} onDismiss={() => back()} className="absolute w-[320px] flex flex-col gap-4 p-4 bg-[#ffffff] rounded-panel">
        <p>Restore the default settings?</p>
        <button className="button-root" onClick={() => back()}>Cancel</button>
        <button className="button-root" onClick={() => applyReset()}>Restore</button>
      </Overlay>
    </FocusScope>
  );
}
