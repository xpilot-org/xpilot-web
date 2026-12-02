//! C-ABI embedding layer: `libxpilot_edge`.
//!
//! Lets a C/C++ XPilot server (Classic, NG, TNG, ...) run the WebTransport +
//! WebSocket edge **inside its own process**, instead of as a separate
//! `xpilot-edge` sidecar. The embedded edge owns a small tokio runtime on its
//! own threads, so the host server's single-threaded game loop is never
//! touched. Nothing here changes the wire protocol: it is the same
//! `protocols/TRANSPORT-PROTOCOL.md` implementation as the sidecar.
//!
//! Build (not part of the default build):
//!
//! ```text
//! cargo rustc --lib --release --features ffi \
//!     --crate-type staticlib --crate-type cdylib
//! ```
//!
//! The public C declarations live in `include/xpilot_edge.h`; keep the two in
//! sync (the `header_declares_every_export` test checks it).
//!
//! # Safety conventions
//!
//! * Every function is panic-safe: a Rust panic is caught at the boundary and
//!   reported as an error code / `NULL`, never unwound into C.
//! * Strings are NUL-terminated UTF-8. Output buffers are always
//!   NUL-terminated when `len > 0`.
//! * Handles are not thread-safe against *concurrent* `xpe_stop`/free, but all
//!   `xpe_*` getters may be called from any thread while the edge is running.
//! * Do not call from inside a tokio runtime thread.

#![allow(clippy::missing_safety_doc)]

use crate::{frame, spawn, Config, Running};
use std::collections::HashMap;
use std::ffi::{c_char, c_int, CStr};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;
use tokio::runtime::Runtime;
use tokio_util::sync::CancellationToken;

/// Return codes shared by the `int`-returning functions.
pub const XPE_OK: c_int = 0;
pub const XPE_ERR_ARG: c_int = -1;
pub const XPE_ERR_BUFFER: c_int = -2;
pub const XPE_ERR_PANIC: c_int = -3;
pub const XPE_ERR_FRAME: c_int = -4;

/// Accumulated `KEY=value` settings, using the same names as the sidecar's
/// environment variables (`GAME_HOST`, `GAME_ADDR`, `GAME_PORTS`, `PORT`, ...).
pub struct XpeConfig {
    values: HashMap<String, String>,
}

/// A running embedded edge.
pub struct XpeEdge {
    rt: Runtime,
    running: Running,
}

const VERSION_C: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();

unsafe fn cstr<'a>(p: *const c_char) -> Option<&'a str> {
    if p.is_null() {
        return None;
    }
    // SAFETY: caller passes a NUL-terminated string (documented in the header).
    unsafe { CStr::from_ptr(p) }.to_str().ok()
}

/// Copy `s` into `buf` (`len` bytes), always NUL-terminating. Returns
/// `XPE_ERR_BUFFER` when it does not fit.
unsafe fn write_str(s: &str, buf: *mut c_char, len: usize) -> c_int {
    if buf.is_null() || len == 0 {
        return XPE_ERR_ARG;
    }
    let bytes = s.as_bytes();
    if bytes.len() + 1 > len {
        // SAFETY: len > 0 and buf is writable for len bytes.
        unsafe { *buf = 0 };
        return XPE_ERR_BUFFER;
    }
    // SAFETY: bounds checked above.
    unsafe {
        ptr::copy_nonoverlapping(bytes.as_ptr(), buf as *mut u8, bytes.len());
        *buf.add(bytes.len()) = 0;
    }
    XPE_OK
}

unsafe fn set_err(msg: &str, err: *mut c_char, errlen: usize) {
    if !err.is_null() && errlen > 0 {
        let msg: String = msg.chars().take(errlen.saturating_sub(1)).collect();
        // SAFETY: forwarded caller contract.
        let _ = unsafe { write_str(&msg, err, errlen) };
    }
}

