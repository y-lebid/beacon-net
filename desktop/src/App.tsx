import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import {
  Activity, AlertTriangle, ArrowDownRight, Check, ChevronDown,
  CircleHelp, Clock3, Copy, Cpu, Database, Download, Gauge, History,
  Languages, Layers, Link2, LockKeyhole, Maximize, Maximize2, Minimize, Minimize2, Minus, PanelLeftClose, PanelLeftOpen, PanelRightClose, PanelRightOpen,
  Pause, Radio, RefreshCw, Search, Settings,
  ShieldAlert, ShieldCheck, Snowflake, X,
} from "lucide-react";
import {
  APP_VERSION,
  isLanguage,
  LANGUAGE_OPTIONS,
  translations,
  translatePolicy,
  translateSignal,
  translateSignalReason,
  type Language,
  type Translations,
} from "./i18n";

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

const navItems: { id: Page; icon: typeof Activity }[] = [
  { id: "live", icon: Activity },
  { id: "connections", icon: Link2 },
  { id: "history", icon: History },
  { id: "trust", icon: ShieldCheck },
  { id: "settings", icon: Settings },
];
const filters: Filter[] = ["ALL", "UNKNOWN", "PORT-DRIFT", "LOCKED", "STANDBY", "NEW"];
const currentWindow = getCurrentWindow();
const isMacOS =
  typeof navigator !== "undefined" &&
  /Mac|Macintosh|MacIntel|MacPPC|Mac68K/i.test(navigator.platform || navigator.userAgent);
const isLinux =
  typeof navigator !== "undefined" &&
  !isMacOS &&
  /Linux|X11/i.test(navigator.platform || navigator.userAgent);
