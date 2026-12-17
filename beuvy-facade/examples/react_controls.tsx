export default function Controls() {
  return (
    <main className="w-full h-full flex flex-col overflow-hidden bg-[#f1f5f9]">
      <header className="w-full shrink-0 flex justify-center px-4 py-2 bg-[#ffffff] border-b border-[#e2e8f0]">
        <div className="w-full max-w-[980px] flex items-center gap-3">
          <h1 className="text-[20px] font-bold flex-1">Beuvy · TSX</h1>
          <p className="text-secondary">{labels.status}: {ui.status}</p>
          <button className="button-root w-[100px]" onClick={() => switchLanguage()}>{labels.language}</button>
        </div>
      </header>
      <section className="flex-1 min-h-0 w-full overflow-y-scroll flex flex-col items-center p-4">
        <div className="w-full max-w-[980px] flex flex-wrap items-start gap-4">
          <section className="w-full max-w-[376px] flex flex-col gap-3 border border-[#e2e8f0] rounded-panel p-4 bg-[#ffffff]">
            <p className="text-[18px] font-bold">{labels.schedule}</p>
            <p className="text-secondary">{labels.date}</p>
            <input type="date" name="trip-date" value={ui.trip_date} onChange={() => chooseDate()} min="2024-01-01" max="2024-12-31" />
            <p className="text-secondary">{labels.time}</p>
            <input type="time" name="trip-time" value={ui.trip_time} onChange={() => chooseTime()} min="08:00" max="18:00" step={900} />
            <p className="text-secondary">{labels.returnDate}</p>
            <input type="date" name="return-date" value="2024-06-01" min="2024-01-01" max="2024-12-31" disabled />
            <p className="bg-[#eff6ff] rounded-panel p-2">{labels.selected}: {ui.trip_date} · {ui.trip_time}</p>
            <div className="grid grid-cols-2 gap-2">
              <button className="button-root" onClick={() => ready()}>{labels.ready}</button>
              <button className="button-root" onClick={() => busy()}>{labels.busy}</button>
            </div>
          </section>
          <section className="w-[588px] max-w-full flex flex-col gap-3 border border-[#e2e8f0] rounded-panel p-4 bg-[#ffffff]">
            <p className="text-[18px] font-bold">{labels.items} · {items.length}</p>
            <div className="grid grid-cols-2 gap-2">
              <button className={ui.overview ? 'button-root bg-[#dbeafe] border-[#60a5fa]' : 'button-root'} onClick={() => overview()}>{labels.overview}</button>
              <button className={ui.inventory ? 'button-root bg-[#dbeafe] border-[#60a5fa]' : 'button-root'} onClick={() => inventory()}>{labels.inventory}</button>
            </div>
            <input className="input-root w-full" value={ui.search} onInput={() => search()} placeholder="Item name" size={32} />
            <ul className={ui.inventory ? 'flex flex-col gap-2' : 'hidden'}>
              {items.map(item => <li key={item.name}>{item.name}: {item.count}</li>)}
            </ul>
            <table className={ui.overview ? 'flex flex-col gap-2 w-full' : 'hidden'}>
              <caption className="text-[12px] text-secondary">{ui.search}</caption>
              <thead className="flex flex-col bg-[#f1f5f9] rounded-panel py-2">
                <tr className="grid grid-cols-[48px_1fr_84px_120px] gap-2 items-center">
                  <th className="text-center">{labels.number}</th>
                  <th>{labels.name}</th>
                  <th className="text-center">{labels.count}</th>
                  <th className="text-center">{labels.action}</th>
                </tr>
              </thead>
              <tbody className="flex flex-col gap-2">
                {items.map((item, index) => (
                  <tr key={item.name} className="grid grid-cols-[48px_1fr_84px_120px] gap-2 items-center">
                    <td className="text-center text-secondary">{index}</td>
                    <td>{item.name}</td>
                    <td className="flex justify-center"><span>{item.count}</span></td>
                    <td><button className="button-root w-full" onClick={() => busy()}>{labels.busy}</button></td>
                  </tr>
                ))}
              </tbody>
              <tfoot className="flex flex-col border-t border-[#e2e8f0] pt-2">
                <tr className="grid grid-cols-4"><td colSpan={4}>{labels.total}: {items.length}</td></tr>
              </tfoot>
            </table>
          </section>
        </div>
      </section>
      <footer className="w-full shrink-0 flex justify-center py-2">
        <p className="text-[12px] text-secondary">{labels.subtitle}</p>
      </footer>
    </main>
  );
}
