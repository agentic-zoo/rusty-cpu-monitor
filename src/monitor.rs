use std::thread;
use std::time::Duration;

use sysinfo::System;

use crate::shared::{CpuReading, MemoryReading, SharedStateRef};

pub fn spawn_monitor(state: SharedStateRef) {
    thread::spawn(move || {
        let mut sys = System::new();

        // First reading is always 0 — discard it
        sys.refresh_cpu_all();
        thread::sleep(Duration::from_secs(1));

        loop {
            sys.refresh_cpu_all();
            sys.refresh_memory();

            let global_usage = sys.global_cpu_usage();
            let per_core_usage: Vec<f32> = sys.cpus().iter().map(|c| c.cpu_usage()).collect();

            let cpu_reading = CpuReading {
                global_usage,
                per_core_usage,
            };

            let memory_reading = MemoryReading {
                used_bytes: sys.used_memory(),
                total_bytes: sys.total_memory(),
            };

            if let Ok(mut locked) = state.lock() {
                locked.push_cpu_sample(global_usage);
                locked.latest_cpu = Some(cpu_reading);
                locked.latest_memory = Some(memory_reading);
            }

            thread::sleep(Duration::from_secs(1));
        }
    });
}

pub fn detect_cores() -> (usize, usize) {
    let sys = System::new_all();
    let physical = System::physical_core_count().unwrap_or(1);
    let logical = sys.cpus().len().max(1);
    (physical, logical)
}
