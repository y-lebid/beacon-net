import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import {
  Activity, AlertTriangle, ArrowDownRight, ArrowUpRight, Check,
  CircleHelp, Clock3, Copy, Cpu, Database, Download, Gauge, History,
  Layers, Link2, LockKeyhole, Minus, PanelLeftClose, PanelLeftOpen, PanelRightClose, PanelRightOpen,
  Pause, Radio, RefreshCw, Search, Settings,
  ShieldAlert, ShieldCheck, Snowflake, X, Maximize2,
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
  { id: "live", label: "Live Radar", icon: Activity },
  { id: "connections", label: "Connections", icon: Link2 },
  { id: "history", label: "History", icon: History },
  { id: "trust", label: "Trust Ledger", icon: ShieldCheck },
  { id: "settings", label: "Settings", icon: Settings },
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
  const [maximized, setMaximized] = useState(false);
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);
  const [inspectorOpen, setInspectorOpen] = useState(true);
  const [winterMode, setWinterMode] = useState<boolean>(() => {
    try { return localStorage.getItem("beacon.winterMode") === "true"; }
    catch { return false; }
  });
  const [pendingUpdate, setPendingUpdate] = useState<Update | null>(null);
  const [updateDismissed, setUpdateDismissed] = useState(false);
  const [updatePhase, setUpdatePhase] = useState<"idle" | "checking" | "uptodate" | "available" | "downloading" | "error">("idle");
  const [updateProgress, setUpdateProgress] = useState<number | null>(null);
  const [updateError, setUpdateError] = useState<string | null>(null);
  const [splashPhase, setSplashPhase] = useState<"visible" | "leaving" | "done">("visible");

  useEffect(() => {
    try { localStorage.setItem("beacon.winterMode", String(winterMode)); }
    catch { /* ignore storage errors */ }
  }, [winterMode]);

  const checkForUpdates = useCallback(async (manual = false) => {
    if (manual) {
      setUpdatePhase("checking");
      setUpdateError(null);
    }
    try {
      const update = await check();
      if (update) {
        setPendingUpdate(update);
        setUpdateDismissed(false);
        setUpdatePhase("available");
        setUpdateError(null);
      } else if (manual) {
        setUpdatePhase("uptodate");
      }
    } catch (err) {
      console.error("Update check failed:", err);
      if (manual) {
        setUpdatePhase("error");
        setUpdateError(err instanceof Error ? err.message : String(err));
      }
    }
  }, []);

  const installUpdate = useCallback(async () => {
    if (!pendingUpdate || updatePhase === "downloading") return;
    setUpdatePhase("downloading");
    setUpdateProgress(0);
    setUpdateError(null);
    let totalBytes = 0;
    let downloaded = 0;
    try {
      await pendingUpdate.downloadAndInstall((event) => {
        if (event.event === "Started") {
          totalBytes = event.data.contentLength ?? 0;
        } else if (event.event === "Progress") {
          downloaded += event.data.chunkLength;
          if (totalBytes > 0) {
            setUpdateProgress(Math.min(100, Math.round((downloaded / totalBytes) * 100)));
          }
        } else if (event.event === "Finished") {
          setUpdateProgress(100);
        }
      });
      await relaunch();
    } catch (err) {
      console.error("Update install failed:", err);
      setUpdatePhase("error");
      setUpdateError(err instanceof Error ? err.message : String(err));
    }
  }, [pendingUpdate, updatePhase]);

  useEffect(() => {
    const timer = window.setTimeout(() => { void checkForUpdates(false); }, 2500);
    return () => window.clearTimeout(timer);
  }, [checkForUpdates]);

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
    <div className={`window-shell ${sidebarCollapsed ? "sidebar-is-collapsed" : ""} ${inspectorOpen ? "inspector-is-open" : ""} ${winterMode ? "winter-mode" : ""}`}>
      {winterMode && <SnowfallCanvas />}
      <div className="window-backdrop" aria-hidden="true">
        <img src="/background.png" alt="" className="window-bg-art" />
      </div>
      <header className="titlebar" onMouseDown={(event) => {
        if (event.button === 0 && !(event.target as HTMLElement).closest("button,input")) void currentWindow.startDragging();
      }} onDoubleClick={() => void currentWindow.toggleMaximize().then(() => currentWindow.isMaximized().then(setMaximized))}>
        <div className={`brand-lockup ${sidebarCollapsed ? "collapsed" : ""}`}>
          <svg className="brand-logo" viewBox="0 0 40 40" fill="none" aria-hidden="true">
            <path d="M7 29 C7 15.5 28 15.5 28 29 L29 35.5 C29 37 27.6 38 26 38 L9 38 C7.4 38 6 37 6 35.5 Z" fill="var(--logo-color, #F2E9D8)" />
            <rect x="11.5" y="23.5" width="3.8" height="7" rx="1.9" fill="var(--bg-sidebar, #0D0D0F)" />
            <rect x="19" y="23.5" width="3.8" height="7" rx="1.9" fill="var(--bg-sidebar, #0D0D0F)" />
            <path d="M21 16.5 L24 12.5" stroke="var(--logo-color, #F2E9D8)" strokeWidth="2.6" strokeLinecap="round" />
            <circle cx="25" cy="11.2" r="2.8" fill="var(--logo-color, #F2E9D8)" />
            <path d="M24 6.5 C27.8 5.4 31.4 7.5 32.8 11.4" stroke="var(--logo-color, #F2E9D8)" strokeWidth="2.4" strokeLinecap="round" />
            <path d="M23.2 2.8 C29.4 1.2 35.2 4.6 37 10.6" stroke="var(--logo-color, #F2E9D8)" strokeOpacity="0.88" strokeWidth="2.4" strokeLinecap="round" />
          </svg>
          {!sidebarCollapsed && <div className="brand-copy"><b>Beacon</b></div>}
        </div>
        <div className="titlebar-center">
          <label className="global-search"><Search size={15} /><input id="global-search" value={query} onChange={(event) => setQuery(event.target.value)} placeholder="Search processes, sockets, endpoints..." /><kbd>Ctrl K</kbd></label>
        </div>
        <div className={`titlebar-actions ${inspectorOpen ? "inspector-open" : ""}`}>
          <button className={`live-toggle ${snapshot?.monitoring ? "is-live" : "is-paused"}`} onClick={() => void toggleMonitoring()}>
            {snapshot?.monitoring ? <span className="pulse-dot" /> : <Pause size={13} />}
            {snapshot?.monitoring ? "Live" : "Paused"}
          </button>
          <span className={`engine-pill ${snapshot?.scanner_online ? "online" : "offline"}`}><span />{snapshot?.scanner_online ? "Rust Engine" : backendError ? "Engine Error" : "Starting"}</span>
          <button
            type="button"
            className={`icon-button panel-toggle ${inspectorOpen ? "active" : ""}`}
            title={inspectorOpen ? "Hide Inspector" : "Show Inspector"}
            aria-label={inspectorOpen ? "Hide Inspector" : "Show Inspector"}
            onClick={() => setInspectorOpen((open) => !open)}
          >
            {inspectorOpen ? <PanelRightClose size={16} strokeWidth={1.8} /> : <PanelRightOpen size={16} strokeWidth={1.8} />}
          </button>
          <div className="window-actions">
            <button aria-label="Minimize" onClick={() => void currentWindow.minimize()}><Minus size={15} /></button>
            <button aria-label={maximized ? "Restore" : "Maximize"} onClick={() => void currentWindow.toggleMaximize().then(() => currentWindow.isMaximized().then(setMaximized))}><Maximize2 size={13} /></button>
            <button className="close-button" aria-label="Close" onClick={() => void currentWindow.close()}><X size={16} /></button>
          </div>
        </div>
      </header>

      <div className="app-layout">
        <aside className={`sidebar ${sidebarCollapsed ? "collapsed" : ""}`}>
          <nav>{navItems.map(({ id, label, icon: Icon }) => <button key={id} title={label} className={`nav-item ${page === id ? "active" : ""}`} onClick={() => setPage(id)}><Icon size={20} strokeWidth={1.8} /><span>{label}</span>{id === "live" && <span className="nav-indicator" />}</button>)}</nav>
          <div className="sidebar-spacer" />
          <div className="engine-card">
            <div className="engine-card-head"><span><i className={`engine-dot ${snapshot?.scanner_online ? "online" : "idle"}`} /> Engine // Rust</span><b className={snapshot?.scanner_online ? "good" : "dim"}>{snapshot?.scanner_online ? "Online" : "Idle"}</b></div>
            <div className="engine-metric"><strong>{snapshot?.scan_ms.toFixed(2) ?? "—"}</strong><span>ms scan</span></div>
            <EngineSparkline values={snapshot?.activity ?? []} />
            <div className="engine-method"><LockKeyhole size={14} /><span>Windows TCP table · local only</span></div>
          </div>
          <div className="sidebar-footer">
            <span className="local-label">Beacon v0.2.4</span>
            <button
              type="button"
              className="icon-button sidebar-toggle"
              title={sidebarCollapsed ? "Expand sidebar" : "Collapse sidebar"}
              aria-label={sidebarCollapsed ? "Expand sidebar" : "Collapse sidebar"}
              onClick={() => setSidebarCollapsed((c) => !c)}
            >
              {sidebarCollapsed ? <PanelLeftOpen size={15} strokeWidth={1.8} /> : <PanelLeftClose size={15} strokeWidth={1.8} />}
            </button>
          </div>
        </aside>

        <main className={`main-pane page-${page}`}>
          <div className="page-heading"><div><h1>{title}</h1><p>Local outbound connection visibility, powered by the Rust scanner.</p></div></div>

          {backendError && <div className="error-banner"><AlertTriangle size={17} /><div><b>Monitor backend unavailable</b><small>{backendError}</small></div></div>}

          {pendingUpdate && !updateDismissed && (
            <div className="update-banner" role="status">
              <div className="update-banner-copy">
                <Download size={16} strokeWidth={1.8} />
                <div>
                  <strong>Update available: v{pendingUpdate.version}</strong>
                  <span>
                    {updatePhase === "downloading"
                      ? `Downloading update${updateProgress !== null ? ` (${updateProgress}%)` : "..."}`
                      : updatePhase === "error"
                        ? (updateError ? `Update failed: ${updateError}` : "Update failed. Try again or download from GitHub Releases.")
                        : "A new Beacon Desktop release is ready to install."}
                  </span>
                </div>
              </div>
              <div className="update-banner-actions">
                <button
                  type="button"
                  className="button-secondary"
                  disabled={updatePhase === "downloading"}
                  onClick={() => setUpdateDismissed(true)}
                >
                  Later
                </button>
                <button
                  type="button"
                  className="button-primary"
                  disabled={updatePhase === "downloading"}
                  onClick={() => void installUpdate()}
                >
                  <RefreshCw size={13} className={updatePhase === "downloading" ? "spin" : ""} />
                  {updatePhase === "downloading" ? "Installing..." : "Update & Restart"}
                </button>
              </div>
            </div>
          )}

          <div className="page-content" key={page}>
            {page === "live" && <>
              <section className="metrics-grid">
                <Metric icon={Activity} label="Active sockets" value={String(total)} note="Current snapshot" tone="ivory" spark={snapshot?.activity ?? []} />
                <Metric icon={ShieldAlert} label="Needs review" value={String(count("UNKNOWN"))} note="Not trusted" tone="warn" spark={snapshot?.activity ?? []} />
                <Metric icon={ArrowDownRight} label="Port drift" value={String(count("PORT-DRIFT"))} note="Non-standard" tone="muted" spark={snapshot?.activity ?? []} />
                <Metric icon={ShieldCheck} label="Trusted" value={String(count("LOCKED"))} note="Standard ports" tone="ivory" spark={snapshot?.activity ?? []} />
                <Metric icon={Gauge} label="Table read" value={`${snapshot?.scan_ms.toFixed(1) ?? "0.0"} ms`} note="TCP table · Rust" tone="ivory" spark={snapshot?.activity ?? []} />
              </section>

              <div className="overview-grid">
                <section className="panel activity-panel"><PanelHeading title="Network activity" meta="60 second trace" icon={Activity} /><ActivityChart values={snapshot?.activity ?? []} /></section>
                <section className="panel signal-panel"><PanelHeading title="Signal distribution" meta={`${total} sockets`} icon={Radio} />{(["UNKNOWN", "PORT-DRIFT", "LOCKED", "STANDBY"] as const).map((signal) => <SignalBar key={signal} signal={signal} label={signal === "PORT-DRIFT" ? "Port drift" : signal === "UNKNOWN" ? "Needs review" : signal === "LOCKED" ? "Trusted" : "Standby"} value={count(signal)} total={total} />)}</section>
              </div>
              <ConnectionSection rows={visibleRows} selectedKey={selectedKey} setSelectedKey={(k) => { setSelectedKey(k); setInspectorOpen(true); }} filter={filter} setFilter={setFilter} toggleTrust={toggleTrust} />
            </>}

            {page === "connections" && <ConnectionSection rows={visibleRows} selectedKey={selectedKey} setSelectedKey={(k) => { setSelectedKey(k); setInspectorOpen(true); }} filter={filter} setFilter={setFilter} toggleTrust={toggleTrust} />}
            {page === "history" && <HistoryPage rows={history} />}
            {page === "trust" && <TrustPage processes={ledger} onRemove={(process) => void toggleTrust(process)} />}
            {page === "settings" && (
              <SettingsPage
                winterMode={winterMode}
                onToggleWinter={() => setWinterMode((w) => !w)}
                updatePhase={updatePhase}
                updateError={updateError}
                pendingVersion={pendingUpdate?.version ?? null}
                onCheckUpdates={() => void checkForUpdates(true)}
                onInstallUpdate={() => void installUpdate()}
              />
            )}
          </div>
        </main>

        {inspectorOpen && <aside className={`inspector ${selected ? "has-selection" : ""}`}>
          <div className="inspector-heading"><div><span className="eyebrow">DETAILS</span><h2>Inspector</h2></div><button className="icon-button" title="Hide inspector" onClick={() => setInspectorOpen(false)}><X size={15} /></button></div>
          {selected ? <>
            <div className="process-identity"><div className="process-icon"><Cpu size={19} /></div><div><strong title={selected.exe_path}>{selected.process}</strong><span>PID {selected.pid} <i>·</i> {selected.protocol}</span>{(selected.exe_path.toLowerCase().includes("restricted") || selected.process.toLowerCase().startsWith("restricted")) && <small className="restricted-note" title={selected.exe_path}>Path access restricted. Run Beacon with suitable permissions to inspect it.</small>}</div></div>
            <SignalBadge signal={selected.signal} />
            <div className="signal-reason"><CircleHelp size={14} /><span>{selected.signal_reason}</span></div>
            <div className="detail-list"><Detail label="CONNECTION STATE" value={selected.status} /><Detail label="REMOTE ENDPOINT" value={`${selected.remote_ip}:${selected.remote_port}`} /><Detail label="LOCAL PORT" value={String(selected.local_port)} /><Detail label="SOCKET COUNT" value={`×${selected.count}`} /><Detail label="FIRST SEEN" value={selected.first_seen} /><Detail label="LAST SEEN" value={selected.last_seen} /></div>
            <div className="path-block"><span>EXECUTABLE PATH</span><code title={selected.exe_path}>{selected.exe_path || "Path unavailable for this process"}</code></div>
            <div className="inspector-actions"><button className={selected.trusted ? "button-secondary" : "button-primary"} onClick={() => selected.trusted ? void toggleTrust(selected.process) : setPendingTrust(selected)}>{selected.trusted ? <><ShieldAlert size={15} /> Remove trust</> : <><ShieldCheck size={15} /> Trust process</>}</button><button className="button-secondary" onClick={() => void copyEndpoint(selected)}><Copy size={14} /> Copy endpoint</button></div>
          </> : <div className="inspector-empty"><div className="empty-icon"><ArrowUpRight size={28} strokeWidth={2.8} /></div><strong>Select a connection</strong><p>Choose a row to inspect its process, endpoint, state and trust policy.</p><div className="inspector-summary"><span>LIVE SOCKETS</span><b>{total}</b><span>SCAN LATENCY</span><b>{snapshot?.scan_ms.toFixed(2) ?? "0.00"} ms</b></div></div>}
        </aside>}
      </div>
      {toast && <div className="toast"><Check size={15} />{toast}</div>}
      {pendingTrust && <div className="modal-backdrop" role="presentation" onMouseDown={(event) => { if (event.target === event.currentTarget) setPendingTrust(null); }}><section className="trust-dialog" role="dialog" aria-modal="true" aria-labelledby="trust-title"><span className="eyebrow">SHARED WITH TERMINAL WHITELIST</span><h2 id="trust-title">Trust {pendingTrust.process}?</h2><p>This adds the process name to the shared whitelist. The current whitelist format does not bind trust to an executable path or hash.</p><div className="trust-path"><span>Executable path</span><code>{pendingTrust.exe_path || "Unavailable for this process"}</code></div><div className="trust-checks"><span>Authenticode signature <b>Not checked</b></span><span>SHA-256 hash <b>Not checked</b></span><span>Previously observed <b>{pendingTrust.first_seen ? "Yes" : "No"}</b></span></div><div className="trust-dialog-actions"><button className="button-secondary" onClick={() => setPendingTrust(null)}>Cancel</button><button className="button-primary" onClick={() => { void toggleTrust(pendingTrust.process); setPendingTrust(null); }}>Trust process name</button></div></section></div>}
      {splashPhase !== "done" && <Splash leaving={splashPhase === "leaving"} />}
    </div>
  );
}

