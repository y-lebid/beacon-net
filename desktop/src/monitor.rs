use chrono::Utc;
use std::{
    collections::{HashMap, HashSet},
    fs,
    net::IpAddr,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc::{self, Receiver, Sender, TryRecvError},
    },
    thread,
    time::{Duration, Instant, SystemTime},
};

use _native_rust::scan_tcp_sockets;
use rusqlite::{Connection, params};
use serde::Serialize;

const DNS_SUCCESS_TTL: Duration = Duration::from_secs(3600);
const DNS_FAILURE_TTL: Duration = Duration::from_secs(300);
const MAX_PENDING_DNS_LOOKUPS: usize = 256;
const MAX_DNS_CACHE_ENTRIES: usize = 4096;
const MAX_DNS_WORKERS: usize = 4;

const PROVIDER_DOMAINS: &[(&str, &[&str])] = &[
    (
        "Google",
        &[
            "1e100.net",
            "google.com",
            "googleusercontent.com",
            "googleapis.com",
            "googlevideo.com",
            "gvt1.com",
        ],
    ),
    (
        "Cloudflare",
        &[
            "cloudflare.com",
            "cloudflare-dns.com",
            "cloudflare.net",
            "one.one.one.one",
        ],
    ),
    (
        "Discord",
        &[
            "discord.com",
            "discord.gg",
            "discord.media",
            "discordapp.com",
            "discordapp.net",
            "discordapp.io",
            "discordcdn.com",
        ],
    ),
    (
        "Microsoft",
        &[
            "microsoft.com",
            "microsoftonline.com",
            "microsoftonline-p.com",
            "windows.net",
            "azure.com",
            "azure.net",
            "azureedge.net",
            "office.com",
            "office365.com",
            "outlook.com",
            "live.com",
            "msedge.net",
            "msftconnecttest.com",
            "msftncsi.com",
        ],
    ),
    (
        "Amazon AWS",
        &[
            "amazonaws.com",
            "cloudfront.net",
            "aws.amazon.com",
            "amazon.com",
        ],
    ),
    (
        "GitHub",
        &[
            "github.com",
            "githubusercontent.com",
            "githubassets.com",
            "github.io",
        ],
    ),
    ("Fastly", &["fastly.net", "fastlylb.net", "fastly.com"]),
    (
        "Akamai",
        &[
            "akamai.net",
            "akamaiedge.net",
            "akamaitechnologies.com",
            "edgekey.net",
            "edgesuite.net",
        ],
    ),
    (
        "Apple",
        &[
            "apple.com",
            "icloud.com",
            "mzstatic.com",
            "aaplimg.com",
            "apple-dns.net",
        ],
    ),
    (
        "Meta",
        &[
            "facebook.com",
            "fbcdn.net",
            "instagram.com",
            "cdninstagram.com",
            "whatsapp.net",
            "whatsapp.com",
            "meta.com",
        ],
    ),
    (
        "Steam",
        &[
            "steampowered.com",
            "steamcommunity.com",
            "steamcontent.com",
            "steamserver.net",
            "steamstatic.com",
            "valvesoftware.com",
        ],
    ),
    ("Telegram", &["telegram.org", "t.me", "tdesktop.com", "telegra.ph"]),
    ("DigitalOcean", &["digitalocean.com", "digitaloceanspaces.com"]),
    ("Hetzner", &["hetzner.com", "hetzner.de", "your-server.de"]),
    ("Oracle Cloud", &["oraclecloud.com", "oracle.com"]),
    ("Twitch", &["twitch.tv", "ttvnw.net", "jtvnw.net"]),
];

fn detect_provider(hostname: &str) -> Option<String> {
    let host = hostname.trim_end_matches('.').to_ascii_lowercase();
    for (provider, domains) in PROVIDER_DOMAINS {
        for domain in *domains {
            if host == *domain
                || (host.len() > domain.len()
                    && host.ends_with(domain)
                    && host.as_bytes()[host.len() - domain.len() - 1] == b'.')
            {
                return Some((*provider).to_owned());
            }
        }
    }
    None
}

