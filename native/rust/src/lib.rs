#[cfg(feature = "python")]
use pyo3::prelude::*;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

pub struct RawSocketRecord {
    pub pid: u32,
    pub process: String,
    pub exe_path: String,
    pub local_port: u16,
    pub remote_ip: String,
    pub remote_port: u16,
    pub status: &'static str,
}

pub fn tcp_state_name(state: u32) -> &'static str {
    match state {
        1 => "CLOSED",
        2 => "LISTEN",
        3 => "SYN_SENT",
        4 => "SYN_RECV",
        5 => "ESTABLISHED",
        6 => "FIN_WAIT1",
        7 => "FIN_WAIT2",
        8 => "CLOSE_WAIT",
        9 => "CLOSING",
        10 => "LAST_ACK",
        11 => "TIME_WAIT",
        12 => "DELETE_TCB",
        _ => "UNKNOWN",
    }
}

pub fn scan_tcp_sockets() -> Vec<RawSocketRecord> {
    #[cfg(windows)]
    {
        windows::collect_tcp_sockets()
    }
    #[cfg(target_os = "linux")]
    {
        linux::collect_tcp_sockets()
    }
    #[cfg(target_os = "macos")]
    {
        macos::collect_tcp_sockets()
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        Vec::new()
    }
}

#[cfg(feature = "python")]
#[pyfunction]
fn engine_info() -> &'static str {
    #[cfg(windows)]
    {
        "rust-win32-iphlpapi"
    }
    #[cfg(target_os = "linux")]
    {
        "rust-linux-procfs"
    }
    #[cfg(target_os = "macos")]
    {
        "rust-macos-libproc"
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        "rust-unsupported"
    }
}

#[cfg(feature = "python")]
#[pyfunction]
fn scan_raw(
    py: Python<'_>,
) -> PyResult<Vec<(u32, String, String, u16, String, u16, &'static str)>> {
    let records = py.detach(scan_tcp_sockets);

    Ok(records
        .into_iter()
        .map(|r| {
            (
                r.pid,
                r.process,
                r.exe_path,
                r.local_port,
                r.remote_ip,
                r.remote_port,
                r.status,
            )
        })
        .collect())
}

#[cfg(feature = "python")]
#[pymodule]
fn _native_rust(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(scan_raw, m)?)?;
    m.add_function(wrap_pyfunction!(engine_info, m)?)?;
    Ok(())
}