const fullscreenShortcut = isMacOS ? "⌃⌘F" : "F11";
const searchShortcut = isMacOS ? "⌘K" : "Ctrl K";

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
  const [fullscreen, setFullscreen] = useState(false);
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);
  const [inspectorOpen, setInspectorOpen] = useState(true);
  const [language, setLanguage] = useState<Language>(() => {
    try {
      const saved = localStorage.getItem("beacon.language");
      return isLanguage(saved) ? saved : "en";
    } catch { return "en"; }
  });
  const t = translations[language];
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

  useEffect(() => {
    try { localStorage.setItem("beacon.language", language); }
    catch { /* ignore storage errors */ }
    document.documentElement.lang = language;
  }, [language]);

  const setFullscreenMode = useCallback(async (next: boolean) => {
    try {
      await currentWindow.setFullscreen(next);
      setFullscreen(next);
      try { localStorage.setItem("beacon.fullscreen", String(next)); }
      catch { /* ignore storage errors */ }
      setMaximized(await currentWindow.isMaximized());
    } catch (error) {
      setBackendError(String(error));
    }
  }, []);

  const toggleFullscreen = useCallback(async () => {
    try {
      const current = await currentWindow.isFullscreen();
      await setFullscreenMode(!current);
    } catch (error) {
      setBackendError(String(error));
    }
  }, [setFullscreenMode]);

  const toggleMaximize = useCallback(async () => {
    try {
      if (await currentWindow.isFullscreen()) {
        await currentWindow.setFullscreen(false);
        setFullscreen(false);
        try { localStorage.setItem("beacon.fullscreen", "false"); }
        catch { /* ignore storage errors */ }
      } else {
        await currentWindow.toggleMaximize();
      }
      setMaximized(await currentWindow.isMaximized());
    } catch (error) {
      setBackendError(String(error));
    }
  }, []);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;

    const syncWindowState = async () => {
      try {
        const [isFs, isMax] = await Promise.all([
          currentWindow.isFullscreen(),
          currentWindow.isMaximized(),
        ]);
        if (!active) return;
        setFullscreen(isFs);
        setMaximized(isMax);
        try { localStorage.setItem("beacon.fullscreen", String(isFs)); }
        catch { /* ignore storage errors */ }
      } catch {
        /* ignore window state query errors */
      }
    };

    const init = async () => {
      let shouldRestoreFullscreen = false;
      try { shouldRestoreFullscreen = localStorage.getItem("beacon.fullscreen") === "true"; }
      catch { shouldRestoreFullscreen = false; }

      if (shouldRestoreFullscreen) {
        try { await currentWindow.setFullscreen(true); }
        catch { /* ignore fullscreen restore errors */ }
      }
      await syncWindowState();

      try {
        unlisten = await currentWindow.onResized(() => {
          void syncWindowState();
        });
      } catch {
        /* ignore resize listener errors */
      }
    };

    void init();
    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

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
      if (
        isMacOS
          ? event.ctrlKey && event.metaKey && event.key.toLowerCase() === "f"
          : event.key === "F11"
      ) {
        event.preventDefault();
        void toggleFullscreen();
      }
      if (event.key === "Escape") {
        if (pendingTrust) {
          setPendingTrust(null);
        } else if (query || selectedKey || document.activeElement instanceof HTMLInputElement) {
          setQuery("");
          setSelectedKey(null);
          document.activeElement instanceof HTMLElement && document.activeElement.blur();
        } else if (fullscreen) {
          void setFullscreenMode(false);
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [fullscreen, pendingTrust, query, selectedKey, setFullscreenMode, toggleFullscreen]);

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
  const title = t.nav[page];

  async function toggleMonitoring() {
    const enabled = !(snapshot?.monitoring ?? true);
    try { await invoke("set_monitoring", { enabled }); await refresh(); }
    catch (error) { setBackendError(String(error)); }
  }

  async function toggleTrust(process: string) {
    const trusted = !(snapshot?.connections.find((row) => row.process.toLowerCase() === process.toLowerCase())?.trusted ?? ledger.includes(process.toLowerCase()));
    try {
      await invoke<boolean>("set_process_trust", { process, trusted });
      setLedger(await invoke<string[]>("get_trust_ledger"));
      await refresh();
    } catch (error) { setBackendError(String(error)); }
  }

  async function copyEndpoint(row: Connection) {
    try {
      await navigator.clipboard.writeText(`${row.remote_ip}:${row.remote_port}`);
      setToast(t.toasts.endpointCopied);
      window.setTimeout(() => setToast(""), 1800);
    } catch { setToast(t.toasts.clipboardUnavailable); window.setTimeout(() => setToast(""), 1800); }
  }

  return (
    <div className={`window-shell ${isMacOS ? "is-macos" : ""} ${isLinux ? "is-linux" : ""} ${sidebarCollapsed ? "sidebar-is-collapsed" : ""} ${inspectorOpen ? "inspector-is-open" : ""} ${winterMode ? "winter-mode" : ""} ${maximized ? "is-maximized" : ""} ${fullscreen ? "is-fullscreen" : ""} ${splashPhase === "visible" ? "is-splashing" : ""}`}>
      {winterMode && <SnowfallCanvas />}
      <div className="window-backdrop" aria-hidden="true">
        <img src={winterMode ? "/background-winter.png?v=hd" : "/background.png?v=hd"} alt="" className="window-bg-art" />
      </div>
      <header data-tauri-drag-region className="titlebar" onMouseDown={(event) => {
        if (!fullscreen && event.button === 0 && !(event.target as HTMLElement).closest("button,input")) void currentWindow.startDragging();
      }} onDoubleClick={() => void toggleMaximize()}>
        <div className={`brand-lockup ${sidebarCollapsed ? "collapsed" : ""}`}>
          <BeaconMascot className="brand-logo" live={snapshot?.monitoring ?? true} />
          {!sidebarCollapsed && <div className="brand-copy"><b>Beacon</b></div>}
        </div>
        <div className="titlebar-center">
          <label className="global-search"><Search size={15} /><input id="global-search" value={query} onChange={(event) => setQuery(event.target.value)} placeholder={t.titlebar.searchPlaceholder} /><kbd>{searchShortcut}</kbd></label>
        </div>
        <div className={`titlebar-actions ${inspectorOpen ? "inspector-open" : ""}`}>
          <button className={`live-toggle ${snapshot?.monitoring ? "is-live" : "is-paused"}`} onClick={() => void toggleMonitoring()}>
            {snapshot?.monitoring ? <span className="pulse-dot" /> : <Pause size={13} />}
            {snapshot?.monitoring ? t.titlebar.live : t.titlebar.paused}
          </button>
          <span className={`engine-pill ${snapshot?.scanner_online ? "online" : "offline"}`}><span />{snapshot?.scanner_online ? t.titlebar.rustEngine : backendError ? t.titlebar.engineError : t.titlebar.starting}</span>
          <button
            type="button"
            className={`icon-button panel-toggle ${inspectorOpen ? "active" : ""}`}
            title={inspectorOpen ? t.titlebar.hideInspector : t.titlebar.showInspector}
            aria-label={inspectorOpen ? t.titlebar.hideInspector : t.titlebar.showInspector}
            onClick={() => setInspectorOpen((open) => !open)}
          >
            {inspectorOpen ? <PanelRightClose size={16} strokeWidth={1.8} /> : <PanelRightOpen size={16} strokeWidth={1.8} />}
          </button>
          <button
            type="button"
            className={`icon-button fullscreen-toggle ${fullscreen ? "active" : ""}`}
            title={fullscreen ? t.titlebar.exitFullscreen(fullscreenShortcut) : t.titlebar.enterFullscreen(fullscreenShortcut)}
            aria-label={fullscreen ? t.titlebar.exitFullscreen(fullscreenShortcut) : t.titlebar.enterFullscreen(fullscreenShortcut)}
            onClick={() => void toggleFullscreen()}
          >
            {fullscreen ? <Minimize size={15} strokeWidth={1.8} /> : <Maximize size={15} strokeWidth={1.8} />}
          </button>
          {!isMacOS && (
            <div className="window-actions">
              <button type="button" title={t.titlebar.minimize} aria-label={t.titlebar.minimize} onClick={() => void currentWindow.minimize()}>
                {isLinux ? <LinuxWindowIcon kind="minimize" /> : <Minus size={15} />}
              </button>
              <button type="button" title={maximized ? t.titlebar.restore : t.titlebar.maximize} aria-label={maximized ? t.titlebar.restore : t.titlebar.maximize} onClick={() => void toggleMaximize()}>
                {isLinux ? <LinuxWindowIcon kind={maximized ? "restore" : "maximize"} /> : (maximized ? <Minimize2 size={13} /> : <Maximize2 size={13} />)}
              </button>
              <button type="button" className="close-button" title={t.titlebar.close} aria-label={t.titlebar.close} onClick={() => void currentWindow.close()}>
                {isLinux ? <LinuxWindowIcon kind="close" /> : <X size={16} />}
              </button>
            </div>
          )}
        </div>
      </header>

      <div className="app-layout">
        <aside className={`sidebar ${sidebarCollapsed ? "collapsed" : ""}`}>
          <nav>
            <span
              className="nav-active-pill"
              aria-hidden="true"
              style={{ transform: `translateY(${Math.max(0, navItems.findIndex((i) => i.id === page)) * 46}px)` }}
            />
            {navItems.map(({ id, icon: Icon }) => <button key={id} type="button" title={t.nav[id]} className={`nav-item ${page === id ? "active" : ""}`} onClick={() => setPage(id)}><Icon size={19} strokeWidth={1.8} /><span>{t.nav[id]}</span>{id === "live" && <span className="nav-indicator" />}</button>)}
          </nav>
          <div className="sidebar-spacer" />
          <div className="engine-card">
            <div className="engine-card-head"><span><i className={`engine-dot ${snapshot?.scanner_online ? "online" : "idle"}`} /> {t.sidebar.engineLabel}</span><b className={snapshot?.scanner_online ? "good" : "dim"}>{snapshot?.scanner_online ? t.sidebar.online : t.sidebar.idle}</b></div>
            <div className="engine-metric"><strong>{snapshot?.scan_ms.toFixed(2) ?? "—"}</strong><span>{t.sidebar.msScan}</span></div>
            <EngineSparkline values={snapshot?.activity ?? []} />
            <div className="engine-method"><LockKeyhole size={14} /><span>{t.sidebar.engineMethod}</span></div>
          </div>
          <div className="sidebar-footer">
            <span className="local-label">Beacon v{APP_VERSION}</span>
            <button
              type="button"
              className="icon-button sidebar-toggle"
              title={sidebarCollapsed ? t.sidebar.expandSidebar : t.sidebar.collapseSidebar}
              aria-label={sidebarCollapsed ? t.sidebar.expandSidebar : t.sidebar.collapseSidebar}
              onClick={() => setSidebarCollapsed((c) => !c)}
            >
              {sidebarCollapsed ? <PanelLeftOpen size={15} strokeWidth={1.8} /> : <PanelLeftClose size={15} strokeWidth={1.8} />}
            </button>
          </div>
        </aside>

        <main className={`main-pane page-${page}`}>
          <div className="page-heading"><div><h1>{title}</h1><p>{t.header.subtitle}</p></div></div>

          {backendError && <div className="error-banner"><AlertTriangle size={17} /><div><b>{t.banners.backendUnavailable}</b><small>{backendError}</small></div></div>}

          {pendingUpdate && !updateDismissed && (
            <div className="update-banner" role="status">
              <div className="update-banner-copy">
                <Download size={16} strokeWidth={1.8} />
                <div>
                  <strong>{t.banners.updateAvailable(pendingUpdate.version)}</strong>
                  <span>
                    {updatePhase === "downloading"
                      ? t.banners.downloadingProgress(updateProgress)
                      : updatePhase === "error"
                        ? (updateError ? t.banners.updateFailedWithReason(updateError) : t.banners.updateFailedGeneric)
                        : t.banners.updateReady}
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
                  {t.banners.later}
                </button>
                <button
                  type="button"
                  className="button-primary"
                  disabled={updatePhase === "downloading"}
                  onClick={() => void installUpdate()}
                >
                  <RefreshCw size={13} className={updatePhase === "downloading" ? "spin" : ""} />
                  {updatePhase === "downloading" ? t.banners.installing : t.banners.updateAndRestart}
                </button>
              </div>
            </div>
          )}

          <div className="page-content" key={page}>
            {page === "live" && <>
              <section className="metrics-grid">
                <Metric sparkId="sockets" icon={Activity} label={t.metrics.activeSockets} value={String(total)} note={t.metrics.currentSnapshot} tone="ivory" spark={snapshot?.activity ?? []} />
                <Metric sparkId="review" icon={ShieldAlert} label={t.metrics.needsReview} value={String(count("UNKNOWN"))} note={t.metrics.notTrusted} tone="warn" spark={snapshot?.activity ?? []} />
                <Metric sparkId="drift" icon={ArrowDownRight} label={t.metrics.portDrift} value={String(count("PORT-DRIFT"))} note={t.metrics.nonStandard} tone="muted" spark={snapshot?.activity ?? []} />
                <Metric sparkId="trusted" icon={ShieldCheck} label={t.metrics.trusted} value={String(count("LOCKED"))} note={t.metrics.standardPorts} tone="ivory" spark={snapshot?.activity ?? []} />
                <Metric sparkId="latency" icon={Gauge} label={t.metrics.tableRead} value={`${snapshot?.scan_ms.toFixed(1) ?? "0.0"} ${t.metrics.msUnit}`} note={t.metrics.tcpTableRust} tone="ivory" spark={snapshot?.activity ?? []} />
              </section>

              <div className="overview-grid">
                <section className="panel activity-panel"><PanelHeading title={t.overview.networkActivity} meta={t.overview.trace60s} icon={Activity} /><ActivityChart values={snapshot?.activity ?? []} t={t} /></section>
                <section className="panel signal-panel"><PanelHeading title={t.overview.signalDistribution} meta={t.overview.socketsCount(total)} icon={Radio} />{(["UNKNOWN", "PORT-DRIFT", "LOCKED", "STANDBY"] as const).map((signal) => <SignalBar key={signal} signal={signal} label={signal === "PORT-DRIFT" ? t.metrics.portDrift : signal === "UNKNOWN" ? t.metrics.needsReview : signal === "LOCKED" ? t.metrics.trusted : t.overview.standby} value={count(signal)} total={total} />)}</section>
              </div>
              <ConnectionSection rows={visibleRows} selectedKey={selectedKey} setSelectedKey={(k) => { setSelectedKey(k); setInspectorOpen(true); }} filter={filter} setFilter={setFilter} toggleTrust={toggleTrust} t={t} language={language} />
            </>}

            {page === "connections" && <ConnectionSection rows={visibleRows} selectedKey={selectedKey} setSelectedKey={(k) => { setSelectedKey(k); setInspectorOpen(true); }} filter={filter} setFilter={setFilter} toggleTrust={toggleTrust} t={t} language={language} />}
            {page === "history" && <HistoryPage rows={history} t={t} language={language} />}
            {page === "trust" && <TrustPage processes={ledger} onRemove={(process) => void toggleTrust(process)} t={t} />}
            {page === "settings" && (
              <SettingsPage
                language={language}
                onChangeLanguage={setLanguage}
                fullscreen={fullscreen}
                onToggleFullscreen={() => void toggleFullscreen()}
                winterMode={winterMode}
                onToggleWinter={() => setWinterMode((w) => !w)}
                updatePhase={updatePhase}
                updateError={updateError}
                pendingVersion={pendingUpdate?.version ?? null}
                onCheckUpdates={() => void checkForUpdates(true)}
                onInstallUpdate={() => void installUpdate()}
                t={t}
              />
            )}
          </div>
        </main>

        {inspectorOpen && <aside className={`inspector ${selected ? "has-selection" : ""}`}>
          <div className="inspector-heading"><div><span className="eyebrow">{t.inspector.eyebrow}</span><h2>{t.inspector.title}</h2></div><button className="icon-button" title={t.inspector.hide} onClick={() => setInspectorOpen(false)}><X size={15} /></button></div>
          {selected ? <>
            <div className="process-identity"><div className="process-icon"><Cpu size={19} /></div><div><strong title={selected.exe_path}>{selected.process}</strong><span>PID {selected.pid} <i>·</i> {selected.protocol}</span>{(selected.exe_path.toLowerCase().includes("restricted") || selected.process.toLowerCase().startsWith("restricted")) && <small className="restricted-note" title={selected.exe_path}>{t.inspector.restrictedNote}</small>}</div></div>
            <SignalBadge signal={selected.signal} language={language} />
            <div className="signal-reason"><CircleHelp size={14} /><span>{translateSignalReason(selected.signal_reason, language)}</span></div>
            <div className="detail-list"><Detail label={t.inspector.connectionState} value={selected.status} /><Detail label={t.inspector.remoteEndpoint} value={`${selected.remote_ip}:${selected.remote_port}`} /><Detail label={t.inspector.localPort} value={String(selected.local_port)} /><Detail label={t.inspector.socketCount} value={`×${selected.count}`} /><Detail label={t.inspector.firstSeen} value={selected.first_seen} /><Detail label={t.inspector.lastSeen} value={selected.last_seen} /></div>
            <div className="path-block"><span>{t.inspector.executablePath}</span><code title={selected.exe_path}>{selected.exe_path || t.inspector.pathUnavailable}</code></div>
            <div className="inspector-actions"><button className={selected.trusted ? "button-secondary" : "button-primary"} onClick={() => selected.trusted ? void toggleTrust(selected.process) : setPendingTrust(selected)}>{selected.trusted ? <><ShieldAlert size={15} /> {t.inspector.removeTrust}</> : <><ShieldCheck size={15} /> {t.inspector.trustProcess}</>}</button><button className="button-secondary" onClick={() => void copyEndpoint(selected)}><Copy size={14} /> {t.inspector.copyEndpoint}</button></div>
          </> : <div className="inspector-empty"><div className="inspector-reticle" aria-hidden="true"><span className={`reticle-sweep ${snapshot?.monitoring ? "is-live" : ""}`} /><svg width="34" height="34" viewBox="0 0 36 36" fill="none"><circle cx="18" cy="18" r="14" stroke="currentColor" strokeOpacity="0.22" strokeWidth="1" /><circle cx="18" cy="18" r="8.5" stroke="currentColor" strokeOpacity="0.34" strokeWidth="1" strokeDasharray="2.5 2.5" /><path d="M18 2.5V6.5M18 29.5V33.5M2.5 18H6.5M29.5 18H33.5" stroke="currentColor" strokeOpacity="0.35" strokeWidth="1.2" strokeLinecap="round" /><circle cx="18" cy="18" r="2.6" fill="var(--radar-accent, #5B9BFF)" /></svg></div><strong>{t.inspector.emptyTitle}</strong><p>{t.inspector.emptyBody}</p><div className="inspector-summary"><div className="summary-tile"><span>{t.inspector.liveSockets}</span><b>{total}</b></div><div className="summary-tile"><span>{t.inspector.scanLatency}</span><b>{snapshot?.scan_ms.toFixed(2) ?? "0.00"} {t.metrics.msUnit}</b></div></div></div>}
        </aside>}
      </div>
      {toast && <div className="toast"><Check size={15} />{toast}</div>}
      {pendingTrust && <div className="modal-backdrop" role="presentation" onMouseDown={(event) => { if (event.target === event.currentTarget) setPendingTrust(null); }}><section className="trust-dialog" role="dialog" aria-modal="true" aria-labelledby="trust-title"><span className="eyebrow">{t.trustModal.eyebrow}</span><h2 id="trust-title">{t.trustModal.title(pendingTrust.process)}</h2><p>{t.trustModal.body}</p><div className="trust-path"><span>{t.trustModal.executablePath}</span><code>{pendingTrust.exe_path || t.trustModal.unavailable}</code></div><div className="trust-checks"><span>{t.trustModal.signature} <b>{t.trustModal.notChecked}</b></span><span>{t.trustModal.sha256} <b>{t.trustModal.notChecked}</b></span><span>{t.trustModal.previouslyObserved} <b>{pendingTrust.first_seen ? t.trustModal.yes : t.trustModal.no}</b></span></div><div className="trust-dialog-actions"><button className="button-secondary" onClick={() => setPendingTrust(null)}>{t.trustModal.cancel}</button><button className="button-primary" onClick={() => { void toggleTrust(pendingTrust.process); setPendingTrust(null); }}>{t.trustModal.confirm}</button></div></section></div>}
      {splashPhase !== "done" && <Splash leaving={splashPhase === "leaving"} t={t} />}
    </div>
  );
}

