use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub struct CpuReading {
    pub global_usage: f32,
    pub per_core_usage: Vec<f32>,
}

#[derive(Clone, Debug)]
pub struct MemoryReading {
    pub used_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Clone, Debug)]
pub struct ProcessMemEntry {
    pub comm: String,
    pub pid: u32,
    pub pss_bytes: u64,
    pub rss_bytes: u64,
    pub used_pss: bool,
}

#[derive(Clone, Debug)]
pub struct ProcessGroup {
    pub comm: String,
    pub total_pss: u64,
    pub processes: Vec<ProcessMemEntry>,
}

#[derive(Clone, Debug)]
pub struct ProcessMemReading {
    pub groups: Vec<ProcessGroup>,
    pub total_sampled_pss: u64,
}

impl MemoryReading {
    pub fn usage_fraction(&self) -> f64 {
        if self.total_bytes == 0 {
            0.0
        } else {
            self.used_bytes as f64 / self.total_bytes as f64
        }
    }
}

#[derive(Clone, Debug)]
pub struct TemperatureReading {
    pub package_temp: Option<f32>,
    /// Per physical core temps (Core 0, Core 1, ...)
    pub core_temps: Vec<f32>,
}

pub struct SharedState {
    pub cpu_history: VecDeque<f32>,
    pub latest_cpu: Option<CpuReading>,
    pub latest_memory: Option<MemoryReading>,
    pub latest_temps: Option<TemperatureReading>,
    pub latest_process_mem: Option<ProcessMemReading>,
    pub num_physical_cores: usize,
    pub num_logical_cores: usize,
    pub history_length: usize,
}

impl SharedState {
    pub fn new(num_physical_cores: usize, num_logical_cores: usize) -> Self {
        let history_length = 60;
        Self {
            cpu_history: VecDeque::with_capacity(history_length),
            latest_cpu: None,
            latest_memory: None,
            latest_temps: None,
            latest_process_mem: None,
            num_physical_cores,
            num_logical_cores,
            history_length,
        }
    }

    pub fn push_cpu_sample(&mut self, usage: f32) {
        while self.cpu_history.len() >= self.history_length {
            self.cpu_history.pop_front();
        }
        self.cpu_history.push_back(usage);
    }

    pub fn set_history_length(&mut self, len: usize) {
        self.history_length = len.clamp(10, 600);
        while self.cpu_history.len() > self.history_length {
            self.cpu_history.pop_front();
        }
    }
}

/// Snapshot of shared state for UI thread (no Mutex needed)
#[derive(Clone, Debug)]
pub struct UiSnapshot {
    pub cpu_history: Vec<f32>,
    pub latest_cpu: Option<CpuReading>,
    pub latest_memory: Option<MemoryReading>,
    pub latest_temps: Option<TemperatureReading>,
    pub latest_process_mem: Option<ProcessMemReading>,
    pub num_physical_cores: usize,
    pub num_logical_cores: usize,
    pub history_length: usize,
}

impl UiSnapshot {
    pub fn from_shared(state: &SharedState) -> Self {
        Self {
            cpu_history: state.cpu_history.iter().copied().collect(),
            latest_cpu: state.latest_cpu.clone(),
            latest_memory: state.latest_memory.clone(),
            latest_temps: state.latest_temps.clone(),
            latest_process_mem: state.latest_process_mem.clone(),
            num_physical_cores: state.num_physical_cores,
            num_logical_cores: state.num_logical_cores,
            history_length: state.history_length,
        }
    }

    pub fn empty() -> Self {
        Self {
            cpu_history: Vec::new(),
            latest_cpu: None,
            latest_memory: None,
            latest_temps: None,
            latest_process_mem: None,
            num_physical_cores: 0,
            num_logical_cores: 0,
            history_length: 60,
        }
    }
}

pub type SharedStateRef = Arc<Mutex<SharedState>>;
