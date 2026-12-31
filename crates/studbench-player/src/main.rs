#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[global_allocator]
static ALLOC: studbench_core::profiler::alloc::CountingAlloc = studbench_core::profiler::alloc::CountingAlloc;

fn main() -> eframe::Result<()> {
    studbench_core::profiler::alloc::CountingAlloc::mark_installed();
    studbench_player::player_app::run()
}
