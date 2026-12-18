export default function ComponentGallery() {
  return (
    <FocusScope className="kit-page">
      <header className="kit-header">
        <div className="w-[6px] h-[28px] bg-[#4f46ca] rounded-pill" />
        <h1 className="kit-title">Field kit</h1>
        <span className="kit-note flex-1">Beuvy / TSX</span>
        <Badge className="kit-pill" size="small">Online</Badge>
        <button className="kit-reset" onClick={() => openReset()}>Reset kit</button>
      </header>
      <div className="flex items-start gap-4">
        <section className="kit-card w-[444px]">
          <div className="kit-section">
            <p className="kit-heading">Quick access</p>
            <div className="flex items-center gap-2">
              <span className="kit-note">Tips</span>
              <Switch checked={hints} onChange={() => toggleHints()} size="small" />
            </div>
          </div>
          <div className="flex justify-between">
            <div className="flex flex-col items-center gap-1 w-[110px]">
              <Tooltip text="Equip a health potion"><ItemSlot className="kit-icon bg-[#fff1f2] border-[#fecdd3] text-[#be3452]" icon="HP" count={8} selected={equipped} onActivate={() => equip()} /></Tooltip>
              <span className="kit-note">Health</span>
            </div>
            <div className="flex flex-col items-center gap-1 w-[110px]">
              <ItemSlot className="kit-icon bg-[#eaf4ff] border-[#bfdbfe] text-[#2460ac]" icon="MP" count={3} />
              <span className="kit-note">Mana</span>
            </div>
            <div className="flex flex-col items-center gap-1 w-[110px]">
              <SkillSlot className="kit-icon bg-[#f3efff] border-[#ddd6fe] text-[#6540b2]" icon="S" keyHint="Q" remaining={remaining} duration={5} disabled={locked} onActivate={() => cast()} />
              <span className="kit-note">Shield</span>
            </div>
          </div>
          <div className="flex items-center gap-3">
            <DragSource id="Potion" kind="item" onCancel={() => cancelDrag()} className="kit-drag"><span className="text-[#4338aa]">Drag potion</span></DragSource>
            <span className="text-[#64748b]">→</span>
            <DropTarget accepts="item" onDrop={() => equip()} className="kit-target"><span className="text-[#4338aa]">{target}</span></DropTarget>
          </div>
          <UiTransition show={hints} effect="slide" duration={180} className="flex flex-col gap-1 p-3 bg-[#f6f8fc] rounded-panel">
            <p className="kit-note">Drag a potion or select HP to equip it.</p>
            <p className="kit-note">Select Shield to start a 5s cooldown.</p>
          </UiTransition>
          <div className="flex-1" />
          <div className="flex items-center gap-3">
            <Popover>
              <slot name="trigger"><p className="kit-action text-[#4338aa]">Details</p></slot>
              <slot name="content"><p>Potions restore 50 HP.</p></slot>
            </Popover>
            <ContextMenu>
              <slot name="trigger"><p className="kit-action text-[#4338aa]">Right-click options</p></slot>
              <slot name="content"><button className="button-root" onClick={() => openReset()}>Reset kit</button></slot>
            </ContextMenu>
          </div>
        </section>
        <section className="kit-card w-[492px]">
          <div className="kit-section">
            <p className="kit-heading">Supplies</p>
            <span className="kit-note">10,000 stacks</span>
          </div>
          <Tabs>
            <slot name="header">
              <Tab className="w-[84px]" active={list} onSelect={() => listView()}>List</Tab>
              <Tab className="w-[84px]" active={grid} onSelect={() => gridView()}>Grid</Tab>
            </slot>
            <slot name="content">
              <UiTransition show={list} duration={0}>
                <VirtualList itemHeight={48} className="w-[442px] h-[288px]">
                  {items.map(item => <div key={item.id} className="kit-row"><span className="kit-note w-[76px]">{item.code}</span><span className="flex-1">{item.name}</span><span className="text-[14px] text-[#4338aa]">{item.quantity}</span></div>)}
                </VirtualList>
              </UiTransition>
              <UiTransition show={grid} duration={0}>
                <VirtualGrid columns={4} rowHeight={72} className="w-[442px] h-[288px]">
                  {items.map(item => <div key={item.id} className="kit-cell"><span className="kit-note">{item.code}</span></div>)}
                </VirtualGrid>
              </UiTransition>
            </slot>
          </Tabs>
        </section>
      </div>
      <Toast className="bg-[#192a43] text-[#ffffff] border-0" text={notice} timeout={3} />
      <Dialog open={dialog} onDismiss={() => closeReset()} className="w-[340px] gap-3">
        <p className="kit-heading">Reset field kit?</p>
        <p className="kit-note">This restores your default loadout.</p>
        <button className="button-root" onClick={() => closeReset()}>Cancel</button>
        <button className="button-root" onClick={() => resetKit()}>Restore defaults</button>
      </Dialog>
    </FocusScope>
  );
}
