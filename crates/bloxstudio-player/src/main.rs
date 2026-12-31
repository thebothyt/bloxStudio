#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[global_allocator]
static ALLOC: bloxstudio_core::profiler::alloc::CountingAlloc = bloxstudio_core::profiler::alloc::CountingAlloc;

fn main() -> eframe::Result<()> {
    bloxstudio_core::profiler::alloc::CountingAlloc::mark_installed();
    bloxstudio_player::player_app::run()
}