struct DnsCacheState {
    entries: HashMap<String, (String, Instant)>,
    pending: HashSet<String>,
}

struct ReverseDnsResolver {
    state: Arc<Mutex<DnsCacheState>>,
    active_workers: Arc<AtomicUsize>,
}

impl ReverseDnsResolver {
    fn new() -> Self {
        Self {
            state: Arc::new(Mutex::new(DnsCacheState {
                entries: HashMap::with_capacity(256),
                pending: HashSet::with_capacity(64),
            })),
            active_workers: Arc::new(AtomicUsize::new(0)),
        }
    }

    fn resolve_or_enqueue(&self, ip: &str) -> String {
        let now = Instant::now();
        let should_spawn = {
            let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if let Some((host, expiry)) = guard.entries.get(ip) {
                if *expiry > now {
                    return host.clone();
                }
            }
            guard.entries.remove(ip);
            if !guard.pending.contains(ip)
                && guard.pending.len() < MAX_PENDING_DNS_LOOKUPS
                && self.active_workers.load(Ordering::Relaxed) < MAX_DNS_WORKERS
            {
                guard.pending.insert(ip.to_owned());
                true
            } else {
                false
            }
        };

        if should_spawn {
            let ip_owned = ip.to_owned();
            let state = Arc::clone(&self.state);
            let workers = Arc::clone(&self.active_workers);
            workers.fetch_add(1, Ordering::Relaxed);
            thread::spawn(move || {
                let (resolved, ttl) = match ip_owned
                    .parse::<IpAddr>()
                    .ok()
                    .and_then(|addr| dns_lookup::lookup_addr(&addr).ok())
                {
                    Some(host) => {
                        let cleaned = host.trim_end_matches('.').to_owned();
                        if cleaned.is_empty() {
                            (ip_owned.clone(), DNS_FAILURE_TTL)
                        } else {
                            (cleaned, DNS_SUCCESS_TTL)
                        }
                    }
                    None => (ip_owned.clone(), DNS_FAILURE_TTL),
                };

                {
                    let mut guard = state.lock().unwrap_or_else(|e| e.into_inner());
                    if guard.entries.len() >= MAX_DNS_CACHE_ENTRIES {
                        if let Some(first_key) = guard.entries.keys().next().cloned() {
                            guard.entries.remove(&first_key);
                        }
                    }
                    guard.entries.insert(ip_owned.clone(), (resolved, Instant::now() + ttl));
                    guard.pending.remove(&ip_owned);
                }
                workers.fetch_sub(1, Ordering::Relaxed);
            });
        }

        ip.to_owned()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ConnectionRow {
    pub protocol: &'static str,
    pub pid: u32,
    pub process: String,
    pub exe_path: String,
    pub local_port: u16,
    pub remote_ip: String,
    pub hostname: String,
    pub provider: Option<String>,
    pub remote_port: u16,
    pub status: String,
    pub signal: &'static str,
    pub signal_reason: &'static str,
    pub policy: &'static str,
    pub trusted: bool,
    pub count: usize,
    pub is_new: bool,
    pub first_seen: String,
    pub last_seen: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct SnapshotDiff {
    pub added: Vec<(u32, u16, String, u16)>,
    pub removed: Vec<(u32, u16, String, u16)>,
    pub changed: Vec<(u32, u16, String, u16)>,
}

impl ConnectionRow {
    pub fn stable_key(&self) -> (u32, u16, String, u16) {
        (
            self.pid,
            self.local_port,
            self.remote_ip.clone(),
            self.remote_port,
        )
    }
}

pub struct MonitorStore {
    db: Connection,
    trusted: HashSet<String>,
    whitelist_stamp: Option<(SystemTime, u64)>,
    baseline_first_seen: HashMap<(String, String, u16), String>,
    connections: Vec<ConnectionRow>,
    pub last_diff: SnapshotDiff,
    history: Vec<HistoryRow>,
    activity: Vec<usize>,
    last_scan: Instant,
    pub error: Option<String>,
    pub scan_ms: f32,
    scanner_online: bool,
    monitoring: bool,
    scan_tx: Sender<(Vec<_native_rust::RawSocketRecord>, f32)>,
    scan_rx: Receiver<(Vec<_native_rust::RawSocketRecord>, f32)>,
    scan_inflight: bool,
    config_dir: PathBuf,
    dns: ReverseDnsResolver,
}

#[derive(Clone, Serialize)]
pub struct HistoryRow {
    pub process: String,
    pub remote_ip: String,
    pub hostname: String,
    pub provider: Option<String>,
    pub remote_port: u16,
    pub signal: String,
    pub hits: i64,
    pub first_seen: String,
    pub last_seen: String,
}

#[derive(Clone, Serialize)]
pub struct MonitorSnapshot {
    pub connections: Vec<ConnectionRow>,
    pub activity: Vec<usize>,
    pub scan_ms: f32,
    pub scanner_online: bool,
    pub monitoring: bool,
    pub error: Option<String>,
    pub diff: SnapshotDiff,
}

fn migrate_connection_history(conn: &mut Connection) -> rusqlite::Result<()> {
    let cols: Vec<String> = {
        let mut stmt = conn.prepare("PRAGMA table_info(connection_history)")?;
        stmt.query_map([], |row| row.get(1))?
            .collect::<Result<_, _>>()?
    };

    if cols.iter().any(|c| c == "signal_level") {
        return Ok(());
    }

    let tx = conn.transaction()?;
    if cols.iter().any(|c| c == "roast_level") {
        tx.execute_batch(
            "ALTER TABLE connection_history RENAME COLUMN roast_level TO signal_level;
             UPDATE connection_history SET signal_level = CASE signal_level
                 WHEN 'BURNT'    THEN 'UNKNOWN'
                 WHEN 'CRISPY'   THEN 'PORT-DRIFT'
                 WHEN 'SIZZLING' THEN 'LOCKED'
                 WHEN 'RAW'      THEN 'STANDBY'
                 ELSE signal_level
             END;",
        )?;
    } else {
        tx.execute(
            "ALTER TABLE connection_history ADD COLUMN signal_level TEXT NOT NULL DEFAULT 'UNKNOWN'",
            [],
        )?;
    }
    tx.commit()
}

fn file_stamp(path: &PathBuf) -> Option<(SystemTime, u64)> {
    let meta = fs::metadata(path).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

impl MonitorStore {
    pub fn open() -> Result<Self, String> {
        let root = dirs::home_dir()
            .ok_or("Could not find the user home directory")?
            .join(".beacon");
        fs::create_dir_all(&root).map_err(|e| format!("Cannot create {}: {e}", root.display()))?;
        let mut db = Connection::open(root.join("history.db")).map_err(|e| e.to_string())?;
        db.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE IF NOT EXISTS connection_history (id INTEGER PRIMARY KEY AUTOINCREMENT, process TEXT NOT NULL, remote_ip TEXT NOT NULL, hostname TEXT NOT NULL, remote_port INTEGER NOT NULL, signal_level TEXT NOT NULL, first_seen TEXT NOT NULL, last_seen TEXT NOT NULL, hit_count INTEGER NOT NULL DEFAULT 1, UNIQUE(process, remote_ip, remote_port)); CREATE INDEX IF NOT EXISTS idx_history_last_seen ON connection_history(last_seen DESC);").map_err(|e| e.to_string())?;
        migrate_connection_history(&mut db).map_err(|e| e.to_string())?;
        let whitelist_path = root.join("whitelist.json");
        let trusted = read_trusted(&whitelist_path);
        let whitelist_stamp = file_stamp(&whitelist_path);
        let (scan_tx, scan_rx) = mpsc::channel();
        let mut store = Self {
            db,
            trusted,
            whitelist_stamp,
            baseline_first_seen: HashMap::new(),
            connections: Vec::new(),
            last_diff: SnapshotDiff::default(),
            history: Vec::new(),
            activity: vec![0; 60],
            last_scan: Instant::now() - Duration::from_secs(2),
            error: None,
            scan_ms: 0.0,
            scanner_online: false,
            monitoring: true,
            scan_tx,
            scan_rx,
            scan_inflight: false,
            config_dir: root,
            dns: ReverseDnsResolver::new(),
        };
        store.load_baseline()?;
        store.load_history()?;
        Ok(store)
    }

    fn sync_trusted_from_disk(&mut self) {
        let path = self.config_dir.join("whitelist.json");
        let stamp = file_stamp(&path);
        if stamp != self.whitelist_stamp {
            self.trusted = read_trusted(&path);
            self.whitelist_stamp = stamp;
            self.reclassify_current();
        }
    }

    fn reclassify_current(&mut self) {
        let trusted_set = &self.trusted;
        for row in &mut self.connections {
            let trusted = trust_lookup_candidates(&row.process)
                .iter()
                .any(|c| trusted_set.contains(c));
            let (signal, signal_reason) = classify_signal(&row.status, row.remote_port, trusted);
            row.trusted = trusted;
            row.signal = signal;
            row.signal_reason = signal_reason;
            row.policy = if trusted { "TRUST" } else { "REVIEW" };
        }
    }

    pub fn tick(&mut self) {
        self.sync_trusted_from_disk();

        match self.scan_rx.try_recv() {
            Ok((sockets, scan_ms)) => {
                self.scan_inflight = false;
                self.apply_scan(sockets, scan_ms);
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                self.error = Some("Scanner worker stopped unexpectedly".to_owned());
                self.scanner_online = false;
                self.scan_inflight = false;
            }
        }

        if !self.monitoring
            || self.scan_inflight
            || self.last_scan.elapsed() < Duration::from_millis(500)
        {
            return;
        }
        self.last_scan = Instant::now();
        self.scan_inflight = true;
        let sender = self.scan_tx.clone();
        thread::spawn(move || {
            let started = Instant::now();
            let sockets = scan_tcp_sockets();
            let elapsed = started.elapsed().as_secs_f32() * 1000.0;
            let _ = sender.send((sockets, elapsed));
        });
    }

    pub fn snapshot(&mut self) -> MonitorSnapshot {
        self.tick();
        MonitorSnapshot {
            connections: self.connections.clone(),
            activity: self.activity.clone(),
            scan_ms: self.scan_ms,
            scanner_online: self.scanner_online,
            monitoring: self.monitoring,
            error: self.error.clone(),
            diff: self.last_diff.clone(),
        }
    }

    fn apply_scan(&mut self, sockets: Vec<_native_rust::RawSocketRecord>, scan_ms: f32) {
        let now = Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let previous: HashMap<_, _> = self
            .connections
            .iter()
            .map(|row| (row.stable_key(), row.clone()))
            .collect();
        let mut grouped = std::collections::BTreeMap::new();
        for socket in sockets {
            if socket.status == "TIME_WAIT"
                || socket
                    .remote_ip
                    .parse::<IpAddr>()
                    .map(is_non_public)
                    .unwrap_or(true)
            {
                continue;
            }
            let trusted = self.is_trusted(&socket.process);
            let (signal, signal_reason) =
                classify_signal(socket.status, socket.remote_port, trusted);
            let key = (
                socket.pid,
                socket.process.clone(),
                socket.exe_path.clone(),
                socket.remote_ip.clone(),
                socket.remote_port,
                socket.status.to_owned(),
                signal,
                signal_reason,
                trusted,
            );
            let entry = grouped.entry(key).or_insert((0usize, socket.local_port));
            entry.0 += 1;
            entry.1 = entry.1.min(socket.local_port);
        }

        let mut seen_this_scan: HashSet<(String, String, u16)> = HashSet::new();
        self.connections = grouped
            .into_iter()
            .map(
                |(
                    (
                        pid,
                        process,
                        exe_path,
                        remote_ip,
                        remote_port,
                        status,
                        signal,
                        signal_reason,
                        trusted,
                    ),
                    (count, local_port),
                )| {
                    let pair = (process.to_lowercase(), remote_ip.clone(), remote_port);
                    let is_new = !self.baseline_first_seen.contains_key(&pair)
                        && !seen_this_scan.contains(&pair);
                    seen_this_scan.insert(pair.clone());
                    let first_seen = self
                        .baseline_first_seen
                        .get(&pair)
                        .cloned()
                        .unwrap_or_else(|| now.clone());
                    let hostname = self.dns.resolve_or_enqueue(&remote_ip);
                    let provider = detect_provider(&hostname);
                    ConnectionRow {
                        protocol: "TCP",
                        pid,
                        process,
                        exe_path,
                        local_port,
                        remote_ip,
                        hostname,
                        provider,
                        remote_port,
                        status,
                        signal,
                        signal_reason,
                        policy: if trusted { "TRUST" } else { "REVIEW" },
                        trusted,
                        count,
                        is_new,
                        first_seen,
                        last_seen: now.clone(),
                    }
                },
            )
            .collect();
        self.connections.sort_by(|left, right| {
            left.process
                .to_lowercase()
                .cmp(&right.process.to_lowercase())
                .then_with(|| left.remote_ip.cmp(&right.remote_ip))
                .then_with(|| left.remote_port.cmp(&right.remote_port))
        });
        let current: HashMap<_, _> = self
            .connections
            .iter()
            .map(|row| (row.stable_key(), row))
            .collect();
        self.last_diff = SnapshotDiff {
            added: current
                .keys()
                .filter(|key| !previous.contains_key(*key))
                .cloned()
                .collect(),
            removed: previous
                .keys()
                .filter(|key| !current.contains_key(*key))
                .cloned()
                .collect(),
            changed: current
                .iter()
                .filter_map(|(key, row)| {
                    previous
                        .get(key)
                        .filter(|old| {
                            old.status != row.status
                                || old.signal != row.signal
                                || old.trusted != row.trusted
                                || old.count != row.count
                                || old.exe_path != row.exe_path
                                || old.hostname != row.hostname
                        })
                        .map(|_| key.clone())
                })
                .collect(),
        };
        let active = self.connections.iter().map(|row| row.count).sum();
        self.activity.rotate_left(1);
        *self.activity.last_mut().unwrap() = active;
        self.scanner_online = true;
        if let Err(error) = self.record_history(&now) {
            self.error = Some(error);
        } else {
            for pair in seen_this_scan {
                self.baseline_first_seen
                    .entry(pair)
                    .or_insert_with(|| now.clone());
            }
            self.error = None;
        }
        self.scan_ms = scan_ms;
    }

    fn load_baseline(&mut self) -> Result<(), String> {
        let mut stmt = self
            .db
            .prepare("SELECT process, remote_ip, remote_port, first_seen FROM connection_history")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |r| {
                let proc_name: String = r.get(0)?;
                let ip: String = r.get(1)?;
                let port: u16 = r.get(2)?;
                let first: String = r.get(3)?;
                Ok(((proc_name.to_lowercase(), ip, port), first))
            })
            .map_err(|e| e.to_string())?;
        self.baseline_first_seen = rows.filter_map(Result::ok).collect();
        Ok(())
    }

    fn record_history(&mut self, now: &str) -> Result<(), String> {
        let tx = self.db.transaction().map_err(|e| e.to_string())?;
        for row in &self.connections {
            tx.execute(
                "INSERT INTO connection_history(process,remote_ip,hostname,remote_port,signal_level,first_seen,last_seen,hit_count)
                 VALUES (?1,?2,?3,?4,?5,?6,?6,?7)
                 ON CONFLICT(process,remote_ip,remote_port) DO UPDATE SET
                   hostname = CASE WHEN excluded.hostname != excluded.remote_ip THEN excluded.hostname ELSE connection_history.hostname END,
                   signal_level = excluded.signal_level,
                   last_seen = excluded.last_seen,
                   hit_count = connection_history.hit_count + excluded.hit_count",
                params![
                    row.process.to_lowercase(),
                    row.remote_ip,
                    row.hostname,
                    row.remote_port,
                    row.signal,
                    now,
                    row.count as i64
                ],
            )
            .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())?;
        self.load_history()
    }

    fn load_history(&mut self) -> Result<(), String> {
        let mut statement = self
            .db
            .prepare("SELECT process,remote_ip,hostname,remote_port,signal_level,first_seen,last_seen,hit_count FROM connection_history ORDER BY last_seen DESC LIMIT 500")
            .map_err(|e| e.to_string())?;
        let rows = statement
            .query_map([], |r| {
                let remote_ip: String = r.get(1)?;
                let hostname: String = r.get::<_, String>(2).unwrap_or_else(|_| remote_ip.clone());
                let provider = detect_provider(&hostname);
                Ok(HistoryRow {
                    process: r.get(0)?,
                    remote_ip,
                    hostname,
                    provider,
                    remote_port: r.get(3)?,
                    signal: r.get(4)?,
                    first_seen: r.get(5)?,
                    last_seen: r.get(6)?,
                    hits: r.get(7)?,
                })
            })
            .map_err(|e| e.to_string())?;
        self.history = rows.filter_map(Result::ok).collect();
        Ok(())
    }

    pub fn toggle_trust(&mut self, process: &str) -> Result<bool, String> {
        self.sync_trusted_from_disk();
        let candidates = trust_lookup_candidates(process);
        let mut removed = false;
        for candidate in &candidates {
            if self.trusted.remove(candidate) {
                removed = true;
            }
        }
        let trusted = if removed {
            false
        } else {
            self.trusted.insert(process.trim().to_lowercase());
            true
        };
        let mut names: Vec<_> = self.trusted.iter().cloned().collect();
        names.sort();
        let path = self.config_dir.join("whitelist.json");
        fs::write(
            &path,
            serde_json::to_string_pretty(&names).map_err(|e| e.to_string())? + "\n",
        )
        .map_err(|error| format!("Cannot save trust ledger: {error}"))?;
        self.whitelist_stamp = file_stamp(&path);
        self.reclassify_current();
        Ok(trusted)
    }

    pub fn set_monitoring(&mut self, enabled: bool) {
        self.monitoring = enabled;
    }

    pub fn matched_trust_key(&self, process: &str) -> Option<String> {
        trust_lookup_candidates(process)
            .into_iter()
            .find(|candidate| self.trusted.contains(candidate))
    }

    pub fn is_trusted(&self, process: &str) -> bool {
        self.matched_trust_key(process).is_some()
    }

    pub fn trusted(&self) -> &HashSet<String> {
        &self.trusted
    }

    pub fn history(&self) -> &[HistoryRow] {
        &self.history
    }
}

fn classify_signal(status: &str, remote_port: u16, trusted: bool) -> (&'static str, &'static str) {
    if status != "ESTABLISHED" {
        ("STANDBY", "Connection is not established")
    } else if !trusted {
        ("UNKNOWN", "Process is not in the local trust ledger")
    } else if !matches!(remote_port, 80 | 443 | 53) {
        (
            "PORT-DRIFT",
            "Trusted process uses a non-standard remote port",
        )
    } else {
        ("LOCKED", "Trusted process uses a standard remote port")
    }
}

fn is_non_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_broadcast()
                || ip.is_unspecified()
                || ip.is_multicast()
                || ip.octets()[0] == 0
                || ip.octets()[0] >= 240
                || (ip.octets()[0] == 100 && (64..=127).contains(&ip.octets()[1]))
                || (ip.octets()[0] == 192 && ip.octets()[1] == 0 && ip.octets()[2] == 2)
                || (ip.octets()[0] == 198
                    && matches!(ip.octets()[1], 18 | 19 | 51)
                    && (ip.octets()[1] != 51 || ip.octets()[2] == 100))
                || (ip.octets()[0] == 203 && ip.octets()[1] == 0 && ip.octets()[2] == 113)
        }
        IpAddr::V6(ip) => {
            if let Some(v4) = ip.to_ipv4_mapped() {
                return is_non_public(IpAddr::V4(v4));
            }
            let segments = ip.segments();
            ip.is_loopback()
                || ip.is_unspecified()
                || ip.is_multicast()
                || (segments[0] & 0xfe00) == 0xfc00
                || (segments[0] & 0xffc0) == 0xfe80
                || (segments[0] == 0x2001 && segments[1] == 0x0db8)
        }
    }
}

