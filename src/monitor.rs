use std::thread;
use std::time::Duration;

use sysinfo::{Components, System};

use crate::shared::{CpuReading, MemoryReading, SharedStateRef, TemperatureReading};

pub fn spawn_monitor(state: SharedStateRef) {
    thread::spawn(move || {
        let mut sys = System::new();
        let mut components = Components::new_with_refreshed_list();

        // First reading is always 0 — discard it
        sys.refresh_cpu_all();
        thread::sleep(Duration::from_secs(1));

        loop {
            sys.refresh_cpu_all();
            sys.refresh_memory();
            components.refresh(true);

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

            let temp_reading = read_temperatures(&components);

            if let Ok(mut locked) = state.lock() {
                locked.push_cpu_sample(global_usage);
                locked.latest_cpu = Some(cpu_reading);
                locked.latest_memory = Some(memory_reading);
                locked.latest_temps = Some(temp_reading);
            }

            thread::sleep(Duration::from_secs(1));
        }
    });
}

fn read_temperatures(components: &Components) -> TemperatureReading {
    let mut package_temp = None;
    let mut core_temps: Vec<(usize, f32)> = Vec::new();

    for comp in components.iter() {
        let label = comp.label();
        let Some(temp) = comp.temperature() else { continue };

        if label.ends_with("Package id 0") {
            package_temp = Some(temp);
        } else if label.contains("Core ") {
            if let Some(num_str) = label.rsplit("Core ").next() {
                if let Ok(idx) = num_str.parse::<usize>() {
                    core_temps.push((idx, temp));
                }
            }
        }
    }

    core_temps.sort_by_key(|(idx, _)| *idx);

    TemperatureReading {
        package_temp,
        core_temps: core_temps.into_iter().map(|(_, t)| t).collect(),
    }
}

pub fn detect_cores() -> (usize, usize) {
    let sys = System::new_all();
    let physical = System::physical_core_count().unwrap_or(1);
    let logical = sys.cpus().len().max(1);
    (physical, logical)
}