function BeaconMascot({ className = "", live = true }: { className?: string; live?: boolean }) {
  return (
    <svg className={`beacon-mascot ${live ? "is-live" : "is-paused"} ${className}`} viewBox="0 0 40 40" fill="none" aria-hidden="true">
      <path d="M7 29 C7 15.5 28 15.5 28 29 L29 35.5 C29 37 27.6 38 26 38 L9 38 C7.4 38 6 37 6 35.5 Z" fill="var(--logo-color, #F5F6F8)" />
      <rect x="11.5" y="23.5" width="3.8" height="7" rx="1.9" fill="var(--bg-sidebar, #0E0F12)" />
      <rect x="19" y="23.5" width="3.8" height="7" rx="1.9" fill="var(--bg-sidebar, #0E0F12)" />
      <path d="M21 16.5 L24 12.5" stroke="var(--logo-color, #F5F6F8)" strokeWidth="2.5" strokeLinecap="round" />
      <circle className="mascot-orb" cx="25" cy="11.2" r="2.8" fill="var(--radar-accent, #60A5FA)" />
      <path className="mascot-arc arc-inner" d="M24 6.5 C27.8 5.4 31.4 7.5 32.8 11.4" stroke="var(--radar-accent, #60A5FA)" strokeWidth="2.4" strokeLinecap="round" />
      <path className="mascot-arc arc-outer" d="M23.2 2.8 C29.4 1.2 35.2 4.6 37 10.6" stroke="var(--radar-accent-soft, #93C5FD)" strokeWidth="2.4" strokeLinecap="round" />
    </svg>
  );
}

