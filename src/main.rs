use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};
use std::thread;
use std::time::Duration;

fn main() {
    let mut sys = System::new();

    let memory_limit_bytes: u64 = 1024 * 1024 * 1024;
    let target_process = "com.macos.nordvpn.shield";

    println!("Monitoring {}...", target_process);

    let memory_only_refresh = ProcessRefreshKind::nothing().with_memory();

    loop {
        sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            memory_only_refresh
        );

        for (_pid, process) in sys.processes() {
            let safe_name = process.name().to_str().unwrap_or("");

            if safe_name.to_lowercase().contains("nordvpn.macos.shield") {
                let mem_usage = process.memory();

                if mem_usage > memory_limit_bytes {
                    println!("Memory limit exceeded ({} bytes). Killing process...", mem_usage);
                    process.kill();
                }
            }
        }

        thread::sleep(Duration::from_secs(10));
    }
}