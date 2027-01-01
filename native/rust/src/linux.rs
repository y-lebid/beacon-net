use std::collections::{HashMap, HashSet};
use std::ffi::CStr;
use std::fs;
use std::io::Write;
use std::mem::{size_of, zeroed};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::ptr;
use std::sync::{Arc, Mutex};

use crate::RawSocketRecord;

/// Maps Linux kernel `TCP_*` socket states (`include/net/tcp_states.h`) to canonical names.
fn linux_tcp_state_name(state: u32) -> &'static str {
    match state {
        1 => "ESTABLISHED",
        2 => "SYN_SENT",
        3 => "SYN_RECV",
        4 => "FIN_WAIT1",
        5 => "FIN_WAIT2",
        6 => "TIME_WAIT",
        7 => "CLOSED",
        8 => "CLOSE_WAIT",
        9 => "LAST_ACK",
        10 => "LISTEN",
        11 => "CLOSING",
        _ => "UNKNOWN",
    }
}

const NETLINK_SOCK_DIAG: libc::c_int = 4;
const SOCK_DIAG_BY_FAMILY: u16 = 20;
const NLM_F_REQUEST: u16 = 0x0001;
const NLM_F_DUMP: u16 = 0x0300;
const NLMSG_ERROR: u16 = 2;
const NLMSG_DONE: u16 = 3;

