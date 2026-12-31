//! Static library entry point for the iOS `.ipa` bundle (`tools/ios/`).
//!
//! `tools/ios/Sources/main.m` calls `studbench_ios_main()` directly before
//! `UIApplicationMain`; `winit 0.30` then invokes `UIApplicationMain` inside
//! `EventLoop::run_app`.

#![cfg(target_os = "ios")]

use std::ffi::c_int;

#[global_allocator]
static ALLOC: studbench_core::profiler::alloc::CountingAlloc =
    studbench_core::profiler::alloc::CountingAlloc;

#[no_mangle]
pub extern "C" fn studbench_ios_main() -> c_int {
    studbench_core::profiler::alloc::CountingAlloc::mark_installed();
    studbench_core::profiler::set_build(option_env!("STUDBENCH_GIT_SHA").unwrap_or(""));
    studbench_core::diagnostics::init();
    studbench_core::android_telemetry::init(
        env!("CARGO_PKG_VERSION"),
        option_env!("STUDBENCH_GIT_SHA").or(option_env!("STUDBENCH_GIT")),
    );
    studbench_core::thermal::init();
    log::info!(
        target: "studbench::ios",
        "Starting Studbench iOS (sid={})",
        studbench_core::android_telemetry::session_id(),
    );
    match studbench::run() {
        Ok(()) => {
            log::info!(target: "studbench::ios", "Studbench iOS exited cleanly");
            studbench_core::android_telemetry::flush_now();
            0
        }
        Err(error) => {
            log::error!(target: "studbench::ios", "Studbench iOS startup or event loop failed: {error}");
            studbench_core::android_telemetry::flush_now();
            let mut body = format!("Studbench could not start:\n\n{error}");
            if let Some(log_path) = studbench_core::diagnostics::path() {
                body.push_str(&format!("\n\nDiagnostic log:\n{}", log_path.display()));
            }
            studbench_core::ios_ffi::alert("Studbench failed to start", &body);
            1
        }
    }
}
