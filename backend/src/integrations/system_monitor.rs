use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use std::{path::Path, time::Duration};
use sysinfo::{Disks, Pid, ProcessRefreshKind, ProcessesToUpdate, System, get_current_pid};

const HAVEN_CPU_USAGE: &str = "Haven process CPU usage";
const HAVEN_MEMORY_USAGE: &str = "Haven process memory usage";
const HAVEN_RESIDENT_MEMORY: &str = "Haven resident memory";
const HAVEN_PROCESS_UPTIME: &str = "Haven process uptime";
const HOST_CPU_USAGE: &str = "Host CPU usage";
const HOST_MEMORY_USAGE: &str = "Host memory usage";
const HOST_MEMORY_USED: &str = "Host memory used";
const HOST_MEMORY_TOTAL: &str = "Host memory total";
const HOST_UPTIME: &str = "Host uptime";
const BYTES_PER_MEBIBYTE: f64 = 1_048_576.0;

pub struct SystemMonitor {
    system: System,
    current_pid: Option<Pid>,
}

impl Default for SystemMonitor {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemMonitor {
    pub fn new() -> Self {
        Self {
            system: System::new(),
            current_pid: get_current_pid().ok(),
        }
    }

    pub async fn sample(&mut self, disk_path: &Path) -> Vec<ObservedCapability> {
        self.system.refresh_memory();
        self.system.refresh_cpu_usage();
        self.refresh_current_process();
        tokio::time::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL).await;
        self.system.refresh_cpu_usage();
        self.refresh_current_process();

        let total_memory = self.system.total_memory();
        let mut values = host_observations(&self.system, total_memory);
        values.extend(process_observations(
            &self.system,
            self.current_pid,
            total_memory,
        ));
        values.extend(disk_observation(disk_path));
        values
    }

    fn refresh_current_process(&mut self) {
        let Some(pid) = self.current_pid else {
            return;
        };
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[pid]),
            true,
            ProcessRefreshKind::nothing().with_cpu().with_memory(),
        );
    }
}

fn host_observations(system: &System, total_memory: u64) -> Vec<ObservedCapability> {
    vec![
        named_percentage(
            HOST_CPU_USAGE,
            CapabilityKind::CpuUsage,
            system.global_cpu_usage().into(),
        ),
        named_percentage(
            HOST_MEMORY_USAGE,
            CapabilityKind::MemoryUsage,
            memory_percent(system.used_memory(), total_memory),
        ),
        named_number(
            HOST_UPTIME,
            CapabilityKind::Uptime,
            System::uptime() as f64,
            "s",
        ),
        number(
            CapabilityKind::LoadAverage,
            System::load_average().one,
            "load",
        ),
        named_number(
            HOST_MEMORY_USED,
            CapabilityKind::DataSize,
            mebibytes(system.used_memory()),
            "MiB",
        ),
        named_number(
            HOST_MEMORY_TOTAL,
            CapabilityKind::DataSize,
            mebibytes(total_memory),
            "MiB",
        ),
    ]
}

fn process_observations(
    system: &System,
    current_pid: Option<Pid>,
    total_memory: u64,
) -> Vec<ObservedCapability> {
    let Some(process) = current_pid.and_then(|pid| system.process(pid)) else {
        return vec![];
    };
    let resident_memory = process.memory();
    vec![
        named_percentage(
            HAVEN_CPU_USAGE,
            CapabilityKind::CpuUsage,
            normalized_process_cpu(process.cpu_usage(), system.cpus().len()),
        ),
        named_percentage(
            HAVEN_MEMORY_USAGE,
            CapabilityKind::MemoryUsage,
            memory_percent(resident_memory, total_memory),
        ),
        named_number(
            HAVEN_RESIDENT_MEMORY,
            CapabilityKind::DataSize,
            mebibytes(resident_memory),
            "MiB",
        ),
        named_number(
            HAVEN_PROCESS_UPTIME,
            CapabilityKind::Uptime,
            process.run_time() as f64,
            "s",
        ),
    ]
}