/// Library version (the `xpilot-edge` crate version), NUL-terminated, static.
#[no_mangle]
pub extern "C" fn xpe_version() -> *const c_char {
    VERSION_C.as_ptr() as *const c_char
}

/// Create an empty configuration (all defaults). Free with [`xpe_config_free`].
#[no_mangle]
pub extern "C" fn xpe_config_new() -> *mut XpeConfig {
    Box::into_raw(Box::new(XpeConfig {
        values: HashMap::new(),
    }))
}

/// Free a configuration. `NULL` is a no-op.
#[no_mangle]
pub unsafe extern "C" fn xpe_config_free(cfg: *mut XpeConfig) {
    if !cfg.is_null() {
        // SAFETY: pointer came from xpe_config_new.
        drop(unsafe { Box::from_raw(cfg) });
    }
}

/// Set one setting by its sidecar environment-variable name, e.g.
/// `xpe_config_set(cfg, "GAME_PORTS", "15345,15346")`. Unknown keys are kept
/// and ignored. Validation happens in [`xpe_start`].
#[no_mangle]
pub unsafe extern "C" fn xpe_config_set(
    cfg: *mut XpeConfig,
    key: *const c_char,
    value: *const c_char,
) -> c_int {
    // SAFETY: caller contract.
    let (Some(cfg), Some(k), Some(v)) = (unsafe { cfg.as_mut() }, unsafe { cstr(key) }, unsafe {
        cstr(value)
    }) else {
        return XPE_ERR_ARG;
    };
    if k.is_empty() {
        return XPE_ERR_ARG;
    }
    cfg.values.insert(k.to_string(), v.to_string());
    XPE_OK
}

/// Validate `cfg`, bind TCP+UDP (QUIC) and start serving on background
/// threads. Returns `NULL` on failure and, if `err` is non-NULL, writes a
/// message into it. `cfg` is not consumed.
#[no_mangle]
pub unsafe extern "C" fn xpe_start(
    cfg: *const XpeConfig,
    err: *mut c_char,
    errlen: usize,
) -> *mut XpeEdge {
    // SAFETY: caller contract.
    let Some(cfg) = (unsafe { cfg.as_ref() }) else {
        unsafe { set_err("null config", err, errlen) };
        return ptr::null_mut();
    };
    let res = catch_unwind(AssertUnwindSafe(|| -> anyhow::Result<Box<XpeEdge>> {
        let lookup = |k: &str| cfg.values.get(k).cloned();
        let config = Config::from_lookup(&lookup)?;
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("xpilot-edge")
            .enable_all()
            .build()?;
        let running = rt.block_on(spawn(config, CancellationToken::new()))?;
        Ok(Box::new(XpeEdge { rt, running }))
    }));
    match res {
        Ok(Ok(edge)) => Box::into_raw(edge),
        Ok(Err(e)) => {
            unsafe { set_err(&format!("{e:#}"), err, errlen) };
            ptr::null_mut()
        }
        Err(_) => {
            unsafe { set_err("internal panic in xpe_start", err, errlen) };
            ptr::null_mut()
        }
    }
}

/// TCP/UDP port the edge is bound to (useful when `PORT=0`). `0` for NULL.
#[no_mangle]
pub unsafe extern "C" fn xpe_port(edge: *const XpeEdge) -> u16 {
    // SAFETY: caller contract.
    unsafe { edge.as_ref() }.map_or(0, |e| e.running.port())
}

/// Number of browser sessions currently open. `0` for NULL.
#[no_mangle]
pub unsafe extern "C" fn xpe_session_count(edge: *const XpeEdge) -> usize {
    // SAFETY: caller contract.
    unsafe { edge.as_ref() }.map_or(0, |e| e.running.registry.active())
}

