use std::collections::HashMap;
use std::ffi::OsString;
use std::mem::{offset_of, size_of};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::os::windows::ffi::OsStringExt;
use std::path::Path;

use windows_sys::Win32::Foundation::{CloseHandle, ERROR_INSUFFICIENT_BUFFER, NO_ERROR};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, MIB_TCP6ROW_OWNER_PID, MIB_TCP6TABLE_OWNER_PID, MIB_TCPROW_OWNER_PID,
    MIB_TCPTABLE_OWNER_PID, TCP_TABLE_OWNER_PID_ALL,
};
use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6};
use windows_sys::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
};

use crate::{tcp_state_name, RawSocketRecord};

const MAX_TABLE_RETRIES: usize = 3;

fn fetch_tcp_table_buffer(family: u32) -> Option<Vec<u8>> {
    let mut size: u32 = 0;
    let first = unsafe {
        GetExtendedTcpTable(
            std::ptr::null_mut(),
            &mut size,
            0,
            family,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        )
    };
    if first != ERROR_INSUFFICIENT_BUFFER || size == 0 {
        return None;
    }

    for _ in 0..MAX_TABLE_RETRIES {
        // Add 25% headroom so newly opened sockets between calls do not immediately fail.
        let alloc_size = (size as usize).saturating_add((size as usize) / 4).max(size as usize);
        let mut req_size = u32::try_from(alloc_size).unwrap_or(u32::MAX);
        let mut buffer = vec![0u8; req_size as usize];
        let res = unsafe {
            GetExtendedTcpTable(
                buffer.as_mut_ptr() as *mut _,
                &mut req_size,
                0,
                family,
                TCP_TABLE_OWNER_PID_ALL,
                0,
            )
        };
        if res == NO_ERROR {
            let used = (req_size as usize).min(buffer.len());
            buffer.truncate(used);
            return Some(buffer);
        }
        if res != ERROR_INSUFFICIENT_BUFFER || req_size == 0 {
            return None;
        }
        size = req_size;
    }
    None
}

fn resolve_process(pid: u32, cache: &mut HashMap<u32, (String, String)>) -> (String, String) {
    if let Some(cached) = cache.get(&pid) {
        return cached.clone();
    }

    let resolved = if pid == 0 {
        ("System Idle Process".to_string(), String::new())
    } else if pid == 4 {
        ("System".to_string(), String::new())
    } else {
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if handle.is_null() {
                (format!("Restricted (PID {})", pid), String::new())
            } else {
                let mut buf = [0u16; 1024];
                let mut size = buf.len() as u32;
                let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut size);
                CloseHandle(handle);

                if ok != 0 && size > 0 {
                    let full_path = OsString::from_wide(&buf[..size as usize])
                        .to_string_lossy()
                        .into_owned();
                    let name = Path::new(&full_path)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("Unknown")
                        .to_string();
                    (name, full_path)
                } else {
                    (format!("Restricted (PID {})", pid), String::new())
                }
            }
        }
    };

    cache.insert(pid, resolved.clone());
    resolved
}

fn collect_ipv4(out: &mut Vec<RawSocketRecord>, proc_cache: &mut HashMap<u32, (String, String)>) {
    let Some(buffer) = fetch_tcp_table_buffer(AF_INET as u32) else {
        return;
    };
    let table_offset = offset_of!(MIB_TCPTABLE_OWNER_PID, table);
    if buffer.len() < table_offset {
        return;
    }

    unsafe {
        let table = &*(buffer.as_ptr() as *const MIB_TCPTABLE_OWNER_PID);
        let max_fit = (buffer.len() - table_offset) / size_of::<MIB_TCPROW_OWNER_PID>();
        let count = (table.dwNumEntries as usize).min(max_fit);
        let rows_ptr = buffer.as_ptr().add(table_offset) as *const MIB_TCPROW_OWNER_PID;
        let rows = std::slice::from_raw_parts(rows_ptr, count);

        for row in rows {
            let remote_port = u16::from_be(row.dwRemotePort as u16);
            if remote_port == 0 || row.dwRemoteAddr == 0 {
                continue;
            }
            let local_port = u16::from_be(row.dwLocalPort as u16);
            let remote_ip = Ipv4Addr::from(u32::from_be(row.dwRemoteAddr)).to_string();
            let (process, exe_path) = resolve_process(row.dwOwningPid, proc_cache);

            out.push(RawSocketRecord {
                pid: row.dwOwningPid,
                process,
                exe_path,
                local_port,
                remote_ip,
                remote_port,
                status: tcp_state_name(row.dwState),
            });
        }
    }
}

fn collect_ipv6(out: &mut Vec<RawSocketRecord>, proc_cache: &mut HashMap<u32, (String, String)>) {
    let Some(buffer) = fetch_tcp_table_buffer(AF_INET6 as u32) else {
        return;
    };
    let table_offset = offset_of!(MIB_TCP6TABLE_OWNER_PID, table);
    if buffer.len() < table_offset {
        return;
    }

    unsafe {
        let table = &*(buffer.as_ptr() as *const MIB_TCP6TABLE_OWNER_PID);
        let max_fit = (buffer.len() - table_offset) / size_of::<MIB_TCP6ROW_OWNER_PID>();
        let count = (table.dwNumEntries as usize).min(max_fit);
        let rows_ptr = buffer.as_ptr().add(table_offset) as *const MIB_TCP6ROW_OWNER_PID;
        let rows = std::slice::from_raw_parts(rows_ptr, count);

        for row in rows {
            let remote_port = u16::from_be(row.dwRemotePort as u16);
            if remote_port == 0 {
                continue;
            }
            let ip = Ipv6Addr::from(row.ucRemoteAddr);
            let (remote_ip, is_unspec) = if let Some(v4) = ip.to_ipv4_mapped() {
                (v4.to_string(), v4.is_unspecified())
            } else {
                (ip.to_string(), ip.is_unspecified())
            };
            if is_unspec {
                continue;
            }
            let local_port = u16::from_be(row.dwLocalPort as u16);
            let (process, exe_path) = resolve_process(row.dwOwningPid, proc_cache);

            out.push(RawSocketRecord {
                pid: row.dwOwningPid,
                process,
                exe_path,
                local_port,
                remote_ip,
                remote_port,
                status: tcp_state_name(row.dwState),
            });
        }
    }
}

pub fn collect_tcp_sockets() -> Vec<RawSocketRecord> {
    let mut out = Vec::with_capacity(64);
    let mut proc_cache: HashMap<u32, (String, String)> = HashMap::with_capacity(32);
    collect_ipv4(&mut out, &mut proc_cache);
    collect_ipv6(&mut out, &mut proc_cache);
    out
}