fn disk_observation(disk_path: &Path) -> Option<ObservedCapability> {
    let disks = Disks::new_with_refreshed_list();
    let disk = disks
        .iter()
        .filter(|disk| disk_path.starts_with(disk.mount_point()))
        .max_by_key(|disk| disk.mount_point().components().count())?;
    let total = disk.total_space();
    (total > 0).then(|| {
        let used = total.saturating_sub(disk.available_space());
        percentage(
            CapabilityKind::DiskUsage,
            used as f64 / total as f64 * 100.0,
        )
    })
}

fn memory_percent(used: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        used as f64 / total as f64 * 100.0
    }
}

fn normalized_process_cpu(cpu_usage: f32, cpu_count: usize) -> f64 {
    f64::from(cpu_usage) / cpu_count.max(1) as f64
}

fn mebibytes(bytes: u64) -> f64 {
    bytes as f64 / BYTES_PER_MEBIBYTE
}

fn percentage(kind: CapabilityKind, value: f64) -> ObservedCapability {
    number(kind, value.clamp(0.0, 100.0), "%")
}

fn number(kind: CapabilityKind, value: f64, unit: &str) -> ObservedCapability {
    ObservedCapability {
        name: None,
        kind,
        value: CapabilityValue::Number(value),
        unit: Some(unit.into()),
        writable: false,
        options: vec![],
    }
}

fn named_percentage(name: &str, kind: CapabilityKind, value: f64) -> ObservedCapability {
    let mut observation = percentage(kind, value);
    observation.name = Some(name.into());
    observation
}

fn named_number(name: &str, kind: CapabilityKind, value: f64, unit: &str) -> ObservedCapability {
    let mut observation = number(kind, value, unit);
    observation.name = Some(name.into());
    observation
}

pub fn polling_delay(seconds: u64) -> Duration {
    Duration::from_secs(seconds.max(5))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentages_are_bounded() {
        let low = percentage(CapabilityKind::CpuUsage, -1.0);
        let high = percentage(CapabilityKind::MemoryUsage, 140.0);
        assert_eq!(low.value, CapabilityValue::Number(0.0));
        assert_eq!(high.value, CapabilityValue::Number(100.0));
    }

    #[test]
    fn polling_never_spins() {
        assert_eq!(polling_delay(0), Duration::from_secs(5));
    }

    #[test]
    fn process_cpu_is_reported_as_a_share_of_the_whole_machine() {
        assert_eq!(normalized_process_cpu(250.0, 4), 62.5);
        assert_eq!(normalized_process_cpu(50.0, 0), 50.0);
    }

    #[test]
    fn memory_helpers_use_resident_bytes_and_handle_an_empty_host() {
        assert_eq!(mebibytes(10 * 1_048_576), 10.0);
        assert_eq!(memory_percent(2, 8), 25.0);
        assert_eq!(memory_percent(2, 0), 0.0);
    }

    #[test]
    fn named_process_readings_are_distinct_from_host_readings() {
        let host_cpu = named_percentage(HOST_CPU_USAGE, CapabilityKind::CpuUsage, 42.0);
        let process_cpu = named_percentage(HAVEN_CPU_USAGE, CapabilityKind::CpuUsage, 12.5);
        let resident_memory = named_number(
            HAVEN_RESIDENT_MEMORY,
            CapabilityKind::DataSize,
            128.0,
            "MiB",
        );

        assert_eq!(host_cpu.name.as_deref(), Some(HOST_CPU_USAGE));
        assert_ne!(host_cpu.name, process_cpu.name);
        assert_eq!(process_cpu.name.as_deref(), Some(HAVEN_CPU_USAGE));
        assert_eq!(process_cpu.value, CapabilityValue::Number(12.5));
        assert_eq!(resident_memory.name.as_deref(), Some(HAVEN_RESIDENT_MEMORY));
        assert_eq!(resident_memory.unit.as_deref(), Some("MiB"));
    }
}