/// Write the current WebTransport certificate hash (standard Base64 of the
/// SHA-256 of the leaf DER, the `serverCertificateHashes` /
/// `transports.certHashSha256` value) into `buf`. 45 bytes (44 + NUL) suffice.
#[no_mangle]
pub unsafe extern "C" fn xpe_cert_hash_b64(
    edge: *const XpeEdge,
    buf: *mut c_char,
    len: usize,
) -> c_int {
    // SAFETY: caller contract.
    let Some(edge) = (unsafe { edge.as_ref() }) else {
        return XPE_ERR_ARG;
    };
    catch_unwind(AssertUnwindSafe(|| unsafe {
        write_str(&edge.running.cert_hash_b64(), buf, len)
    }))
    .unwrap_or(XPE_ERR_PANIC)
}

/// Stop the edge, wait for its tasks (bounded, ~5 s) and free the handle.
/// `NULL` is a no-op. The handle must not be used afterwards.
#[no_mangle]
pub unsafe extern "C" fn xpe_stop(edge: *mut XpeEdge) {
    if edge.is_null() {
        return;
    }
    // SAFETY: pointer came from xpe_start.
    let XpeEdge { rt, running } = *unsafe { Box::from_raw(edge) };
    let _ = catch_unwind(AssertUnwindSafe(move || {
        let _ = rt.block_on(running.stop());
        rt.shutdown_timeout(std::time::Duration::from_secs(2));
    }));
}

/// Parse a client frame `[u16be port][payload]`. On success writes the port
/// and the payload's byte offset (always 2) and returns `XPE_OK`;
/// `XPE_ERR_FRAME` for short, oversized, or port-0 input.
#[no_mangle]
pub unsafe extern "C" fn xpe_frame_split(
    buf: *const u8,
    len: usize,
    max_payload: usize,
    port_out: *mut u16,
    offset_out: *mut usize,
) -> c_int {
    if buf.is_null() || port_out.is_null() || offset_out.is_null() {
        return XPE_ERR_ARG;
    }
    // SAFETY: caller guarantees buf is readable for len bytes.
    let slice = unsafe { std::slice::from_raw_parts(buf, len) };
    match frame::split(slice, max_payload) {
        Some((port, payload)) => {
            // SAFETY: out pointers checked non-null.
            unsafe {
                *port_out = port;
                *offset_out = len - payload.len();
            }
            XPE_OK
        }
        None => XPE_ERR_FRAME,
    }
}