function Metric({ icon: Icon, label, value, note, tone, spark = [] }: { icon: typeof Activity; label: string; value: string; note: string; tone: string; spark?: number[] }) {
  return <article className={`metric-card tone-${tone}`}><div className="metric-top"><Icon size={16} strokeWidth={1.8} /><span>{label}</span></div><div className="metric-body"><div className="metric-left"><div className="metric-value"><AnimatedValue value={value} /></div><div className="metric-note">{note}</div></div><MetricSparkline values={spark} id={label.replace(/\s+/g, "-").toLowerCase()} /></div></article>;
}

function smoothValues(vals: number[]): number[] {
  if (vals.length < 3) return vals;
  return vals.map((v, i) => {
    const prev = vals[Math.max(0, i - 1)];
    const next = vals[Math.min(vals.length - 1, i + 1)];
    return prev * 0.25 + v * 0.5 + next * 0.25;
  });
}

function smoothSvgPath(points: { x: number; y: number }[]): string {
  if (points.length === 0) return "";
  if (points.length === 1) return `M ${points[0].x.toFixed(2)} ${points[0].y.toFixed(2)}`;
  if (points.length === 2) {
    return `M ${points[0].x.toFixed(2)} ${points[0].y.toFixed(2)} L ${points[1].x.toFixed(2)} ${points[1].y.toFixed(2)}`;
  }

  let d = `M ${points[0].x.toFixed(2)} ${points[0].y.toFixed(2)}`;
  for (let i = 0; i < points.length - 1; i++) {
    const p0 = points[Math.max(0, i - 1)];
    const p1 = points[i];
    const p2 = points[i + 1];
    const p3 = points[Math.min(points.length - 1, i + 2)];

    let dy1 = (p2.y - p0.y) / 6;
    let dy2 = (p3.y - p1.y) / 6;
    // Prevent overshoot/sharp hooks on flat-to-step transitions
    if ((p1.y - p0.y) * (p2.y - p1.y) <= 0) dy1 = 0;
    if ((p2.y - p1.y) * (p3.y - p2.y) <= 0) dy2 = 0;

    const cp1x = p1.x + (p2.x - p1.x) / 3;
    const cp1y = p1.y + dy1;
    const cp2x = p2.x - (p2.x - p1.x) / 3;
    const cp2y = p2.y - dy2;

    d += ` C ${cp1x.toFixed(2)} ${cp1y.toFixed(2)}, ${cp2x.toFixed(2)} ${cp2y.toFixed(2)}, ${p2.x.toFixed(2)} ${p2.y.toFixed(2)}`;
  }
  return d;
}