fn trust_lookup_candidates(process: &str) -> Vec<String> {
    let lower = process.trim().to_lowercase();
    let mut candidates = Vec::new();
    let mut push_unique = |value: String| {
        if !value.is_empty() && !candidates.contains(&value) {
            candidates.push(value);
        }
    };

    push_unique(lower.clone());

    let mut base_names = vec![lower.clone()];
    if let Some((before_helper, _)) = lower.split_once(" helper") {
        let helper_base = before_helper.trim().to_owned();
        if !helper_base.is_empty() {
            push_unique(format!("{helper_base} helper"));
            push_unique(helper_base.clone());
            base_names.push(helper_base);
        }
    }

    for name in base_names {
        let alias = match name.as_str() {
            "google chrome" => Some("chrome"),
            "microsoft edge" => Some("msedge.exe"),
            "steam_osx" | "steamwebhelper" => Some("steam"),
            "visual studio code" => Some("code"),
            _ => None,
        };
        if let Some(target) = alias {
            push_unique(target.to_owned());
        }
    }

    candidates
}

fn default_trusted() -> &'static [&'static str] {
    #[cfg(target_os = "windows")]
    {
        &[
            "chrome.exe",
            "msedge.exe",
            "firefox.exe",
            "code.exe",
            "discord.exe",
            "telegram.exe",
            "steam.exe",
            "steamwebhelper.exe",
            "svchost.exe",
            "brave.exe",
            "cursor.exe",
            "slack.exe",
            "spotify.exe",
            "zoom.exe",
        ]
    }
    #[cfg(target_os = "macos")]
    {
        &[
            "google chrome",
            "microsoft edge",
            "safari",
            "com.apple.webkit.networking",
            "firefox",
            "brave browser",
            "arc",
            "code",
            "cursor",
            "discord",
            "telegram",
            "slack",
            "spotify",
            "zoom.us",
            "steam",
            "steam_osx",
            "steamwebhelper",
            "mdnsresponder",
            "nsurlsessiond",
            "trustd",
            "apsd",
            "cloudd",
        ]
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        &[
            "chrome",
            "chromium",
            "firefox",
            "brave",
            "code",
            "cursor",
            "discord",
            "telegram",
            "telegram-desktop",
            "slack",
            "spotify",
            "steam",
            "steamwebhelper",
            "systemd-resolved",
            "chronyd",
            "networkmanager",
        ]
    }
}

fn read_trusted(path: &PathBuf) -> HashSet<String> {
    let names = fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Vec<String>>(&text).ok())
        .unwrap_or_else(|| {
            default_trusted()
                .iter()
                .map(|name| (*name).to_owned())
                .collect()
        });
    names
        .into_iter()
        .map(|line| line.trim().to_lowercase())
        .filter(|line| !line.is_empty())
        .collect()
}
