// Sysinfo Lua API: cpu_usage, memory
//
// jarvis.sysinfo.cpu_usage() -> f32   (global CPU %, 0..100)
// jarvis.sysinfo.memory()    -> table {total_mb, used_mb, free_mb, percent}

use mlua::{Lua, Table};
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};

pub fn register(lua: &Lua, jarvis: &Table) -> mlua::Result<()> {
    let sysinfo_tbl = lua.create_table()?;

    // jarvis.sysinfo.cpu_usage() — two refreshes with a small sleep for accurate reading
    let cpu_fn = lua.create_function(|_, ()| {
        let mut sys = System::new_with_specifics(
            RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()),
        );
        sys.refresh_cpu_all();
        std::thread::sleep(std::time::Duration::from_millis(200));
        sys.refresh_cpu_all();
        Ok(sys.global_cpu_usage())
    })?;
    sysinfo_tbl.set("cpu_usage", cpu_fn)?;

    // jarvis.sysinfo.memory() -> {total_mb, used_mb, free_mb, percent}
    let mem_fn = lua.create_function(|lua, ()| {
        let mut sys = System::new_with_specifics(
            RefreshKind::nothing().with_memory(MemoryRefreshKind::everything()),
        );
        sys.refresh_memory();
        let total = sys.total_memory() / 1024 / 1024;
        let used = sys.used_memory() / 1024 / 1024;
        let free = total.saturating_sub(used);
        let percent = if total > 0 {
            (used as f64 / total as f64 * 100.0) as u32
        } else {
            0
        };
        let tbl = lua.create_table()?;
        tbl.set("total_mb", total)?;
        tbl.set("used_mb", used)?;
        tbl.set("free_mb", free)?;
        tbl.set("percent", percent)?;
        Ok(tbl)
    })?;
    sysinfo_tbl.set("memory", mem_fn)?;

    jarvis.set("sysinfo", sysinfo_tbl)?;
    Ok(())
}
