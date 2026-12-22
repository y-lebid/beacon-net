use chrono::Utc;
use std::{
    collections::HashSet,
    fs,
    net::IpAddr,
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender, TryRecvError},
    thread,
    time::{Duration, Instant},
};

use _native_rust::scan_tcp_sockets;
use rusqlite::{Connection, params};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ConnectionRow {
    pub protocol: &'static str,
    pub pid: u32,
    pub process: String,
    pub exe_path: String,
    pub local_port: u16,
    pub remote_ip: String,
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
}

#[derive(Clone, Serialize)]
pub struct HistoryRow {
    pub process: String,
    pub remote_ip: String,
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

impl MonitorStore {
    pub fn open() -> Result<Self, String> {
        let root = dirs::home_dir()
            .ok_or("Could not find the user home directory")?
            .join(".beacon");
        fs::create_dir_all(&root).map_err(|e| format!("Cannot create {}: {e}", root.display()))?;
        let mut db = Connection::open(root.join("history.db")).map_err(|e| e.to_string())?;
        db.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE IF NOT EXISTS connection_history (id INTEGER PRIMARY KEY AUTOINCREMENT, process TEXT NOT NULL, remote_ip TEXT NOT NULL, hostname TEXT NOT NULL, remote_port INTEGER NOT NULL, signal_level TEXT NOT NULL, first_seen TEXT NOT NULL, last_seen TEXT NOT NULL, hit_count INTEGER NOT NULL DEFAULT 1, UNIQUE(process, remote_ip, remote_port)); CREATE INDEX IF NOT EXISTS idx_history_last_seen ON connection_history(last_seen DESC);").map_err(|e| e.to_string())?;
        migrate_connection_history(&mut db).map_err(|e| e.to_string())?;
        let trusted = read_trusted(&root.join("whitelist.json"));
        let (scan_tx, scan_rx) = mpsc::channel();
        let mut store = Self {
            db,
            trusted,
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
        };
        store.load_history()?;
        Ok(store)
    }

    pub fn tick(&mut self) {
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
        let previous: std::collections::HashMap<_, _> = self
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
            let (signal, signal_reason) = if socket.status != "ESTABLISHED" {
                ("STANDBY", "Connection is not established")
            } else if !self.trusted.contains(&socket.process.to_lowercase()) {
                ("UNKNOWN", "Process is not in the local trust ledger")
            } else if !matches!(socket.remote_port, 80 | 443 | 53) {
                (
                    "PORT-DRIFT",
                    "Trusted process uses a non-standard remote port",
                )
            } else {
                ("LOCKED", "Trusted process uses a standard remote port")
            };
            let trusted = self.trusted.contains(&socket.process.to_lowercase());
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
                    let is_new = !self.history.iter().any(|history| {
                        history.process.eq_ignore_ascii_case(&process)
                            && history.remote_ip == remote_ip
                            && history.remote_port == remote_port
                    });
                    let first_seen = self
                        .history
                        .iter()
                        .find(|history| {
                            history.process.eq_ignore_ascii_case(&process)
                                && history.remote_ip == remote_ip
                                && history.remote_port == remote_port
                        })
                        .map(|history| history.first_seen.clone())
                        .unwrap_or_else(|| now.clone());
                    ConnectionRow {
                        protocol: "TCP",
                        pid,
                        process,
                        exe_path,
                        local_port,
                        remote_ip,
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
        let current: std::collections::HashMap<_, _> = self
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
            self.error = None;
        }
        self.scan_ms = scan_ms;
    }

    fn record_history(&mut self, now: &str) -> Result<(), String> {
        let tx = self.db.transaction().map_err(|e| e.to_string())?;
        for row in &self.connections {
            tx.execute("INSERT INTO connection_history(process,remote_ip,hostname,remote_port,signal_level,first_seen,last_seen,hit_count) VALUES (?1,?2,?2,?3,?4,?5,?5,?6) ON CONFLICT(process,remote_ip,remote_port) DO UPDATE SET signal_level=excluded.signal_level,last_seen=excluded.last_seen,hit_count=connection_history.hit_count+excluded.hit_count", params![row.process.to_lowercase(),row.remote_ip,row.remote_port,row.signal,now,row.count as i64]).map_err(|e|e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())?;
        self.load_history()
    }

    fn load_history(&mut self) -> Result<(), String> {
        let mut statement = self.db.prepare("SELECT process,remote_ip,remote_port,signal_level,first_seen,last_seen,hit_count FROM connection_history ORDER BY last_seen DESC LIMIT 500").map_err(|e|e.to_string())?;
        let rows = statement
            .query_map([], |r| {
                Ok(HistoryRow {
                    process: r.get(0)?,
                    remote_ip: r.get(1)?,
                    remote_port: r.get(2)?,
                    signal: r.get(3)?,
                    first_seen: r.get(4)?,
                    last_seen: r.get(5)?,
                    hits: r.get(6)?,
                })
            })
            .map_err(|e| e.to_string())?;
        self.history = rows.filter_map(Result::ok).collect();
        Ok(())
    }

    pub fn toggle_trust(&mut self, process: &str) -> Result<bool, String> {
        let name = process.to_lowercase();
        let trusted = if !self.trusted.remove(&name) {
            self.trusted.insert(name);
            true
        } else {
            false
        };
        let mut names: Vec<_> = self.trusted.iter().cloned().collect();
        names.sort();
        fs::write(self.config_dir.join("whitelist.json"), serde_json::to_string_pretty(&names).map_err(|e| e.to_string())? + "\n")
            .map_err(|error| format!("Cannot save trust ledger: {error}"))?;
        Ok(trusted)
    }

    pub fn set_monitoring(&mut self, enabled: bool) {
        self.monitoring = enabled;
    }

    pub fn is_trusted(&self, process: &str) -> bool {
        self.trusted.contains(&process.to_lowercase())
    }

    pub fn trusted(&self) -> &HashSet<String> {
        &self.trusted
    }
    pub fn history(&self) -> &[HistoryRow] {
        &self.history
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

fn read_trusted(path: &PathBuf) -> HashSet<String> {
    const DEFAULTS: [&str; 17] = ["chrome", "chrome.exe", "msedge.exe", "firefox", "firefox.exe", "code", "code.exe", "discord", "discord.exe", "telegram", "telegram.exe", "steam", "steam.exe", "svchost.exe", "systemd-resolved", "chronyd", "networkmanager"];
    let names = fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Vec<String>>(&text).ok())
        .unwrap_or_else(|| DEFAULTS.iter().map(|name| (*name).to_owned()).collect());
    names.into_iter().map(|line| line.trim().to_lowercase()).filter(|line| !line.is_empty()).collect()
}