/// Build `[u16be port][payload]` into `out`. Returns the frame length, or `0`
/// when `out_len` is too small or arguments are invalid.
#[no_mangle]
pub unsafe extern "C" fn xpe_frame_prepend(
    port: u16,
    payload: *const u8,
    payload_len: usize,
    out: *mut u8,
    out_len: usize,
) -> usize {
    if out.is_null() || (payload.is_null() && payload_len != 0) {
        return 0;
    }
    let need = payload_len + 2;
    if out_len < need {
        return 0;
    }
    // SAFETY: bounds checked; caller guarantees the buffers are valid.
    unsafe {
        let o = std::slice::from_raw_parts_mut(out, need);
        o[..2].copy_from_slice(&port.to_be_bytes());
        if payload_len != 0 {
            o[2..].copy_from_slice(std::slice::from_raw_parts(payload, payload_len));
        }
    }
    need
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    fn set(cfg: *mut XpeConfig, k: &str, v: &str) {
        let (k, v) = (CString::new(k).unwrap(), CString::new(v).unwrap());
        assert_eq!(
            unsafe { xpe_config_set(cfg, k.as_ptr(), v.as_ptr()) },
            XPE_OK
        );
    }

    #[test]
    fn version_is_nul_terminated_crate_version() {
        let v = unsafe { CStr::from_ptr(xpe_version()) }.to_str().unwrap();
        assert_eq!(v, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn config_rejects_bad_args() {
        let c = CString::new("x").unwrap();
        unsafe {
            assert_eq!(
                xpe_config_set(ptr::null_mut(), c.as_ptr(), c.as_ptr()),
                XPE_ERR_ARG
            );
            let cfg = xpe_config_new();
            assert_eq!(xpe_config_set(cfg, ptr::null(), c.as_ptr()), XPE_ERR_ARG);
            assert_eq!(xpe_config_set(cfg, c.as_ptr(), ptr::null()), XPE_ERR_ARG);
            xpe_config_free(cfg);
        }
    }

    #[test]
    fn start_reports_config_errors() {
        unsafe {
            let cfg = xpe_config_new();
            set(cfg, "GAME_PORTS", "not-a-port");
            let mut err = [0 as c_char; 128];
            let edge = xpe_start(cfg, err.as_mut_ptr(), err.len());
            assert!(edge.is_null());
            let msg = CStr::from_ptr(err.as_ptr()).to_str().unwrap();
            assert!(msg.contains("port"), "unexpected error: {msg}");
            xpe_config_free(cfg);
            assert!(xpe_start(ptr::null(), ptr::null_mut(), 0).is_null());
        }
    }

    #[test]
    fn start_query_stop() {
        unsafe {
            let cfg = xpe_config_new();
            set(cfg, "BIND", "127.0.0.1");
            set(cfg, "PORT", "0");
            set(cfg, "GAME_ADDR", "127.0.0.1");
            set(cfg, "GAME_PORTS", "15345,15346");
            let mut err = [0 as c_char; 256];
            let edge = xpe_start(cfg, err.as_mut_ptr(), err.len());
            assert!(!edge.is_null(), "{:?}", CStr::from_ptr(err.as_ptr()));
            assert_ne!(xpe_port(edge), 0);
            assert_eq!(xpe_session_count(edge), 0);

            let mut hash = [0 as c_char; 45];
            assert_eq!(
                xpe_cert_hash_b64(edge, hash.as_mut_ptr(), hash.len()),
                XPE_OK
            );
            assert_eq!(CStr::from_ptr(hash.as_ptr()).to_bytes().len(), 44);
            let mut small = [0 as c_char; 8];
            assert_eq!(
                xpe_cert_hash_b64(edge, small.as_mut_ptr(), small.len()),
                XPE_ERR_BUFFER
            );
            assert_eq!(small[0], 0);

            xpe_stop(edge);
            xpe_stop(ptr::null_mut());
            xpe_config_free(cfg);
        }
    }

    #[test]
    fn frame_helpers_round_trip() {
        unsafe {
            let payload = [1u8, 2, 3, 4];
            let mut out = [0u8; 6];
            assert_eq!(
                xpe_frame_prepend(15346, payload.as_ptr(), 4, out.as_mut_ptr(), 6),
                6
            );
            assert_eq!(
                xpe_frame_prepend(15346, payload.as_ptr(), 4, out.as_mut_ptr(), 5),
                0
            );
            let (mut port, mut off) = (0u16, 0usize);
            assert_eq!(
                xpe_frame_split(out.as_ptr(), 6, 2048, &mut port, &mut off),
                XPE_OK
            );
            assert_eq!((port, off), (15346, 2));
            // port 0, too short
            let zero = [0u8, 0, 9];
            assert_eq!(
                xpe_frame_split(zero.as_ptr(), 3, 2048, &mut port, &mut off),
                XPE_ERR_FRAME
            );
            assert_eq!(
                xpe_frame_split(out.as_ptr(), 2, 2048, &mut port, &mut off),
                XPE_ERR_FRAME
            );
        }
    }

    #[test]
    fn header_declares_every_export() {
        let header = include_str!("../include/xpilot_edge.h");
        for name in [
            "xpe_version",
            "xpe_config_new",
            "xpe_config_free",
            "xpe_config_set",
            "xpe_start",
            "xpe_port",
            "xpe_session_count",
            "xpe_cert_hash_b64",
            "xpe_stop",
            "xpe_frame_split",
            "xpe_frame_prepend",
        ] {
            assert!(header.contains(name), "header is missing {name}");
        }
    }
}