function LinuxWindowIcon({ kind }: { kind: "minimize" | "maximize" | "restore" | "close" }) {
  if (kind === "minimize") {
    return (
      <svg width="14" height="14" viewBox="0 0 16 16" fill="none" aria-hidden="true">
        <path d="M4 10.25h8" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
      </svg>
    );
  }
  if (kind === "maximize") {
    return (
      <svg width="14" height="14" viewBox="0 0 16 16" fill="none" aria-hidden="true">
        <rect x="4" y="4" width="8" height="8" rx="1.2" stroke="currentColor" strokeWidth="1.45" />
      </svg>
    );
  }
  if (kind === "restore") {
    return (
      <svg width="14" height="14" viewBox="0 0 16 16" fill="none" aria-hidden="true">
        <path d="M6 5.25V4.5c0-.69.56-1.25 1.25-1.25h4.25c.69 0 1.25.56 1.25 1.25v4.25c0 .69-.56 1.25-1.25 1.25h-.75" stroke="currentColor" strokeWidth="1.35" strokeLinecap="round" />
        <rect x="3.5" y="5.75" width="6.75" height="6.75" rx="1.1" stroke="currentColor" strokeWidth="1.35" />
      </svg>
    );
  }
  return (
    <svg width="14" height="14" viewBox="0 0 16 16" fill="none" aria-hidden="true">
      <path d="M4.75 4.75 11.25 11.25M11.25 4.75 4.75 11.25" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
    </svg>
  );
}

