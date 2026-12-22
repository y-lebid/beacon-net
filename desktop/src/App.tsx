import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  Activity, AlertTriangle, ArrowDownRight, ArrowUpRight, Check,
  CircleHelp, Clock3, Copy, Cpu, Database, Gauge, Globe2,
  LockKeyhole, Minus, Pause, Radio, Search, Settings2,
  ShieldAlert, ShieldCheck, X, Maximize2,
} from "lucide-react";

type Page = "live" | "connections" | "history" | "trust" | "settings";
type Filter = "ALL" | "UNKNOWN" | "PORT-DRIFT" | "LOCKED" | "STANDBY" | "NEW";
type Connection = {
  protocol: string; pid: number; process: string; exe_path: string;
  local_port: number; remote_ip: string; remote_port: number; status: string;
  signal: string; signal_reason: string; policy: string; trusted: boolean; count: number; is_new: boolean;
  first_seen: string; last_seen: string;
};
type HistoryRow = {
  process: string; remote_ip: string; remote_port: number; signal: string;
  hits: number; first_seen: string; last_seen: string;
};
type Snapshot = {
  connections: Connection[]; activity: number[]; scan_ms: number;
  scanner_online: boolean; monitoring: boolean; error: string | null;
  diff: { added: unknown[]; removed: unknown[]; changed: unknown[] };
};

const navItems: { id: Page; label: string; icon: typeof Activity }[] = [
  { id: "live", label: "Live radar", icon: Activity },
  { id: "connections", label: "Connections", icon: Globe2 },
  { id: "history", label: "History", icon: Database },
  { id: "trust", label: "Trust ledger", icon: ShieldCheck },
  { id: "settings", label: "Settings", icon: Settings2 },
];
const filters: Filter[] = ["ALL", "UNKNOWN", "PORT-DRIFT", "LOCKED", "STANDBY", "NEW"];
const currentWindow = getCurrentWindow();

function keyOf(row: Connection) {
  return `${row.pid}:${row.local_port}:${row.remote_ip}:${row.remote_port}`;
}