function MetricSparkline({ values, id }: { values: number[]; id: string }) {
  const nonZero = values.filter((v) => v > 0);
  const base = nonZero.length >= 4 ? nonZero.slice(-14) : [2, 3, 2.5, 4, 3.5, 5, 4.5];
  const min = Math.min(...base);
  const max = Math.max(...base);
  const rawSeries = max - min < 1 ? base.map((v, i) => v + Math.sin(i * 0.75) * 0.5 + Math.cos(i * 0.35) * 0.3) : base;
  const series = smoothValues(smoothValues(rawSeries));
  const sMin = Math.min(...series) - 0.5;
  const sMax = Math.max(...series) + 0.5;
  const coords = series.map((v, i) => ({
    x: (i / Math.max(1, series.length - 1)) * 64,
    y: 27 - ((v - sMin) / Math.max(1, sMax - sMin)) * 21,
  }));
  const linePath = smoothSvgPath(coords);
  const areaPath = `${linePath} L 64 30 L 0 30 Z`;
  const gradId = `spark-${id}`;
  return (
    <svg className="metric-spark" viewBox="0 0 64 30" preserveAspectRatio="none" aria-hidden="true">
      <defs>
        <linearGradient id={gradId} x1="0" x2="0" y1="0" y2="1">
          <stop offset="0" stopColor="var(--tone)" stopOpacity="0.16" />
          <stop offset="1" stopColor="var(--tone)" stopOpacity="0" />
        </linearGradient>
      </defs>
      <path d={areaPath} fill={`url(#${gradId})`} />
      <path d={linePath} fill="none" stroke="var(--tone)" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
}

function EngineSparkline({ values }: { values: number[] }) {
  const nonZero = values.filter((v) => v > 0);
  const base = nonZero.length >= 4 ? nonZero.slice(-18) : [3, 4.5, 4, 5.5, 4.2, 6, 5, 5.6];
  const min = Math.min(...base);
  const max = Math.max(...base);
  const rawSeries = max - min < 1 ? base.map((v, i) => v + Math.sin(i * 0.7) * 0.6 + Math.cos(i * 0.3) * 0.3) : base;
  const series = smoothValues(smoothValues(rawSeries));
  const sMin = Math.min(...series) - 0.5;
  const sMax = Math.max(...series) + 0.5;
  const coords = series.map((v, i) => ({
    x: (i / Math.max(1, series.length - 1)) * 100,
    y: 17 - ((v - sMin) / Math.max(1, sMax - sMin)) * 13,
  }));
  return (
    <svg className="engine-spark" viewBox="0 0 100 20" preserveAspectRatio="none" aria-hidden="true">
      <path d={smoothSvgPath(coords)} fill="none" stroke="var(--text-secondary)" strokeWidth="1.3" strokeLinecap="round" strokeLinejoin="round" />
    </svg>
  );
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
  const coords = values.map((value, index) => ({
    x: (index / Math.max(1, values.length - 1)) * 100,
    y: 93 - (value / max) * 80,
  }));
  const linePath = smoothSvgPath(coords);
  const areaPath = coords.length > 1 ? `${linePath} L 100 93 L 0 93 Z` : "";
  return <div className="chart-wrap"><div className="chart-y"><span>{max}</span><span>{Math.round(max / 2)}</span><span>0</span></div><svg className="activity-chart" viewBox="0 0 100 100" preserveAspectRatio="none"><defs><linearGradient id="activity-fill" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stopColor="#F2E9D8" stopOpacity=".24" /><stop offset="1" stopColor="#F2E9D8" stopOpacity="0" /></linearGradient></defs>{[13, 53, 93].map((y) => <line key={y} x1="0" x2="100" y1={y} y2={y} className="chart-grid" />)}{coords.length > 1 && <><path d={areaPath} fill="url(#activity-fill)" /><path d={linePath} className="chart-line" /></>}</svg><div className="chart-x"><span>−60s</span><span>−30s</span><span>NOW</span></div></div>;
}

function SignalBar({ label, signal, value, total }: { label: string; signal: string; value: number; total: number }) {
  return <div className={`signal-row signal-${signal.toLowerCase().replace("-", "")}`}><div><span className="signal-label"><i />{label}</span><b>{value}</b></div><div className="bar-track"><span style={{ width: `${total ? (value / total) * 100 : 0}%` }} /></div></div>;
}

const filterLabels: Record<Filter, string> = {
  ALL: "All",
  UNKNOWN: "Unknown",
  "PORT-DRIFT": "Port drift",
  LOCKED: "Locked",
  STANDBY: "Standby",
  NEW: "New",
};

function ConnectionSection({ rows, selectedKey, setSelectedKey, filter, setFilter, toggleTrust }: {
  rows: Connection[]; selectedKey: string | null; setSelectedKey: (key: string) => void;
  filter: Filter; setFilter: (filter: Filter) => void;
  toggleTrust: (process: string) => Promise<void>;
}) {
  return <section className="connections-panel"><div className="connection-toolbar"><div className="toolbar-title"><Layers size={18} strokeWidth={1.8} /><h2>Connections</h2></div><div className="filter-pills">{filters.map((item) => <button key={item} className={filter === item ? "selected" : ""} onClick={() => setFilter(item)}>{filterLabels[item]}</button>)}</div></div>
    <div className="table-scroll"><table className="connection-table"><thead><tr><th>Process</th><th>PID</th><th>Remote target</th><th>Sockets</th><th>State</th><th>Signal</th><th>Policy</th></tr></thead><tbody key={filter} className="table-body-animated">{rows.map((row) => <tr key={keyOf(row)} className={`${selectedKey === keyOf(row) ? "selected-row" : ""} ${row.is_new ? "row-new" : ""}`} onClick={() => setSelectedKey(keyOf(row))}><td><div className="process-cell"><span className="process-dot" />{row.process}</div></td><td className="mono muted-cell">{row.pid}</td><td className="endpoint-cell">{row.remote_ip}<span>:{row.remote_port}</span></td><td className="mono">×{row.count}</td><td><span className="state-label">{row.status}</span></td><td><SignalBadge signal={row.signal} compact /></td><td><button className={`trust-chip ${row.trusted ? "trusted" : ""}`} onClick={(event) => { event.stopPropagation(); void toggleTrust(row.process); }}>{row.policy}</button></td></tr>)}</tbody></table>{rows.length === 0 && <div className="table-empty"><div><Search size={18} /></div><span>NO MATCHES</span><strong>No connections match these filters</strong><p>Try another search term or signal filter.</p></div>}</div>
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

function SettingsPage({
  winterMode,
  onToggleWinter,
  updatePhase,
  updateError,
  pendingVersion,
  onCheckUpdates,
  onInstallUpdate,
}: {
  winterMode: boolean;
  onToggleWinter: () => void;
  updatePhase: "idle" | "checking" | "uptodate" | "available" | "downloading" | "error";
  updateError: string | null;
  pendingVersion: string | null;
  onCheckUpdates: () => void;
  onInstallUpdate: () => void;
}) {
  const statusText =
    updatePhase === "checking"
      ? "Checking GitHub Releases..."
      : updatePhase === "uptodate"
        ? "You are on the latest version (v0.2.4)"
        : updatePhase === "available" && pendingVersion
          ? `Version v${pendingVersion} is ready to install`
          : updatePhase === "downloading"
            ? "Downloading and installing update..."
            : updatePhase === "error"
              ? (updateError ? `Could not check for updates: ${updateError}` : "Could not check for updates right now")
              : "Current version v0.2.4";

  return (
    <section className="page-panel settings-page">
      <PanelHeading title="APPLICATION SETTINGS" meta="LOCAL CONFIGURATION" icon={Settings} />
      <div className="setting-row">
        <div>
          <strong><Download size={14} className="inline-icon" /> Application updates</strong>
          <span>{statusText}</span>
        </div>
        {pendingVersion ? (
          <button
            type="button"
            className="button-primary"
            disabled={updatePhase === "downloading"}
            onClick={onInstallUpdate}
          >
            Update &amp; Restart
          </button>
        ) : (
          <button
            type="button"
            className="button-secondary"
            disabled={updatePhase === "checking"}
            onClick={onCheckUpdates}
          >
            <RefreshCw size={13} className={updatePhase === "checking" ? "spin" : ""} />
            {updatePhase === "checking" ? "Checking..." : "Check now"}
          </button>
        )}
      </div>
      <div className="setting-row">
        <div>
          <strong><Snowflake size={14} className="inline-icon" /> Winter mode</strong>
          <span>Gentle snowfall overlay and frosted ice surfaces (off by default)</span>
        </div>
        <div className="setting-control">
          <span className="switch-label">{winterMode ? "ON" : "OFF"}</span>
          <button
            type="button"
            role="switch"
            aria-checked={winterMode}
            className={`switch-pill ${winterMode ? "on" : ""}`}
            onClick={onToggleWinter}
          >
            <span className="switch-knob" />
          </button>
        </div>
      </div>
      <div className="setting-row"><div><strong>Scanner engine</strong><span>Rust native TCP table scanner</span></div><b>RUST</b></div>
      <div className="setting-row"><div><strong>History storage</strong><span>SQLite database in the local Beacon data directory</span></div><b>SQLITE</b></div>
      <div className="setting-row"><div><strong>Network privacy</strong><span>Connection data is processed locally</span></div><b>LOCAL ONLY</b></div>
    </section>
  );
}

function SnowfallCanvas() {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;

    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    let rafId = 0;
    let width = 0;
    let height = 0;

    type Flake = { x: number; y: number; r: number; vy: number; vx: number; tier: number; phase: number };
    const tiers: Flake[][] = [[], [], []];
    const tierStyles = [
      "rgba(220, 238, 250, 0.32)",
      "rgba(220, 238, 250, 0.52)",
      "rgba(220, 238, 250, 0.76)",
    ];

    const resize = () => {
      const parent = canvas.parentElement;
      if (!parent) return;
      width = parent.clientWidth;
      height = parent.clientHeight;
      canvas.width = width;
      canvas.height = height;
    };

    resize();
    for (let i = 0; i < 45; i++) {
      const tier = i % 3;
      tiers[tier].push({
        x: Math.random() * Math.max(width, 1200),
        y: Math.random() * Math.max(height, 800),
        r: 1.1 + tier * 0.65,
        vy: 0.45 + Math.random() * 0.75,
        vx: (Math.random() - 0.5) * 0.28,
        tier,
        phase: Math.random() * Math.PI * 2,
      });
    }

    const tick = (t: number) => {
      ctx.clearRect(0, 0, width, height);
      const swayBase = t * 0.001;
      for (let tierIdx = 0; tierIdx < 3; tierIdx++) {
        ctx.fillStyle = tierStyles[tierIdx];
        ctx.beginPath();
        for (const f of tiers[tierIdx]) {
          f.y += f.vy;
          f.x += f.vx + Math.sin(swayBase + f.phase) * 0.22;
          if (f.y > height + 6) {
            f.y = -6;
            f.x = Math.random() * width;
          }
          if (f.x > width + 6) f.x = -6;
          if (f.x < -6) f.x = width + 6;

          ctx.moveTo(f.x + f.r, f.y);
          ctx.arc(f.x, f.y, f.r, 0, Math.PI * 2);
        }
        ctx.fill();
      }
      rafId = requestAnimationFrame(tick);
    };

    const ro = new ResizeObserver(resize);
    if (canvas.parentElement) ro.observe(canvas.parentElement);
    rafId = requestAnimationFrame(tick);

    return () => {
      cancelAnimationFrame(rafId);
      ro.disconnect();
    };
  }, []);

  return <canvas ref={canvasRef} className="winter-snow-canvas" aria-hidden="true" />;
}

export default App;
