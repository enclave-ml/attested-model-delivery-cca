//! The realm payload. The guest kernel starts it as `/init`, the only program in the
//! realm. It attests the realm, receives the encrypted model, and answers prompts with
//! llama.cpp. The host talks to it over vsock.

// The entry point is left out of test builds, which leaves most code unused there.
#![cfg_attr(test, allow(dead_code))]

#[macro_use]
mod log;
mod cca;
mod delivery;
mod engine;
mod init;
mod llama;
mod messages;
mod server;
mod storage;

/// Entry point. `/init` must never return, so at the end the realm powers off.
#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn main() -> std::ffi::c_int {
    match std::panic::catch_unwind(server::run) {
        Ok(Ok(())) => {}
        Ok(Err(message)) => error!("{message}"),
        Err(_) => error!("Payload panicked"),
    }
    unsafe { libc::reboot(libc::RB_POWER_OFF) }
}