function Metric({ sparkId, icon: Icon, label, value, note, tone, spark = [] }: { sparkId: string; icon: typeof Activity; label: string; value: string; note: string; tone: string; spark?: number[] }) {
  return (
    <article className={`metric-card tone-${tone}`}>
      <div className="metric-top"><Icon size={15} strokeWidth={1.8} /><span>{label}</span></div>
      <div className="metric-body">
        <div className="metric-value"><AnimatedValue value={value} /></div>
        <MetricSparkline values={spark} id={sparkId} />
      </div>
      <div className="metric-note">{note}</div>
    </article>
  );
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

function Splash({ leaving, t }: { leaving: boolean; t: Translations }) {
  return <div className={`splash-screen ${leaving ? "leaving" : ""}`}><div className="splash-art" /><div className="splash-content"><div className="mascot-radar-badge splash-badge" aria-hidden="true"><span className="radar-ring ring-1" /><span className="radar-ring ring-2" /><BeaconMascot className="badge-mascot" live /></div><strong>BEACON</strong><span>{t.splash.starting}</span><div className="splash-loader"><i /></div></div></div>;
}

function PanelHeading({ title, meta, icon: Icon }: { title: string; meta: string; icon: typeof Activity }) {
  return <div className="panel-heading"><div><Icon size={15} /><strong>{title}</strong></div><span>{meta}</span></div>;
}

function ActivityChart({ values, t }: { values: number[]; t: Translations }) {
  const max = Math.max(1, ...values);
  const coords = values.map((value, index) => ({
    x: (index / Math.max(1, values.length - 1)) * 100,
    y: 93 - (value / max) * 80,
  }));
  const linePath = smoothSvgPath(coords);
  const areaPath = coords.length > 1 ? `${linePath} L 100 93 L 0 93 Z` : "";
  return <div className="chart-wrap"><div className="chart-y"><span>{max}</span><span>{Math.round(max / 2)}</span><span>0</span></div><svg className="activity-chart" viewBox="0 0 100 100" preserveAspectRatio="none"><defs><linearGradient id="activity-fill" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stopColor="var(--chart-fill, #2DF5A4)" stopOpacity=".28" /><stop offset="1" stopColor="var(--chart-fill, #2DF5A4)" stopOpacity="0" /></linearGradient></defs>{[13, 53, 93].map((y) => <line key={y} x1="0" x2="100" y1={y} y2={y} className="chart-grid" />)}{coords.length > 1 && <><path d={areaPath} fill="url(#activity-fill)" /><path d={linePath} className="chart-line" /></>}</svg><div className="chart-x"><span>{t.overview.chartMinus60s}</span><span>{t.overview.chartMinus30s}</span><span>{t.overview.chartNow}</span></div></div>;
}

function SignalBar({ label, signal, value, total }: { label: string; signal: string; value: number; total: number }) {
  return <div className={`signal-row signal-${signal.toLowerCase().replace("-", "")}`}><div><span className="signal-label"><i />{label}</span><b>{value}</b></div><div className="bar-track"><span style={{ width: `${total ? (value / total) * 100 : 0}%` }} /></div></div>;
}

function ConnectionSection({ rows, selectedKey, setSelectedKey, filter, setFilter, toggleTrust, t, language }: {
  rows: Connection[]; selectedKey: string | null; setSelectedKey: (key: string) => void;
  filter: Filter; setFilter: (filter: Filter) => void;
  toggleTrust: (process: string) => Promise<void>;
  t: Translations;
  language: Language;
}) {
  const pillsRef = useRef<HTMLDivElement | null>(null);
  const [slider, setSlider] = useState<{ left: number; top: number; width: number; height: number; visible: boolean }>({
    left: 0, top: 0, width: 0, height: 0, visible: false,
  });

  const updateSlider = useCallback(() => {
    const container = pillsRef.current;
    if (!container) return;
    const activeBtn = container.querySelector<HTMLButtonElement>("button.selected");
    if (!activeBtn) {
      setSlider((prev) => (prev.visible ? { ...prev, visible: false } : prev));
      return;
    }
    setSlider({
      left: activeBtn.offsetLeft,
      top: activeBtn.offsetTop,
      width: activeBtn.offsetWidth,
      height: activeBtn.offsetHeight,
      visible: true,
    });
  }, []);

  useLayoutEffect(() => {
    updateSlider();
  }, [filter, language, updateSlider]);

  useEffect(() => {
    const container = pillsRef.current;
    if (!container) return;
    const ro = new ResizeObserver(updateSlider);
    ro.observe(container);
    return () => ro.disconnect();
  }, [updateSlider]);

  return <section className="connections-panel"><div className="connection-toolbar"><div className="toolbar-title"><Layers size={18} strokeWidth={1.8} /><h2>{t.table.title}</h2></div><div className="filter-pills" ref={pillsRef}><span className={`filter-pill-slider ${slider.visible ? "ready" : ""}`} aria-hidden="true" style={{ width: `${slider.width}px`, height: `${slider.height}px`, transform: `translate3d(${slider.left}px, ${slider.top}px, 0)` }} />{filters.map((item) => <button key={item} type="button" className={filter === item ? "selected" : ""} onClick={() => setFilter(item)}>{t.filters[item]}</button>)}</div></div>
    <div className="table-scroll"><table className="connection-table"><thead><tr><th>{t.table.colProcess}</th><th>{t.table.colPid}</th><th>{t.table.colRemoteTarget}</th><th>{t.table.colSockets}</th><th>{t.table.colState}</th><th>{t.table.colSignal}</th><th>{t.table.colPolicy}</th></tr></thead><tbody key={filter} className="table-body-animated">{rows.map((row) => <tr key={keyOf(row)} className={`${selectedKey === keyOf(row) ? "selected-row" : ""} ${row.is_new ? "row-new" : ""}`} onClick={() => setSelectedKey(keyOf(row))}><td><div className="process-cell" title={row.process}><span className="process-dot" /><span className="process-name">{row.process}</span></div></td><td className="mono muted-cell">{row.pid}</td><td className="endpoint-cell">{row.remote_ip}<span>:{row.remote_port}</span></td><td className="mono">×{row.count}</td><td><span className="state-label">{row.status}</span></td><td><SignalBadge signal={row.signal} language={language} compact /></td><td><button className={`trust-chip ${row.trusted ? "trusted" : ""}`} onClick={(event) => { event.stopPropagation(); void toggleTrust(row.process); }}>{translatePolicy(row.policy, language)}</button></td></tr>)}</tbody></table>{rows.length === 0 && <div className="table-empty"><div><Search size={18} /></div><span>{t.table.noMatchesBadge}</span><strong>{t.table.noMatchesTitle}</strong><p>{t.table.noMatchesBody}</p></div>}</div>
  </section>;
}

function SignalBadge({ signal, language, compact = false }: { signal: string; language: Language; compact?: boolean }) {
  const Icon = signal === "LOCKED" ? ShieldCheck : signal === "UNKNOWN" ? ShieldAlert : signal === "PORT-DRIFT" ? AlertTriangle : Clock3;
  return <span className={`signal-badge signal-${signal.toLowerCase().replace("-", "")} ${compact ? "compact" : ""}`}><Icon size={compact ? 12 : 14} />{translateSignal(signal, language)}</span>;
}

function Detail({ label, value }: { label: string; value: string }) {
  return <div className="detail-row"><span>{label}</span><b>{value}</b></div>;
}

function HistoryPage({ rows, t, language }: { rows: HistoryRow[]; t: Translations; language: Language }) {
  return <section className="page-panel"><PanelHeading title={t.history.title} meta={t.history.recordsCount(rows.length)} icon={Database} /><div className="table-scroll"><table className="connection-table"><thead><tr><th>{t.history.colProcess}</th><th>{t.history.colRemoteTarget}</th><th>{t.history.colSignal}</th><th>{t.history.colObservations}</th><th>{t.history.colFirstSeen}</th><th>{t.history.colLastSeen}</th></tr></thead><tbody>{rows.map((row, index) => <tr key={`${row.process}-${row.remote_ip}-${row.remote_port}-${index}`}><td>{row.process}</td><td className="endpoint-cell">{row.remote_ip}:{row.remote_port}</td><td><SignalBadge signal={row.signal} language={language} compact /></td><td>{row.hits}</td><td className="muted-cell">{row.first_seen}</td><td className="muted-cell">{row.last_seen}</td></tr>)}</tbody></table>{rows.length === 0 && <div className="table-empty"><span>{t.history.emptyBadge}</span><strong>{t.history.emptyTitle}</strong><p>{t.history.emptyBody}</p></div>}</div></section>;
}

function TrustPage({ processes, onRemove, t }: { processes: string[]; onRemove: (process: string) => void; t: Translations }) {
  return <section className="page-panel"><PanelHeading title={t.trustPage.title} meta={t.trustPage.processesCount(processes.length)} icon={ShieldCheck} /><p className="page-description">{t.trustPage.description}</p>{processes.length ? <div className="ledger-list">{processes.map((process) => <div className="ledger-row" key={process}><ShieldCheck size={16} /><span>{process}</span><button className="button-secondary" onClick={() => onRemove(process)}>{t.trustPage.removeTrust}</button></div>)}</div> : <div className="table-empty"><span>{t.trustPage.emptyBadge}</span><strong>{t.trustPage.emptyTitle}</strong><p>{t.trustPage.emptyBody}</p></div>}</section>;
}

function SettingsPage({
  language,
  onChangeLanguage,
  fullscreen,
  onToggleFullscreen,
  winterMode,
  onToggleWinter,
  updatePhase,
  updateError,
  pendingVersion,
  onCheckUpdates,
  onInstallUpdate,
  t,
}: {
  language: Language;
  onChangeLanguage: (lang: Language) => void;
  fullscreen: boolean;
  onToggleFullscreen: () => void;
  winterMode: boolean;
  onToggleWinter: () => void;
  updatePhase: "idle" | "checking" | "uptodate" | "available" | "downloading" | "error";
  updateError: string | null;
  pendingVersion: string | null;
  onCheckUpdates: () => void;
  onInstallUpdate: () => void;
  t: Translations;
}) {
  const [langMenuOpen, setLangMenuOpen] = useState(false);
  const pickerRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    if (!langMenuOpen) return;
    const handlePointerDown = (event: MouseEvent) => {
      if (pickerRef.current && !pickerRef.current.contains(event.target as Node)) {
        setLangMenuOpen(false);
      }
    };
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.stopPropagation();
        setLangMenuOpen(false);
      }
    };
    document.addEventListener("mousedown", handlePointerDown);
    window.addEventListener("keydown", handleKeyDown, true);
    return () => {
      document.removeEventListener("mousedown", handlePointerDown);
      window.removeEventListener("keydown", handleKeyDown, true);
    };
  }, [langMenuOpen]);

  const statusText =
    updatePhase === "checking"
      ? t.settings.checking
      : updatePhase === "uptodate"
        ? t.settings.upToDate
        : updatePhase === "available" && pendingVersion
          ? t.settings.readyToInstall(pendingVersion)
          : updatePhase === "downloading"
            ? t.settings.downloading
            : updatePhase === "error"
              ? (updateError ? t.settings.checkErrorWithReason(updateError) : t.settings.checkErrorGeneric)
              : t.settings.currentVersion;

  return (
    <section className="page-panel settings-page">
      <PanelHeading title={t.settings.title} meta={t.settings.meta} icon={Settings} />
      <div className="setting-row">
        <div>
          <strong><Languages size={14} className="inline-icon" /> {t.settings.languageTitle}</strong>
          <span>{t.settings.languageDesc}</span>
        </div>
        <div className="language-picker" ref={pickerRef}>
          <button
            type="button"
            className={`language-trigger ${langMenuOpen ? "open" : ""}`}
            aria-haspopup="listbox"
            aria-expanded={langMenuOpen}
            onClick={() => setLangMenuOpen((open) => !open)}
          >
            <span>{LANGUAGE_OPTIONS.find((option) => option.id === language)?.label ?? "English"}</span>
            <ChevronDown size={14} className="language-chevron" />
          </button>
          {langMenuOpen && (
            <div className="language-popover" role="listbox" aria-label={t.settings.languageTitle}>
              {LANGUAGE_OPTIONS.map((option) => (
                <button
                  key={option.id}
                  type="button"
                  role="option"
                  aria-selected={language === option.id}
                  className={`language-option ${language === option.id ? "selected" : ""}`}
                  onClick={() => {
                    onChangeLanguage(option.id);
                    setLangMenuOpen(false);
                  }}
                >
                  <span className="language-option-copy">
                    <span>{option.label}</span>
                    <small>{option.code}</small>
                  </span>
                  {language === option.id && <Check size={14} />}
                </button>
              ))}
            </div>
          )}
        </div>
      </div>
      <div className="setting-row">
        <div>
          <strong><Maximize size={14} className="inline-icon" /> {t.settings.fullscreenTitle}</strong>
          <span>{t.settings.fullscreenDesc(fullscreenShortcut)}</span>
        </div>
        <SegmentedSwitch
          checked={fullscreen}
          offLabel={t.settings.off}
          onLabel={t.settings.on}
          label={t.settings.fullscreenTitle}
          onToggle={onToggleFullscreen}
        />
      </div>
      <div className="setting-row">
        <div>
          <strong><Download size={14} className="inline-icon" /> {t.settings.updatesTitle}</strong>
          <span>{statusText}</span>
        </div>
        {pendingVersion ? (
          <button
            type="button"
            className="button-primary"
            disabled={updatePhase === "downloading"}
            onClick={onInstallUpdate}
          >
            {t.banners.updateAndRestart}
          </button>
        ) : (
          <button
            type="button"
            className="button-secondary"
            disabled={updatePhase === "checking"}
            onClick={onCheckUpdates}
          >
            <RefreshCw size={13} className={updatePhase === "checking" ? "spin" : ""} />
            {updatePhase === "checking" ? t.settings.checkingBtn : t.settings.checkNow}
          </button>
        )}
      </div>
      <div className="setting-row">
        <div>
          <strong><Snowflake size={14} className="inline-icon" /> {t.settings.winterTitle}</strong>
          <span>{t.settings.winterDesc}</span>
        </div>
        <SegmentedSwitch
          checked={winterMode}
          offLabel={t.settings.off}
          onLabel={t.settings.on}
          label={t.settings.winterTitle}
          onToggle={onToggleWinter}
        />
      </div>
      <div className="setting-row"><div><strong>{t.settings.scannerEngineTitle}</strong><span>{t.settings.scannerEngineDesc}</span></div><b>RUST</b></div>
      <div className="setting-row"><div><strong>{t.settings.historyStorageTitle}</strong><span>{t.settings.historyStorageDesc}</span></div><b>SQLITE</b></div>
      <div className="setting-row"><div><strong>{t.settings.networkPrivacyTitle}</strong><span>{t.settings.networkPrivacyDesc}</span></div><b>{t.settings.localOnlyBadge}</b></div>
    </section>
  );
}

function SegmentedSwitch({
  checked,
  offLabel,
  onLabel,
  label,
  onToggle,
}: {
  checked: boolean;
  offLabel: string;
  onLabel: string;
  label: string;
  onToggle: () => void;
}) {
  return (
    <div
      className={`segmented-control ${checked ? "is-on" : ""}`}
      role="switch"
      aria-checked={checked}
      aria-label={label}
      tabIndex={0}
      onKeyDown={(event) => {
        if (event.key === " " || event.key === "Enter") {
          event.preventDefault();
          onToggle();
        }
      }}
    >
      <span className="segmented-thumb" aria-hidden="true" />
      <button
        type="button"
        tabIndex={-1}
        className={!checked ? "active" : ""}
        onClick={() => { if (checked) onToggle(); }}
      >
        {offLabel}
      </button>
      <button
        type="button"
        tabIndex={-1}
        className={checked ? "active" : ""}
        onClick={() => { if (!checked) onToggle(); }}
      >
        {onLabel}
      </button>
    </div>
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
