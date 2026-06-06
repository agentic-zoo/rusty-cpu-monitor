use std::collections::HashMap;
use std::thread;
use std::time::Duration;

use sysinfo::{Components, System};

use crate::shared::{
    CpuReading, MemoryReading, ProcessGroup, ProcessMemEntry, ProcessMemReading, SharedStateRef,
    TemperatureReading,
};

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

            let process_mem = read_process_memory();

            if let Ok(mut locked) = state.lock() {
                locked.push_cpu_sample(global_usage);
                locked.latest_cpu = Some(cpu_reading);
                locked.latest_memory = Some(memory_reading);
                locked.latest_temps = Some(temp_reading);
                locked.latest_process_mem = Some(process_mem);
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

fn read_process_memory() -> ProcessMemReading {
    use std::os::unix::fs::MetadataExt;
    let my_pid = std::process::id();
    let my_uid = std::fs::metadata("/proc/self")
        .map(|m| m.uid())
        .unwrap_or(u32::MAX);
    let mut entries: Vec<ProcessMemEntry> = Vec::new();

    let proc_dir = match std::fs::read_dir("/proc") {
        Ok(d) => d,
        Err(_) => {
            return ProcessMemReading {
                groups: Vec::new(),
                total_sampled_pss: 0,
            }
        }
    };

    for entry in proc_dir.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        let pid: u32 = match name_str.parse() {
            Ok(p) => p,
            Err(_) => continue,
        };

        if pid == my_pid {
            continue;
        }

        let proc_path = format!("/proc/{}", pid);

        // Check ownership via stat
        let meta = match std::fs::metadata(&proc_path) {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.uid() != my_uid {
            continue;
        }

        // Read comm
        let comm = match std::fs::read_to_string(format!("{}/comm", proc_path)) {
            Ok(c) => c.trim().to_string(),
            Err(_) => continue,
        };

        // Try PSS from smaps_rollup
        let (pss_bytes, rss_bytes, used_pss) =
            if let Ok(content) = std::fs::read_to_string(format!("{}/smaps_rollup", proc_path)) {
                let pss_kb = parse_proc_field(&content, "Pss:");
                let rss_kb = parse_proc_field(&content, "Rss:");
                if pss_kb > 0 {
                    (pss_kb * 1024, rss_kb * 1024, true)
                } else {
                    // PSS is 0, try RSS from status as fallback
                    let rss = read_vmrss_from_status(&proc_path);
                    (rss, rss, false)
                }
            } else {
                // smaps_rollup not readable, fall back to VmRSS from status
                let rss = read_vmrss_from_status(&proc_path);
                if rss == 0 {
                    continue; // kernel thread, skip
                }
                (rss, rss, false)
            };

        if pss_bytes == 0 {
            continue;
        }

        entries.push(ProcessMemEntry {
            comm,
            pid,
            pss_bytes,
            rss_bytes,
            used_pss,
        });
    }

    // Group by comm
    let mut groups_map: HashMap<String, Vec<ProcessMemEntry>> = HashMap::new();
    for entry in entries {
        groups_map
            .entry(entry.comm.clone())
            .or_default()
            .push(entry);
    }

    let mut groups: Vec<ProcessGroup> = groups_map
        .into_iter()
        .map(|(comm, mut procs)| {
            procs.sort_by(|a, b| b.pss_bytes.cmp(&a.pss_bytes));
            let total_pss = procs.iter().map(|p| p.pss_bytes).sum();
            ProcessGroup {
                comm,
                total_pss,
                processes: procs,
            }
        })
        .collect();

    groups.sort_by(|a, b| b.total_pss.cmp(&a.total_pss));
    groups.truncate(10);

    let total_sampled_pss = groups.iter().map(|g| g.total_pss).sum();

    ProcessMemReading {
        groups,
        total_sampled_pss,
    }
}

fn parse_proc_field(content: &str, field: &str) -> u64 {
    for line in content.lines() {
        if line.starts_with(field) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 2 {
                return parts[1].parse().unwrap_or(0);
            }
        }
    }
    0
}

fn read_vmrss_from_status(proc_path: &str) -> u64 {
    match std::fs::read_to_string(format!("{}/status", proc_path)) {
        Ok(content) => parse_proc_field(&content, "VmRSS:") * 1024,
        Err(_) => 0,
    }
}

pub fn detect_cores() -> (usize, usize) {
    let sys = System::new_all();
    let physical = System::physical_core_count().unwrap_or(1);
    let logical = sys.cpus().len().max(1);
    (physical, logical)
}
