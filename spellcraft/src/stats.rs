//! Server usage numbers for the `/debug stat` toggles: bandwidth, packets,
//! CPU, and memory. Sampled once a second.

use std::sync::atomic::Ordering;
use std::time::Instant;

/// The names `/debug stat` accepts, in the order they're shown.
pub const NAMES: &[&str] = &["bandwidth", "packets", "cpu", "memory"];

/// Linux counts CPU time in clock ticks, at 100 a second.
const CLOCK_TICKS_PER_SEC: f64 = 100.0;

/// One second's numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub out_kib_per_s: f64,
    pub in_kib_per_s: f64,
    pub packets_per_s: f64,
    pub cpu_percent: f64,
    pub memory_mib: f64,
}

/// Works out rates from the counters since the last sample.
pub struct Sampler {
    at: Instant,
    bytes_out: u64,
    bytes_in: u64,
    packets: u64,
    cpu_ticks: u64,
}

impl Sampler {
    pub fn new() -> Self {
        Self {
            at: Instant::now(),
            bytes_out: 0,
            bytes_in: 0,
            packets: 0,
            cpu_ticks: cpu_ticks().unwrap_or(0),
        }
    }

    pub fn sample(&mut self) -> Snapshot {
        let now = Instant::now();
        let secs = now.duration_since(self.at).as_secs_f64().max(1e-9);
        let out = incantation::BYTES_OUT.load(Ordering::Relaxed);
        let inbound = incantation::BYTES_IN.load(Ordering::Relaxed);
        let packets = incantation::PACKETS_OUT.load(Ordering::Relaxed);
        let ticks = cpu_ticks().unwrap_or(self.cpu_ticks);
        let snap = Snapshot {
            out_kib_per_s: (out - self.bytes_out) as f64 / 1024.0 / secs,
            in_kib_per_s: (inbound - self.bytes_in) as f64 / 1024.0 / secs,
            packets_per_s: (packets - self.packets) as f64 / secs,
            cpu_percent: (ticks - self.cpu_ticks) as f64 / CLOCK_TICKS_PER_SEC / secs * 100.0,
            memory_mib: memory_kib().unwrap_or(0) as f64 / 1024.0,
        };
        self.at = now;
        self.bytes_out = out;
        self.bytes_in = inbound;
        self.packets = packets;
        self.cpu_ticks = ticks;
        snap
    }
}

/// Utime plus stime from a `/proc/<pid>/stat` line, in clock ticks.
pub fn parse_cpu_ticks(stat: &str) -> Option<u64> {
    // The command name is in brackets and can hold spaces, so split after the last ')'.
    let rest = stat.rsplit_once(')')?.1;
    let fields: Vec<&str> = rest.split_whitespace().collect();
    // After the name, the first field is the state (field 3), so utime (14) is 11 and stime (15) is 12.
    let utime: u64 = fields.get(11)?.parse().ok()?;
    let stime: u64 = fields.get(12)?.parse().ok()?;
    Some(utime + stime)
}

/// Resident memory in KiB from a `/proc/<pid>/status` file.
pub fn parse_memory_kib(status: &str) -> Option<u64> {
    status.lines().find(|l| l.starts_with("VmRSS:"))?.split_whitespace().nth(1)?.parse().ok()
}

fn cpu_ticks() -> Option<u64> {
    parse_cpu_ticks(&std::fs::read_to_string("/proc/self/stat").ok()?)
}

fn memory_kib() -> Option<u64> {
    parse_memory_kib(&std::fs::read_to_string("/proc/self/status").ok()?)
}

/// The action-bar line for the chosen stats, in the order of `NAMES`.
pub fn format(snap: &Snapshot, chosen: &[String]) -> String {
    NAMES
        .iter()
        .filter(|n| chosen.iter().any(|c| c == *n))
        .map(|name| match *name {
            "bandwidth" => format!("out {:.1} KiB/s, in {:.1} KiB/s", snap.out_kib_per_s, snap.in_kib_per_s),
            "packets" => format!("{:.0} packets/s", snap.packets_per_s),
            "cpu" => format!("CPU {:.1}%", snap.cpu_percent),
            _ => format!("RAM {:.0} MiB", snap.memory_mib),
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_ticks_come_from_utime_and_stime() {
        // A stat line with a name that has a space and a bracket in it.
        let line = "4242 (spell craft) S 1 4242 4242 0 -1 4194560 100 0 0 0 250 75 0 0 20 0 9 0 1 1 1 1";
        assert_eq!(parse_cpu_ticks(line), Some(325));
    }

    #[test]
    fn memory_is_the_resident_size_in_kib() {
        let status = "Name:\tspellcraft\nVmPeak:\t  900 kB\nVmRSS:\t   2048 kB\nThreads:\t4\n";
        assert_eq!(parse_memory_kib(status), Some(2048));
    }

    #[test]
    fn format_lists_only_the_chosen_stats_in_order() {
        let snap = Snapshot { out_kib_per_s: 12.34, in_kib_per_s: 1.0, packets_per_s: 40.0, cpu_percent: 7.5, memory_mib: 120.4 };
        let chosen = vec!["memory".to_string(), "bandwidth".to_string()];
        assert_eq!(format(&snap, &chosen), "out 12.3 KiB/s, in 1.0 KiB/s | RAM 120 MiB");
        assert_eq!(format(&snap, &[]), "");
    }
}
