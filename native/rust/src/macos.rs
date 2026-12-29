use std::collections::HashMap;
use std::path::Path;

use netstat2::{
    get_sockets_info, AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState,
};

use crate::RawSocketRecord;

extern "C" {
    fn proc_pidpath(
        pid: libc::c_int,
        buffer: *mut libc::c_void,
        buffersize: u32,
    ) -> libc::c_int;
}

fn tcp_state_str(state: TcpState) -> &'static str {
    match state {
        TcpState::Closed => "CLOSED",
        TcpState::Listen => "LISTEN",
        TcpState::SynSent => "SYN_SENT",
        TcpState::SynReceived => "SYN_RECV",
        TcpState::Established => "ESTABLISHED",
        TcpState::FinWait1 => "FIN_WAIT1",
        TcpState::FinWait2 => "FIN_WAIT2",
        TcpState::CloseWait => "CLOSE_WAIT",
        TcpState::Closing => "CLOSING",
        TcpState::LastAck => "LAST_ACK",
        TcpState::TimeWait => "TIME_WAIT",
        TcpState::DeleteTcb => "DELETE_TCB",
        TcpState::Unknown => "UNKNOWN",
    }
}

fn resolve_process(pid: u32, cache: &mut HashMap<u32, (String, String)>) -> (String, String) {
    if let Some(cached) = cache.get(&pid) {
        return cached.clone();
    }

    let resolved = if pid == 0 {
        ("System / Unknown".to_string(), String::new())
    } else {
        let mut buf = [0u8; 4096];
        let len = unsafe {
            proc_pidpath(
                pid as libc::c_int,
                buf.as_mut_ptr().cast::<libc::c_void>(),
                buf.len() as u32,
            )
        };
        if len > 0 {
            let full_path = String::from_utf8_lossy(&buf[..len as usize]).into_owned();
            let name = Path::new(&full_path)
                .file_name()
                .and_then(|n| n.to_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("Unknown")
                .to_string();
            (name, full_path)
        } else {
            (format!("Restricted (PID {pid})"), String::new())
        }
    };

    cache.insert(pid, resolved.clone());
    resolved
}

pub fn collect_tcp_sockets() -> Vec<RawSocketRecord> {
    let af_flags = AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6;
    let proto_flags = ProtocolFlags::TCP;

    let Ok(sockets_info) = get_sockets_info(af_flags, proto_flags) else {
        return Vec::new();
    };

    let mut out = Vec::with_capacity(64);
    let mut proc_cache: HashMap<u32, (String, String)> = HashMap::with_capacity(32);

    for si in sockets_info {
        let ProtocolSocketInfo::Tcp(tcp_si) = si.protocol_socket_info else {
            continue;
        };

        let (remote_ip, is_unspec) = match tcp_si.remote_addr {
            std::net::IpAddr::V6(v6) => {
                if let Some(v4) = v6.to_ipv4_mapped() {
                    (v4.to_string(), v4.is_unspecified())
                } else {
                    (v6.to_string(), v6.is_unspecified())
                }
            }
            other => (other.to_string(), other.is_unspecified()),
        };
        if tcp_si.remote_port == 0 || is_unspec {
            continue;
        }

        let pid = si.associated_pids.first().copied().unwrap_or(0);
        let (process, exe_path) = resolve_process(pid, &mut proc_cache);

        out.push(RawSocketRecord {
            pid,
            process,
            exe_path,
            local_port: tcp_si.local_port,
            remote_ip,
            remote_port: tcp_si.remote_port,
            status: tcp_state_str(tcp_si.state),
        });
    }

    out
}
