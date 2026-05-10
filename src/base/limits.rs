use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;

use crate::base::constants::BYTES_PER_GIB;
use crate::base::parameter::Configuration;
use crate::base::step::HaltReason;
use crate::base::util::Timers;

#[derive(Serialize, Clone, Debug)]
pub struct RunLimits {
    pub mem_limit_gb: Option<f64>,
    pub time_limit_sec: Option<f64>,

    pub period: usize,
}

impl RunLimits {
    pub fn from_config(base_config: &Configuration) -> Self {
        let mem_gb_in = base_config.f64("mem-limit-gb");
        let time_sec_in = base_config.f64("time-limit-sec");

        let mem_limit_gb = if mem_gb_in > 0.0 {
            Some(mem_gb_in)
        } else {
            detect_total_mem_bytes()
                .map(|total| total.saturating_sub(1 << 30) as f64 / BYTES_PER_GIB)
        };
        let time_limit_sec = if time_sec_in > 0.0 {
            Some(time_sec_in)
        } else {
            None
        };
        let period = base_config
            .u64("limit-check-period")
            .try_into()
            .expect("usize must be at least as large as u64");
        Self {
            mem_limit_gb,
            time_limit_sec,
            period,
        }
    }

    fn mem_limit_bytes(&self) -> Option<u64> {
        self.mem_limit_gb.map(|gb| (gb * BYTES_PER_GIB) as u64)
    }

    pub fn check(&self, timers: &Timers, caught_interrupt: &AtomicBool) -> Option<HaltReason> {
        if caught_interrupt.load(Ordering::Relaxed) {
            return Some(HaltReason::Other(
                "interrupted (SIGINT/SIGTERM/SIGHUP)".to_string(),
            ));
        }
        if let Some(limit_bytes) = self.mem_limit_bytes()
            && let Some(rss) = current_max_rss_bytes()
            && rss >= limit_bytes
        {
            return Some(HaltReason::MemLimitExceeded {
                rss_bytes: rss,
                limit_bytes,
            });
        }
        if let Some(limit) = self.time_limit_sec {
            let wall = timers.query().wall_sec;
            if wall >= limit {
                return Some(HaltReason::TimeLimitExceeded {
                    wall_sec: wall,
                    limit_sec: limit,
                });
            }
        }
        None
    }
}

impl std::fmt::Display for RunLimits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mem = self
            .mem_limit_gb
            .map(|gb| format!("{gb:.3} GiB"))
            .unwrap_or_else(|| "none".into());
        let time = self
            .time_limit_sec
            .map(|s| format!("{s:.3}s"))
            .unwrap_or_else(|| "none".into());
        write!(f, "mem={mem}, time={time}")
    }
}

pub fn current_max_rss_bytes() -> Option<u64> {
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    let ret = unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) };
    if ret != 0 {
        return None;
    }
    Some((usage.ru_maxrss as u64).saturating_mul(1024))
}

pub fn detect_total_mem_bytes() -> Option<u64> {
    let page_size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    let phys_pages = unsafe { libc::sysconf(libc::_SC_PHYS_PAGES) };
    if page_size <= 0 || phys_pages <= 0 {
        return None;
    }
    Some((page_size as u64).saturating_mul(phys_pages as u64))
}
