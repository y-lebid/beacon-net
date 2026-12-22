use std::collections::HashMap;
use std::fs;
use std::net::{Ipv4Addr, Ipv6Addr};

use crate::{tcp_state_name, RawSocketRecord};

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
        Some((ip.to_string(), port, ip.is_unspecified()))
    } else {
        let ip = parse_ipv4_hex(ip_hex)?;
        Some((ip.to_string(), port, ip.is_unspecified()))
    }
}

fn build_inode_map() -> HashMap<u64, (u32, String, String)> {
    let mut map = HashMap::with_capacity(256);
    let Ok(entries) = fs::read_dir("/proc") else {
        return map;
    };

    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let Some(pid_str) = file_name.to_str() else {
            continue;
        };
        let Ok(pid) = pid_str.parse::<u32>() else {
            continue;
        };

        let proc_dir = entry.path();
        let Ok(fds) = fs::read_dir(proc_dir.join("fd")) else {
            continue;
        };

        let mut proc_info: Option<(String, String)> = None;

        for fd in fds.flatten() {
            let Ok(target) = fs::read_link(fd.path()) else {
                continue;
            };
            let Some(target_str) = target.to_str() else {
                continue;
            };
            if let Some(rest) = target_str.strip_prefix("socket:[") {
                if let Some(inode_str) = rest.strip_suffix(']') {
                    if let Ok(inode) = inode_str.parse::<u64>() {
                        let (name, exe) = proc_info.get_or_insert_with(|| {
                            let comm = fs::read_to_string(proc_dir.join("comm"))
                                .map(|s| s.trim().to_string())
                                .unwrap_or_else(|_| format!("PID {}", pid));
                            let exe_path = fs::read_link(proc_dir.join("exe"))
                                .map(|p| p.to_string_lossy().into_owned())
                                .unwrap_or_default();
                            (comm, exe_path)
                        });
                        map.insert(inode, (pid, name.clone(), exe.clone()));
                    }
                }
            }
        }
    }

    map
}

fn parse_proc_net(
    path: &str,
    is_v6: bool,
    inodes: &HashMap<u64, (u32, String, String)>,
    out: &mut Vec<RawSocketRecord>,
) {
    let Ok(content) = fs::read_to_string(path) else {
        return;
    };

    for line in content.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 10 {
            continue;
        }
        let Some((_, local_port, _)) = parse_addr_port(cols[1], is_v6) else {
            continue;
        };
        let Some((remote_ip, remote_port, is_unspec)) = parse_addr_port(cols[2], is_v6) else {
            continue;
        };
        if remote_port == 0 || is_unspec {
            continue;
        }

        let Ok(state_num) = u32::from_str_radix(cols[3], 16) else {
            continue;
        };
        let Ok(inode) = cols[9].parse::<u64>() else {
            continue;
        };

        let (pid, process, exe_path) = if let Some(found) = inodes.get(&inode) {
            found.clone()
        } else {
            (0, "System / Unknown".to_string(), String::new())
        };

        out.push(RawSocketRecord {
            pid,
            process,
            exe_path,
            local_port,
            remote_ip,
            remote_port,
            status: tcp_state_name(state_num),
        });
    }
}

pub fn collect_tcp_sockets() -> Vec<RawSocketRecord> {
    let inodes = build_inode_map();
    let mut out = Vec::with_capacity(64);
    parse_proc_net("/proc/net/tcp", false, &inodes, &mut out);
    parse_proc_net("/proc/net/tcp6", true, &inodes, &mut out);
    out
}
