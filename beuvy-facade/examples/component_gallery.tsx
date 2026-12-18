export default function ComponentGallery() {
  return (
    <FocusScope autofocus className="w-full h-full flex flex-col items-center justify-center gap-4 bg-[#eef2f8]">
      <header className="w-[960px] flex items-center gap-3">
        <h1 className="text-[24px] font-bold flex-1">Beuvy · Field kit / TSX</h1>
        <Badge size="small" variant="success"><span className="text-[#ffffff]">Online</span></Badge>
        <button className="button-root w-[128px]" onClick={() => openReset()}>Reset kit</button>
      </header>
      <div className="flex items-start gap-4">
        <section className="w-[460px] flex flex-col gap-4 p-4 bg-[#ffffff] rounded-panel border border-[#dbe3ee]">
          <p className="text-[18px] font-bold">Quick access</p>
          <div className="flex items-center gap-3">
            <Tooltip text="Equip a health potion"><ItemSlot icon="HP" count={8} selected={equipped} onActivate={() => equip()} /></Tooltip>
            <ItemSlot icon="MP" count={3} />
            <SkillSlot icon="S" keyHint="Q" remaining={remaining} duration={5} disabled={locked} onActivate={() => cast()} />
            <p className="text-secondary">Select S for a 5s cooldown</p>
          </div>
          <div className="flex items-center gap-3">
            <DragSource id="Potion" kind="item" onCancel={() => cancelDrag()} className="bg-[#e0f2fe] rounded-panel p-3"><span>Drag potion</span></DragSource>
            <DropTarget accepts="item" onDrop={() => equip()} className="border border-[#60a5fa] rounded-panel p-3"><span>{target}</span></DropTarget>
          </div>
          <div className="flex items-center gap-3">
            <Switch checked={hints} onChange={() => toggleHints()} size="small" />
            <span>Show tips</span>
          </div>
          <UiTransition show={hints} effect="slide" duration={180}>
            <p className="text-secondary">Drag the potion or click HP to equip it.</p>
          </UiTransition>
          <div className="flex items-center gap-3">
            <Popover>
              <slot name="trigger"><p className="p-2 bg-[#eef2ff] rounded-panel">Details</p></slot>
              <slot name="content"><p>Potions restore 50 HP.</p></slot>
            </Popover>
            <ContextMenu>
              <slot name="trigger"><p className="p-2 bg-[#eef2ff] rounded-panel">Right-click options</p></slot>
              <slot name="content"><button className="button-root" onClick={() => openReset()}>Reset kit</button></slot>
            </ContextMenu>
          </div>
        </section>
        <section className="w-[484px] flex flex-col gap-3 p-4 bg-[#ffffff] rounded-panel border border-[#dbe3ee]">
          <p className="text-[18px] font-bold">Supplies · 10,000 crates</p>
          <Tabs>
            <slot name="header">
              <Tab active={list} onSelect={() => listView()}>List</Tab>
              <Tab active={grid} onSelect={() => gridView()}>Grid</Tab>
            </slot>
            <slot name="content">
              <UiTransition show={list} duration={0}>
                <VirtualList itemHeight={36} className="w-[438px] h-[252px]">
                  {items.map(item => <p key={item.id} className="w-full p-2 bg-[#f1f5f9]">{item.name}</p>)}
                </VirtualList>
              </UiTransition>
              <UiTransition show={grid} duration={0}>
                <VirtualGrid columns={4} rowHeight={42} className="w-[438px] h-[252px]">
                  {items.map(item => <p key={item.id} className="p-2 bg-[#e0f2fe] rounded-panel">{item.code}</p>)}
                </VirtualGrid>
              </UiTransition>
            </slot>
          </Tabs>
        </section>
      </div>
      <Toast text={notice} timeout={3} />
      <Dialog open={dialog} onDismiss={() => closeReset()} className="w-[320px] gap-3">
        <p className="font-bold">Restore the default kit?</p>
        <button className="button-root" onClick={() => closeReset()}>Cancel</button>
        <button className="button-root" onClick={() => resetKit()}>Restore</button>
      </Dialog>
    </FocusScope>
  );
}