#[repr(C)]
#[derive(Clone, Copy)]
struct NlMsgHdr {
    nlmsg_len: u32,
    nlmsg_type: u16,
    nlmsg_flags: u16,
    nlmsg_seq: u32,
    nlmsg_pid: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct InetDiagSockId {
    idiag_sport: [u8; 2],
    idiag_dport: [u8; 2],
    idiag_src: [u32; 4],
    idiag_dst: [u32; 4],
    idiag_if: u32,
    idiag_cookie: [u32; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct InetDiagReqV2 {
    sdiag_family: u8,
    sdiag_protocol: u8,
    idiag_ext: u8,
    pad: u8,
    idiag_states: u32,
    id: InetDiagSockId,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct InetDiagMsg {
    idiag_family: u8,
    idiag_state: u8,
    idiag_timer: u8,
    idiag_retrans: u8,
    id: InetDiagSockId,
    idiag_expires: u32,
    idiag_rqueue: u32,
    idiag_wqueue: u32,
    idiag_uid: u32,
    idiag_inode: u32,
}

#[repr(C)]
struct NetlinkRequest {
    hdr: NlMsgHdr,
    req: InetDiagReqV2,
}

struct OwnedFd(libc::c_int);

impl Drop for OwnedFd {
    fn drop(&mut self) {
        if self.0 >= 0 {
            unsafe {
                libc::close(self.0);
            }
        }
    }
}

struct OwnedDir(*mut libc::DIR);

impl Drop for OwnedDir {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                libc::closedir(self.0);
            }
        }
    }
}

struct PendingSocket {
    inode: u64,
    local_port: u16,
    remote_ip: String,
    remote_port: u16,
    status: &'static str,
}

struct ProcessEntry {
    pid: u32,
    name: Arc<str>,
    exe: Arc<str>,
}

struct LinuxCache {
    inode_cache: HashMap<u64, ProcessEntry>,
    unresolved_inodes: HashSet<u64>,
    known_net_pids: Vec<u32>,
}

impl LinuxCache {
    fn new() -> Self {
        Self {
            inode_cache: HashMap::with_capacity(256),
            unresolved_inodes: HashSet::with_capacity(64),
            known_net_pids: Vec::with_capacity(32),
        }
    }
}

static CACHE: Mutex<Option<LinuxCache>> = Mutex::new(None);

fn parse_u64_ascii(bytes: &[u8]) -> Option<u64> {
    if bytes.is_empty() {
        return None;
    }
    let mut val: u64 = 0;
    for &b in bytes {
        if !b.is_ascii_digit() {
            return None;
        }
        val = val.checked_mul(10)?.checked_add((b - b'0') as u64)?;
    }
    Some(val)
}

fn parse_u32_ascii(bytes: &[u8]) -> Option<u32> {
    if bytes.is_empty() {
        return None;
    }
    let mut val: u32 = 0;
    for &b in bytes {
        if !b.is_ascii_digit() {
            return None;
        }
        val = val.checked_mul(10)?.checked_add((b - b'0') as u32)?;
    }
    Some(val)
}

fn parse_ipv4_hex(hex_ip: &str) -> Option<Ipv4Addr> {
    let raw = u32::from_str_radix(hex_ip, 16).ok()?;
    Some(Ipv4Addr::from(u32::from_be(raw)))
}

fn parse_ipv6_hex(hex_ip: &str) -> Option<Ipv6Addr> {
    if hex_ip.len() != 32 {
        return None;
    }
    let mut bytes = [0u8; 16];
    for i in 0..4 {
        let word = u32::from_str_radix(&hex_ip[i * 8..(i + 1) * 8], 16).ok()?;
        bytes[i * 4..(i + 1) * 4].copy_from_slice(&word.to_ne_bytes());
    }
    Some(Ipv6Addr::from(bytes))
}

fn parse_addr_port(token: &str, is_v6: bool) -> Option<(String, u16, bool)> {
    let (ip_hex, port_hex) = token.split_once(':')?;
    let port = u16::from_str_radix(port_hex, 16).ok()?;
    if is_v6 {
        let ip = parse_ipv6_hex(ip_hex)?;
        if let Some(v4) = ip.to_ipv4_mapped() {
            Some((v4.to_string(), port, v4.is_unspecified()))
        } else {
            Some((ip.to_string(), port, ip.is_unspecified()))
        }
    } else {
        let ip = parse_ipv4_hex(ip_hex)?;
        Some((ip.to_string(), port, ip.is_unspecified()))
    }
}

fn parse_proc_net_fallback(
    path: &str,
    is_v6: bool,
    out: &mut Vec<PendingSocket>,
    needed_inodes: &mut HashSet<u64>,
) {
    let Ok(content) = fs::read_to_string(path) else {
        return;
    };

    for line in content.lines().skip(1) {
        let mut iter = line.split_whitespace();
        let _sl = match iter.next() {
            Some(v) => v,
            None => continue,
        };
        let local_tok = match iter.next() {
            Some(v) => v,
            None => continue,
        };
        let remote_tok = match iter.next() {
            Some(v) => v,
            None => continue,
        };
        let state_tok = match iter.next() {
            Some(v) => v,
            None => continue,
        };
        // Skip tx_queue:rx_queue, tr:tm->when, retrnsmt, uid, timeout (5 fields).
        let Some(inode_tok) = iter.nth(5) else {
            continue;
        };

        let Some((_, local_port, _)) = parse_addr_port(local_tok, is_v6) else {
            continue;
        };
        let Some((remote_ip, remote_port, is_unspec)) = parse_addr_port(remote_tok, is_v6) else {
            continue;
        };
        if remote_port == 0 || is_unspec {
            continue;
        }

        let Ok(state_num) = u32::from_str_radix(state_tok, 16) else {
            continue;
        };
        let Ok(inode) = inode_tok.parse::<u64>() else {
            continue;
        };

        if inode != 0 {
            needed_inodes.insert(inode);
        }

        out.push(PendingSocket {
            inode,
            local_port,
            remote_ip,
            remote_port,
            status: linux_tcp_state_name(state_num),
        });
    }
}

fn query_netlink_family(
    fd: libc::c_int,
    family: u8,
    seq: u32,
    buf: &mut [u8],
    out: &mut Vec<PendingSocket>,
    needed_inodes: &mut HashSet<u64>,
) -> Result<(), ()> {
    let req = NetlinkRequest {
        hdr: NlMsgHdr {
            nlmsg_len: size_of::<NetlinkRequest>() as u32,
            nlmsg_type: SOCK_DIAG_BY_FAMILY,
            nlmsg_flags: NLM_F_REQUEST | NLM_F_DUMP,
            nlmsg_seq: seq,
            nlmsg_pid: 0,
        },
        req: InetDiagReqV2 {
            sdiag_family: family,
            sdiag_protocol: libc::IPPROTO_TCP as u8,
            idiag_ext: 0,
            pad: 0,
            idiag_states: u32::MAX,
            id: unsafe { zeroed() },
        },
    };

    let mut addr: libc::sockaddr_nl = unsafe { zeroed() };
    addr.nl_family = libc::AF_NETLINK as libc::sa_family_t;

    let sent = unsafe {
        libc::sendto(
            fd,
            (&req as *const NetlinkRequest).cast::<libc::c_void>(),
            size_of::<NetlinkRequest>(),
            0,
            (&addr as *const libc::sockaddr_nl).cast::<libc::sockaddr>(),
            size_of::<libc::sockaddr_nl>() as libc::socklen_t,
        )
    };
    if sent < 0 {
        return Err(());
    }

    loop {
        let n = unsafe { libc::recv(fd, buf.as_mut_ptr().cast::<libc::c_void>(), buf.len(), 0) };
        if n < 0 {
            if std::io::Error::last_os_error().raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            return Err(());
        }
        let n = n as usize;
        if n == 0 {
            break;
        }

        let mut offset = 0usize;
        while offset + size_of::<NlMsgHdr>() <= n {
            let hdr = unsafe { ptr::read_unaligned(buf.as_ptr().add(offset).cast::<NlMsgHdr>()) };
            let msg_len = hdr.nlmsg_len as usize;
            if msg_len < size_of::<NlMsgHdr>() || offset + msg_len > n {
                break;
            }

            if hdr.nlmsg_type == NLMSG_DONE {
                return Ok(());
            }
            if hdr.nlmsg_type == NLMSG_ERROR {
                if msg_len >= size_of::<NlMsgHdr>() + size_of::<i32>() {
                    let err = unsafe {
                        ptr::read_unaligned(buf.as_ptr().add(offset + size_of::<NlMsgHdr>()).cast::<i32>())
                    };
                    if err < 0 {
                        return Err(());
                    }
                }
                return Ok(());
            }

            if hdr.nlmsg_type == SOCK_DIAG_BY_FAMILY
                && msg_len >= size_of::<NlMsgHdr>() + size_of::<InetDiagMsg>()
            {
                let diag = unsafe {
                    ptr::read_unaligned(
                        buf.as_ptr()
                            .add(offset + size_of::<NlMsgHdr>())
                            .cast::<InetDiagMsg>(),
                    )
                };

                let remote_port = u16::from_be_bytes(diag.id.idiag_dport);
                if remote_port != 0 {
                    let local_port = u16::from_be_bytes(diag.id.idiag_sport);
                    let (remote_ip, is_unspec) = if diag.idiag_family as i32 == libc::AF_INET {
                        let ip = Ipv4Addr::from(diag.id.idiag_dst[0].to_ne_bytes());
                        (ip.to_string(), ip.is_unspecified())
                    } else if diag.idiag_family as i32 == libc::AF_INET6 {
                        let mut octets = [0u8; 16];
                        for (i, word) in diag.id.idiag_dst.iter().enumerate() {
                            octets[i * 4..(i + 1) * 4].copy_from_slice(&word.to_ne_bytes());
                        }
                        let ip = Ipv6Addr::from(octets);
                        if let Some(v4) = ip.to_ipv4_mapped() {
                            (v4.to_string(), v4.is_unspecified())
                        } else {
                            (ip.to_string(), ip.is_unspecified())
                        }
                    } else {
                        (String::new(), true)
                    };

                    if !is_unspec {
                        let inode = diag.idiag_inode as u64;
                        if inode != 0 {
                            needed_inodes.insert(inode);
                        }
                        out.push(PendingSocket {
                            inode,
                            local_port,
                            remote_ip,
                            remote_port,
                            status: linux_tcp_state_name(diag.idiag_state as u32),
                        });
                    }
                }
            }

            let aligned = (msg_len + 3) & !3;
            offset += aligned;
        }
    }

    Ok(())
}

fn collect_tcp_via_netlink(
    out: &mut Vec<PendingSocket>,
    needed_inodes: &mut HashSet<u64>,
) -> Result<(), ()> {
    let raw_fd = unsafe {
        libc::socket(
            libc::AF_NETLINK,
            libc::SOCK_DGRAM | libc::SOCK_CLOEXEC,
            NETLINK_SOCK_DIAG,
        )
    };
    if raw_fd < 0 {
        return Err(());
    }
    let fd = OwnedFd(raw_fd);

    let tv = libc::timeval {
        tv_sec: 1,
        tv_usec: 0,
    };
    unsafe {
        libc::setsockopt(
            fd.0,
            libc::SOL_SOCKET,
            libc::SO_RCVTIMEO,
            (&tv as *const libc::timeval).cast::<libc::c_void>(),
            size_of::<libc::timeval>() as libc::socklen_t,
        );
    }

    let mut buf = vec![0u8; 32768];
    query_netlink_family(fd.0, libc::AF_INET as u8, 1, &mut buf, out, needed_inodes)?;
    query_netlink_family(fd.0, libc::AF_INET6 as u8, 2, &mut buf, out, needed_inodes)?;
    Ok(())
}

fn load_proc_info(pid: u32) -> (Arc<str>, Arc<str>) {
    let comm_path = format!("/proc/{pid}/comm");
    let exe_path = format!("/proc/{pid}/exe");

    let exe_raw = fs::read_link(exe_path)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let exe_clean = exe_raw.strip_suffix(" (deleted)").unwrap_or(&exe_raw);

    let exe_name = std::path::Path::new(exe_clean)
        .file_name()
        .and_then(|n| n.to_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let name: Arc<str> = if let Some(bin_name) = exe_name {
        Arc::from(bin_name)
    } else {
        fs::read_to_string(comm_path)
            .ok()
            .map(|s| Arc::from(s.trim()))
            .filter(|s: &Arc<str>| !s.is_empty())
            .unwrap_or_else(|| Arc::from(format!("PID {pid}")))
    };

    let exe: Arc<str> = Arc::from(exe_clean);
    (name, exe)
}

/// Scans `/proc/<pid>/fd` using `libc::readlinkat` to avoid `PathBuf` allocations.
/// Returns `(dir_accessible, found_any_missing_inode)`.
fn scan_pid_fds(
    pid: u32,
    missing_inodes: &mut HashSet<u64>,
    inode_cache: &mut HashMap<u64, ProcessEntry>,
) -> (bool, bool) {
    let mut path_buf = [0u8; 64];
    let path_len = {
        let mut cursor = &mut path_buf[..];
        if write!(cursor, "/proc/{pid}/fd\0").is_err() {
            return (false, false);
        }
        64 - cursor.len()
    };
    let _ = path_len;

    let raw_dir = unsafe { libc::opendir(path_buf.as_ptr().cast::<libc::c_char>()) };
    if raw_dir.is_null() {
        return (false, false);
    }
    let dir = OwnedDir(raw_dir);
    let dfd = unsafe { libc::dirfd(dir.0) };
    if dfd < 0 {
        return (false, false);
    }

    let mut link_buf = [0u8; 128];
    let mut proc_info: Option<(Arc<str>, Arc<str>)> = None;
    let mut found_any = false;

    loop {
        let ent = unsafe { libc::readdir(dir.0) };
        if ent.is_null() {
            break;
        }
        let d_name_ptr = unsafe { (*ent).d_name.as_ptr() };
        let name_bytes = unsafe { CStr::from_ptr(d_name_ptr) }.to_bytes();
        if name_bytes == b"." || name_bytes == b".." {
            continue;
        }

        let n = unsafe {
            libc::readlinkat(
                dfd,
                d_name_ptr,
                link_buf.as_mut_ptr().cast::<libc::c_char>(),
                link_buf.len(),
            )
        };
        if n <= 0 {
            continue;
        }

        let target = &link_buf[..n as usize];
        if let Some(rest) = target.strip_prefix(b"socket:[") {
            if let Some(inode_bytes) = rest.strip_suffix(b"]") {
                if let Some(inode) = parse_u64_ascii(inode_bytes) {
                    if missing_inodes.remove(&inode) {
                        let (name, exe) = proc_info.get_or_insert_with(|| load_proc_info(pid));
                        inode_cache.insert(
                            inode,
                            ProcessEntry {
                                pid,
                                name: Arc::clone(name),
                                exe: Arc::clone(exe),
                            },
                        );
                        found_any = true;
                        if missing_inodes.is_empty() {
                            break;
                        }
                    }
                }
            }
        }
    }

    (true, found_any)
}

fn resolve_missing_inodes(needed_inodes: &HashSet<u64>, cache: &mut LinuxCache) {
    cache
        .inode_cache
        .retain(|inode, _| needed_inodes.contains(inode));
    cache
        .unresolved_inodes
        .retain(|inode| needed_inodes.contains(inode));

    let mut missing_inodes: HashSet<u64> = needed_inodes
        .iter()
        .copied()
        .filter(|inode| {
            !cache.inode_cache.contains_key(inode) && !cache.unresolved_inodes.contains(inode)
        })
        .collect();

    if missing_inodes.is_empty() {
        return;
    }

    let mut checked_pids = HashSet::with_capacity(cache.known_net_pids.len());
    let mut retained_pids = Vec::with_capacity(cache.known_net_pids.len());

    for &pid in &cache.known_net_pids {
        if !checked_pids.insert(pid) {
            continue;
        }
        if missing_inodes.is_empty() {
            // Keep PID only if /proc/<pid> still exists so dead PIDs don't accumulate.
            if std::path::Path::new(&format!("/proc/{pid}")).exists() {
                retained_pids.push(pid);
            }
            continue;
        }
        let (accessible, _) = scan_pid_fds(pid, &mut missing_inodes, &mut cache.inode_cache);
        if accessible {
            retained_pids.push(pid);
        }
    }
    cache.known_net_pids = retained_pids;

    if !missing_inodes.is_empty() {
        let raw_proc = unsafe { libc::opendir(b"/proc\0".as_ptr().cast::<libc::c_char>()) };
        if !raw_proc.is_null() {
            let proc_dir = OwnedDir(raw_proc);
            loop {
                let ent = unsafe { libc::readdir(proc_dir.0) };
                if ent.is_null() {
                    break;
                }
                let name_bytes =
                    unsafe { CStr::from_ptr((*ent).d_name.as_ptr()) }.to_bytes();
                let Some(pid) = parse_u32_ascii(name_bytes) else {
                    continue;
                };
                if checked_pids.contains(&pid) {
                    continue;
                }
                let (_, found_any) =
                    scan_pid_fds(pid, &mut missing_inodes, &mut cache.inode_cache);
                if found_any {
                    cache.known_net_pids.push(pid);
                }
                if missing_inodes.is_empty() {
                    break;
                }
            }
        }
    }

    for inode in missing_inodes {
        cache.unresolved_inodes.insert(inode);
    }
}

pub fn collect_tcp_sockets() -> Vec<RawSocketRecord> {
    let mut pending = Vec::with_capacity(64);
    let mut needed_inodes = HashSet::with_capacity(64);

    if collect_tcp_via_netlink(&mut pending, &mut needed_inodes).is_err() {
        pending.clear();
        needed_inodes.clear();
        parse_proc_net_fallback("/proc/net/tcp", false, &mut pending, &mut needed_inodes);
        parse_proc_net_fallback("/proc/net/tcp6", true, &mut pending, &mut needed_inodes);
    }

    let mut out = Vec::with_capacity(pending.len());
    let mut guard = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let cache = guard.get_or_insert_with(LinuxCache::new);

    resolve_missing_inodes(&needed_inodes, cache);

    for sock in pending {
        let (pid, process, exe_path) = if sock.inode != 0 {
            if let Some(entry) = cache.inode_cache.get(&sock.inode) {
                (entry.pid, entry.name.to_string(), entry.exe.to_string())
            } else {
                (0, "System / Unknown".to_string(), String::new())
            }
        } else {
            (0, "System / Unknown".to_string(), String::new())
        };

        out.push(RawSocketRecord {
            pid,
            process,
            exe_path,
            local_port: sock.local_port,
            remote_ip: sock.remote_ip,
            remote_port: sock.remote_port,
            status: sock.status,
        });
    }

    out
}