function App() {
  const [page, setPage] = useState<Page>("live");
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [history, setHistory] = useState<HistoryRow[]>([]);
  const [ledger, setLedger] = useState<string[]>([]);
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState<Filter>("ALL");
  const [selectedKey, setSelectedKey] = useState<string | null>(null);
  const [toast, setToast] = useState("");
  const [backendError, setBackendError] = useState("");
  const [pendingTrust, setPendingTrust] = useState<Connection | null>(null);
  const [recentEvents, setRecentEvents] = useState<string[]>([]);
  const lastEventBatch = useRef("");
  const [maximized, setMaximized] = useState(false);
  const [splashPhase, setSplashPhase] = useState<"visible" | "leaving" | "done">("visible");

  useEffect(() => {
    const fade = window.setTimeout(() => setSplashPhase("leaving"), 1050);
    const remove = window.setTimeout(() => setSplashPhase("done"), 1500);
    return () => { window.clearTimeout(fade); window.clearTimeout(remove); };
  }, []);

  const refresh = useCallback(async () => {
    try {
      const data = await invoke<Snapshot>("get_snapshot");
      setSnapshot(data);
      setBackendError("");
      if (page === "history") setHistory(await invoke<HistoryRow[]>("get_history"));
      if (page === "trust") setLedger(await invoke<string[]>("get_trust_ledger"));
    } catch (error) {
      setBackendError(String(error));
    }
  }, [page]);

  useEffect(() => {
    void refresh();
    const timer = window.setInterval(() => void refresh(), 650);
    return () => window.clearInterval(timer);
  }, [refresh]);

  useEffect(() => {
    void invoke<string[]>("get_trust_ledger").then(setLedger).catch((error) => setBackendError(String(error)));
  }, []);

  useEffect(() => {
    if (!snapshot) return;
    const events = [
      ...snapshot.diff.added.map((item) => `Added ${eventProcess(item)}`),
      ...snapshot.diff.removed.map((item) => `Removed ${eventProcess(item)}`),
    ];
    const signature = events.join("|");
    const isNewBatch = signature !== lastEventBatch.current;
    lastEventBatch.current = signature;
    if (events.length && isNewBatch) {
      setRecentEvents((current) => [...events.reverse(), ...current].slice(0, 4));
    }
  }, [snapshot?.diff]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
        event.preventDefault();
        document.querySelector<HTMLInputElement>("#global-search")?.focus();
      }
      if (event.key === "Escape") {
        setQuery("");
        setSelectedKey(null);
        document.activeElement instanceof HTMLElement && document.activeElement.blur();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  const selected = snapshot?.connections.find((row) => keyOf(row) === selectedKey) ?? null;
  const visibleRows = useMemo(() => {
    const q = query.trim().toLowerCase();
    return (snapshot?.connections ?? []).filter((row) => {
      const filterMatch = filter === "ALL" || (filter === "NEW" ? row.is_new : row.signal === filter);
      const queryMatch = !q || [row.process, row.exe_path, row.pid, row.remote_ip, row.remote_port, row.local_port, row.status, row.signal]
        .some((value) => String(value).toLowerCase().includes(q));
      return filterMatch && queryMatch;
    });
  }, [filter, query, snapshot]);

  const total = snapshot?.connections.reduce((sum, row) => sum + row.count, 0) ?? 0;
  const count = (signal: string) => snapshot?.connections.filter((row) => row.signal === signal).reduce((sum, row) => sum + row.count, 0) ?? 0;
  const title = navItems.find((item) => item.id === page)?.label ?? "Live radar";

  async function toggleMonitoring() {
    const enabled = !(snapshot?.monitoring ?? true);
    try { await invoke("set_monitoring", { enabled }); await refresh(); }
    catch (error) { setBackendError(String(error)); }
  }

  async function toggleTrust(process: string) {
    const trusted = !(snapshot?.connections.find((row) => row.process.toLowerCase() === process.toLowerCase())?.trusted ?? ledger.includes(process.toLowerCase()));
    try {
      const result = await invoke<boolean>("set_process_trust", { process, trusted });
      setLedger((old) => result ? [...new Set([...old, process.toLowerCase()])] : old.filter((item) => item !== process.toLowerCase()));
      await refresh();
    } catch (error) { setBackendError(String(error)); }
  }

  async function copyEndpoint(row: Connection) {
    try {
      await navigator.clipboard.writeText(`${row.remote_ip}:${row.remote_port}`);
      setToast("Endpoint copied");
      window.setTimeout(() => setToast(""), 1800);
    } catch { setToast("Clipboard is unavailable"); window.setTimeout(() => setToast(""), 1800); }
  }

  return (
    <div className="window-shell">
      <header className="titlebar" onMouseDown={(event) => {
        if (event.button === 0 && !(event.target as HTMLElement).closest("button,input")) void currentWindow.startDragging();
      }} onDoubleClick={() => void currentWindow.toggleMaximize().then(() => currentWindow.isMaximized().then(setMaximized))}>
        <div className="brand-lockup">
          <div className="brand-mark"><img src="/beacon-icon.png" alt="" /></div>
          <div className="brand-copy"><b>BEACON</b><span>OUTBOUND TELEMETRY <i>//</i> 0.2</span></div>
        </div>
        <label className="global-search"><Search size={15} /><input id="global-search" value={query} onChange={(event) => setQuery(event.target.value)} placeholder="Search processes, sockets, endpoints…" /><kbd>CTRL K</kbd></label>
        <div className="titlebar-actions">
          <button className={`live-toggle ${snapshot?.monitoring ? "is-live" : "is-paused"}`} onClick={() => void toggleMonitoring()}>
            {snapshot?.monitoring ? <span className="pulse-dot" /> : <Pause size={13} />}
            {snapshot?.monitoring ? "LIVE" : "PAUSED"}
          </button>
          <span className={`engine-pill ${snapshot?.scanner_online ? "online" : "offline"}`}><span />{snapshot?.scanner_online ? "RUST ENGINE" : backendError ? "ENGINE ERROR" : "STARTING"}</span>
          <div className="window-actions">
            <button aria-label="Minimize" onClick={() => void currentWindow.minimize()}><Minus size={15} /></button>
            <button aria-label={maximized ? "Restore" : "Maximize"} onClick={() => void currentWindow.toggleMaximize().then(() => currentWindow.isMaximized().then(setMaximized))}><Maximize2 size={13} /></button>
            <button className="close-button" aria-label="Close" onClick={() => void currentWindow.close()}><X size={16} /></button>
          </div>
        </div>
      </header>

      <div className="app-layout">
        <aside className="sidebar">
          <div className="nav-caption">WORKSPACE</div>
          <nav>{navItems.map(({ id, label, icon: Icon }) => <button key={id} className={`nav-item ${page === id ? "active" : ""}`} onClick={() => setPage(id)}><Icon size={17} /><span>{label}</span>{id === "live" && <span className="nav-indicator" />}</button>)}</nav>
          <section className="event-feed"><div className="event-feed-title">Recent changes</div>{recentEvents.length ? recentEvents.map((event, index) => <div className="event-feed-row" key={`${event}-${index}`} title={event}><i />{event}</div>) : <div className="event-feed-empty">No socket changes yet</div>}</section>
          <div className="sidebar-spacer" />
          <div className="engine-card">
            <div className="engine-card-head"><span><Cpu size={14} /> ENGINE // RUST</span><b className={snapshot?.scanner_online ? "good" : "dim"}>{snapshot?.scanner_online ? "ONLINE" : "IDLE"}</b></div>
            <div className="engine-metric"><strong>{snapshot?.scan_ms.toFixed(2) ?? "—"}</strong><span>ms scan</span></div>
            <div className="engine-method">Windows TCP table · local only</div>
          </div>
          <div className="local-label"><LockKeyhole size={14} /> Local data only</div>
        </aside>

        <main className="main-pane">
          <div className="page-heading"><div><div className="eyebrow">BEACON DESKTOP <span>/</span> {title.toUpperCase()}</div><h1>{title}</h1><p>Local outbound connection visibility, powered by the Rust scanner.</p></div><div className="heading-status"><span className={snapshot?.scanner_online ? "status-dot" : "status-dot muted"} />{snapshot?.monitoring ? "Monitoring active" : "Monitoring paused"}</div></div>

          {backendError && <div className="error-banner"><AlertTriangle size={17} /><div><b>Monitor backend unavailable</b><small>{backendError}</small></div></div>}

          {page === "live" && <>
            <section className="metrics-grid">
              <Metric icon={Activity} label="Active sockets" value={String(total)} note="Current snapshot" tone="accent" />
              <Metric icon={ShieldAlert} label="Needs review" value={String(count("UNKNOWN"))} note="Not trusted" tone="warn" />
              <Metric icon={ArrowDownRight} label="Port drift" value={String(count("PORT-DRIFT"))} note="Non-standard" tone="warn" />
              <Metric icon={ShieldCheck} label="Trusted" value={String(count("LOCKED"))} note="Standard ports" tone="safe" />
              <Metric icon={Gauge} label="Table read" value={`${snapshot?.scan_ms.toFixed(1) ?? "0.0"} ms`} note="TCP table · Rust" tone="accent" />
            </section>

            <div className="overview-grid">
              <section className="panel activity-panel"><PanelHeading title="Network activity" meta="60 second trace" icon={Activity} /><ActivityChart values={snapshot?.activity ?? []} /></section>
              <section className="panel signal-panel"><PanelHeading title="Signal distribution" meta={`${total} sockets`} icon={Radio} />{(["UNKNOWN", "PORT-DRIFT", "LOCKED", "STANDBY"] as const).map((signal) => <SignalBar key={signal} signal={signal} label={signal === "PORT-DRIFT" ? "Port drift" : signal === "UNKNOWN" ? "Needs review" : signal === "LOCKED" ? "Trusted" : "Standby"} value={count(signal)} total={total} />)}</section>
            </div>
            <ConnectionSection rows={visibleRows.slice(0, 12)} selectedKey={selectedKey} setSelectedKey={setSelectedKey} filter={filter} setFilter={setFilter} total={visibleRows.length} toggleTrust={toggleTrust} />
          </>}

          {page === "connections" && <ConnectionSection rows={visibleRows} selectedKey={selectedKey} setSelectedKey={setSelectedKey} filter={filter} setFilter={setFilter} total={visibleRows.length} toggleTrust={toggleTrust} />}
          {page === "history" && <HistoryPage rows={history} />}
          {page === "trust" && <TrustPage processes={ledger} onRemove={(process) => void toggleTrust(process)} />}
          {page === "settings" && <SettingsPage />}
        </main>

        <aside className={`inspector ${selected ? "has-selection" : ""}`}>
          <div className="inspector-heading"><div><span className="eyebrow">DETAILS</span><h2>Inspector</h2></div><button className="icon-button" title="Clear selection" onClick={() => setSelectedKey(null)}><X size={15} /></button></div>
          {selected ? <>
            <div className="process-identity"><div className="process-icon"><Cpu size={19} /></div><div><strong title={selected.exe_path}>{selected.process}</strong><span>PID {selected.pid} <i>·</i> {selected.protocol}</span>{(selected.exe_path.toLowerCase().includes("restricted") || selected.process.toLowerCase().startsWith("restricted")) && <small className="restricted-note" title={selected.exe_path}>Path access restricted. Run Beacon with suitable permissions to inspect it.</small>}</div></div>
            <SignalBadge signal={selected.signal} />
            <div className="signal-reason"><CircleHelp size={14} /><span>{selected.signal_reason}</span></div>
            <div className="detail-list"><Detail label="CONNECTION STATE" value={selected.status} /><Detail label="REMOTE ENDPOINT" value={`${selected.remote_ip}:${selected.remote_port}`} /><Detail label="LOCAL PORT" value={String(selected.local_port)} /><Detail label="SOCKET COUNT" value={`×${selected.count}`} /><Detail label="FIRST SEEN" value={selected.first_seen} /><Detail label="LAST SEEN" value={selected.last_seen} /></div>
            <div className="path-block"><span>EXECUTABLE PATH</span><code title={selected.exe_path}>{selected.exe_path || "Path unavailable for this process"}</code></div>
            <div className="inspector-actions"><button className={selected.trusted ? "button-secondary" : "button-primary"} onClick={() => selected.trusted ? void toggleTrust(selected.process) : setPendingTrust(selected)}>{selected.trusted ? <><ShieldAlert size={15} /> Remove trust</> : <><ShieldCheck size={15} /> Trust process</>}</button><button className="button-secondary" onClick={() => void copyEndpoint(selected)}><Copy size={14} /> Copy endpoint</button></div>
          </> : <div className="inspector-empty"><div className="empty-icon"><ArrowUpRight size={19} /></div><strong>Select a connection</strong><p>Choose a row to inspect its process, endpoint, state and trust policy.</p><div className="inspector-summary"><span>LIVE SOCKETS</span><b>{total}</b><span>SCAN LATENCY</span><b>{snapshot?.scan_ms.toFixed(2) ?? "0.00"} ms</b></div></div>}
        </aside>
      </div>
      <div className="statusbar"><span><i className={snapshot?.scanner_online ? "status-dot" : "status-dot muted"} />{snapshot?.scanner_online ? "Scanner online" : "Waiting for scanner"}</span><span>Local SQLite history</span><span>Beacon Desktop 0.2.0</span></div>
      {toast && <div className="toast"><Check size={15} />{toast}</div>}
      {pendingTrust && <div className="modal-backdrop" role="presentation" onMouseDown={(event) => { if (event.target === event.currentTarget) setPendingTrust(null); }}><section className="trust-dialog" role="dialog" aria-modal="true" aria-labelledby="trust-title"><span className="eyebrow">SHARED WITH TERMINAL WHITELIST</span><h2 id="trust-title">Trust {pendingTrust.process}?</h2><p>This adds the process name to the shared whitelist. The current whitelist format does not bind trust to an executable path or hash.</p><div className="trust-path"><span>Executable path</span><code>{pendingTrust.exe_path || "Unavailable for this process"}</code></div><div className="trust-checks"><span>Authenticode signature <b>Not checked</b></span><span>SHA-256 hash <b>Not checked</b></span><span>Previously observed <b>{pendingTrust.first_seen ? "Yes" : "No"}</b></span></div><div className="trust-dialog-actions"><button className="button-secondary" onClick={() => setPendingTrust(null)}>Cancel</button><button className="button-primary" onClick={() => { void toggleTrust(pendingTrust.process); setPendingTrust(null); }}>Trust process name</button></div></section></div>}
      {splashPhase !== "done" && <Splash leaving={splashPhase === "leaving"} />}
    </div>
  );
}

function Metric({ icon: Icon, label, value, note, tone }: { icon: typeof Activity; label: string; value: string; note: string; tone: string }) {
  return <article className={`metric-card tone-${tone}`}><div className="metric-top"><span>{label}</span><Icon size={17} /></div><div className="metric-value"><AnimatedValue value={value} /></div><div className="metric-note">{note}</div></article>;
}

function AnimatedValue({ value }: { value: string }) {
  const match = value.match(/^(-?\d+(?:\.\d+)?)(.*)$/);
  const target = match ? Number(match[1]) : 0;
  const suffix = match?.[2] ?? value;
  const decimals = match?.[1].includes(".") ? match[1].split(".")[1].length : 0;
  const current = useRef(target);
  const [display, setDisplay] = useState(target);
  useEffect(() => {
    const start = current.current;
    const began = performance.now();
    let frame = 0;
    const step = (now: number) => {
      const t = Math.min(1, (now - began) / 360);
      const eased = 1 - Math.pow(1 - t, 3);
      const next = start + (target - start) * eased;
      setDisplay(next);
      if (t < 1) frame = requestAnimationFrame(step);
      else current.current = target;
    };
    frame = requestAnimationFrame(step);
    return () => cancelAnimationFrame(frame);
  }, [target]);
  return <>{display.toFixed(decimals)}{suffix}</>;
}

function Splash({ leaving }: { leaving: boolean }) {
  return <div className={`splash-screen ${leaving ? "leaving" : ""}`}><div className="splash-art" /><div className="splash-content"><img src="/beacon-icon.png" alt="Beacon" /><strong>BEACON</strong><span>Starting local monitor</span><div className="splash-loader"><i /></div></div></div>;
}

function PanelHeading({ title, meta, icon: Icon }: { title: string; meta: string; icon: typeof Activity }) {
  return <div className="panel-heading"><div><Icon size={15} /><strong>{title}</strong></div><span>{meta}</span></div>;
}

function ActivityChart({ values }: { values: number[] }) {
  const max = Math.max(1, ...values);
  const peak = values.indexOf(max);
  const points = values.map((value, index) => `${(index / Math.max(1, values.length - 1)) * 100},${93 - (value / max) * 80}`).join(" ");
  const peakX = peak / Math.max(1, values.length - 1) * 100;
  const peakY = 93 - (max / max) * 80;
  return <div className="chart-wrap"><div className="chart-y"><span>{max}</span><span>{Math.round(max / 2)}</span><span>0</span></div><svg className="activity-chart" viewBox="0 0 100 100" preserveAspectRatio="none"><defs><linearGradient id="activity-fill" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stopColor="var(--accent)" stopOpacity=".22" /><stop offset="1" stopColor="var(--accent)" stopOpacity="0" /></linearGradient></defs>{[13, 53, 93].map((y) => <line key={y} x1="0" x2="100" y1={y} y2={y} className="chart-grid" />)}{values.length > 1 && <><polygon points={`0,100 ${points} 100,100`} fill="url(#activity-fill)" /><polyline points={points} className="chart-line" /><circle cx={peakX} cy={peakY} r="1.5" className="chart-peak" /></>}</svg><div className="chart-x"><span>−60s</span><span>−30s</span><span>Now</span></div></div>;
}

function eventProcess(item: unknown) {
  if (Array.isArray(item)) return `PID ${String(item[0] ?? "?")} → ${String(item[2] ?? "endpoint")}:${String(item[3] ?? "")}`;
  return "connection";
}

function SignalBar({ label, signal, value, total }: { label: string; signal: string; value: number; total: number }) {
  return <div className={`signal-row signal-${signal.toLowerCase().replace("-", "")}`}><div><span className="signal-label"><i />{label}</span><b>{value}</b></div><div className="bar-track"><span style={{ width: `${total ? (value / total) * 100 : 0}%` }} /></div></div>;
}

function ConnectionSection({ rows, selectedKey, setSelectedKey, filter, setFilter, total, toggleTrust }: {
  rows: Connection[]; selectedKey: string | null; setSelectedKey: (key: string) => void;
  filter: Filter; setFilter: (filter: Filter) => void; total: number;
  toggleTrust: (process: string) => Promise<void>;
}) {
  return <section className="connections-panel"><div className="connection-toolbar"><div className="toolbar-title"><div><span className="eyebrow">LIVE FEED</span><h2>Connections</h2></div><span className="row-count">{total} RECORDS</span></div><div className="filter-pills">{filters.map((item) => <button key={item} className={filter === item ? "selected" : ""} onClick={() => setFilter(item)}>{item === "PORT-DRIFT" ? "PORT DRIFT" : item}</button>)}</div></div>
    <div className="table-scroll"><table className="connection-table"><thead><tr><th>PROCESS</th><th>PID</th><th>REMOTE TARGET</th><th>SOCKETS</th><th>STATE</th><th>SIGNAL</th><th>POLICY</th></tr></thead><tbody>{rows.map((row) => <tr key={keyOf(row)} className={`${selectedKey === keyOf(row) ? "selected-row" : ""} ${row.is_new ? "row-new" : ""}`} onClick={() => setSelectedKey(keyOf(row))}><td><div className="process-cell"><span className="process-dot" />{row.process}</div></td><td className="mono muted-cell">{row.pid}</td><td className="endpoint-cell">{row.remote_ip}<span>:{row.remote_port}</span></td><td className="mono">×{row.count}</td><td><span className="state-label">{row.status}</span></td><td><SignalBadge signal={row.signal} compact /></td><td><button className={`trust-chip ${row.trusted ? "trusted" : ""}`} onClick={(event) => { event.stopPropagation(); void toggleTrust(row.process); }}>{row.policy}</button></td></tr>)}</tbody></table>{rows.length === 0 && <div className="table-empty"><div><Search size={18} /></div><span>NO MATCHES</span><strong>No connections match these filters</strong><p>Try another search term or signal filter.</p></div>}</div>
  </section>;
}

function SignalBadge({ signal, compact = false }: { signal: string; compact?: boolean }) {
  const Icon = signal === "LOCKED" ? ShieldCheck : signal === "UNKNOWN" ? ShieldAlert : signal === "PORT-DRIFT" ? AlertTriangle : Clock3;
  return <span className={`signal-badge signal-${signal.toLowerCase().replace("-", "")} ${compact ? "compact" : ""}`}><Icon size={compact ? 12 : 14} />{signal}</span>;
}

function Detail({ label, value }: { label: string; value: string }) {
  return <div className="detail-row"><span>{label}</span><b>{value}</b></div>;
}

function HistoryPage({ rows }: { rows: HistoryRow[] }) {
  return <section className="page-panel"><PanelHeading title="CONNECTION HISTORY" meta={`${rows.length} RECORDS`} icon={Database} /><div className="table-scroll"><table className="connection-table"><thead><tr><th>PROCESS</th><th>REMOTE TARGET</th><th>SIGNAL</th><th>OBSERVATIONS</th><th>FIRST SEEN</th><th>LAST SEEN</th></tr></thead><tbody>{rows.map((row, index) => <tr key={`${row.process}-${row.remote_ip}-${row.remote_port}-${index}`}><td>{row.process}</td><td className="endpoint-cell">{row.remote_ip}:{row.remote_port}</td><td><SignalBadge signal={row.signal} compact /></td><td>{row.hits}</td><td className="muted-cell">{row.first_seen}</td><td className="muted-cell">{row.last_seen}</td></tr>)}</tbody></table>{rows.length === 0 && <div className="table-empty"><span>NO HISTORY YET</span><strong>Connection records will appear here</strong><p>Keep monitoring active to build a local history.</p></div>}</div></section>;
}

function TrustPage({ processes, onRemove }: { processes: string[]; onRemove: (process: string) => void }) {
  return <section className="page-panel"><PanelHeading title="TRUST LEDGER" meta={`${processes.length} PROCESSES`} icon={ShieldCheck} /><p className="page-description">Trusted process names are stored locally and used by the signal classifier.</p>{processes.length ? <div className="ledger-list">{processes.map((process) => <div className="ledger-row" key={process}><ShieldCheck size={16} /><span>{process}</span><button className="button-secondary" onClick={() => onRemove(process)}>Remove trust</button></div>)}</div> : <div className="table-empty"><span>LEDGER EMPTY</span><strong>No trusted processes yet</strong><p>Trust a process from the connection inspector.</p></div>}</section>;
}

function SettingsPage() {
  return <section className="page-panel settings-page"><PanelHeading title="APPLICATION SETTINGS" meta="LOCAL CONFIGURATION" icon={Settings2} /><div className="setting-row"><div><strong>Scanner engine</strong><span>Rust native TCP table scanner</span></div><b>RUST</b></div><div className="setting-row"><div><strong>History storage</strong><span>SQLite database in the local Beacon data directory</span></div><b>SQLITE</b></div><div className="setting-row"><div><strong>Network privacy</strong><span>Connection data is processed locally</span></div><b>LOCAL ONLY</b></div></section>;
}

export default App;
