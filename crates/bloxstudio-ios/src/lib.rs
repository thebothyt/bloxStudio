//! Static library entry point for the iOS `.ipa` bundle (`tools/ios/`).
//!
//! `tools/ios/Sources/main.m` calls `bloxstudio_ios_main()` directly before
//! `UIApplicationMain`; `winit 0.30` then invokes `UIApplicationMain` inside
//! `EventLoop::run_app`.

#![cfg(target_os = "ios")]

use std::ffi::c_int;

#[global_allocator]
static ALLOC: bloxstudio_core::profiler::alloc::CountingAlloc =
    bloxstudio_core::profiler::alloc::CountingAlloc;

#[no_mangle]
pub extern "C" fn bloxstudio_ios_main() -> c_int {
    bloxstudio_core::profiler::alloc::CountingAlloc::mark_installed();
    bloxstudio_core::profiler::set_build(option_env!("BLOXSTUDIO_GIT_SHA").unwrap_or(""));
    bloxstudio_core::diagnostics::init();
    bloxstudio_core::android_telemetry::init(
        env!("CARGO_PKG_VERSION"),
        option_env!("BLOXSTUDIO_GIT_SHA").or(option_env!("BLOXSTUDIO_GIT")),
    );
    bloxstudio_core::thermal::init();
    log::info!(
        target: "bloxstudio::ios",
        "Starting BloxStudio iOS (sid={})",
        bloxstudio_core::android_telemetry::session_id(),
    );
    match bloxstudio::run() {
        Ok(()) => {
            log::info!(target: "bloxstudio::ios", "BloxStudio iOS exited cleanly");
            bloxstudio_core::android_telemetry::flush_now();
            0
        }
        Err(error) => {
            log::error!(target: "bloxstudio::ios", "BloxStudio iOS startup or event loop failed: {error}");
            bloxstudio_core::android_telemetry::flush_now();
            let mut body = format!("BloxStudio could not start:\n\n{error}");
            if let Some(log_path) = bloxstudio_core::diagnostics::path() {
                body.push_str(&format!("\n\nDiagnostic log:\n{}", log_path.display()));
            }
            bloxstudio_core::ios_ffi::alert("BloxStudio failed to start", &body);
            1
        }
    }
}
