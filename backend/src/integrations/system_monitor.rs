use crate::{
    domain::{CapabilityKind, CapabilityValue},
    integrations::ObservedCapability,
};
use std::{path::Path, time::Duration};
use sysinfo::{Disks, System};

pub struct SystemMonitor {
    system: System,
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
        }
    }

    pub async fn sample(&mut self, disk_path: &Path) -> Vec<ObservedCapability> {
        self.system.refresh_memory();
        self.system.refresh_cpu_usage();
        tokio::time::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL).await;
        self.system.refresh_cpu_usage();

        let total_memory = self.system.total_memory();
        let memory_percent = if total_memory == 0 {
            0.0
        } else {
            self.system.used_memory() as f64 / total_memory as f64 * 100.0
        };
        let mut values = vec![
            percentage(
                CapabilityKind::CpuUsage,
                self.system.global_cpu_usage().into(),
            ),
            percentage(CapabilityKind::MemoryUsage, memory_percent),
            number(CapabilityKind::Uptime, System::uptime() as f64, "s"),
            number(
                CapabilityKind::LoadAverage,
                System::load_average().one,
                "load",
            ),
        ];

        let disks = Disks::new_with_refreshed_list();
        if let Some(disk) = disks
            .iter()
            .filter(|disk| disk_path.starts_with(disk.mount_point()))
            .max_by_key(|disk| disk.mount_point().components().count())
        {
            let total = disk.total_space();
            if total > 0 {
                let used = total.saturating_sub(disk.available_space());
                values.push(percentage(
                    CapabilityKind::DiskUsage,
                    used as f64 / total as f64 * 100.0,
                ));
            }
        }
        values
    }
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
}
