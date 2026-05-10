use serde::Serialize;

use crate::base::{
    constants::BYTES_PER_MIB,
    limits::RunLimits,
    parameter::Configuration,
    step::HaltReason,
    util::{OneCounter, OneTimerResult},
};

pub struct TimerResults {
    pub overall: OneTimerResult,
    pub alg_init: OneTimerResult,
}

impl TimerResults {
    pub fn new_with(overall: OneTimerResult, alg_init: OneTimerResult) -> Self {
        Self { overall, alg_init }
    }
}

pub struct Counters {
    pub gens: OneCounter,
    pub exps: OneCounter,
}

impl Counters {
    pub fn new() -> Self {
        Self {
            gens: OneCounter::new(),
            exps: OneCounter::new(),
        }
    }
    pub fn _new_with(generations: usize, expansions: usize) -> Self {
        Self {
            gens: OneCounter::_new_with(generations),
            exps: OneCounter::_new_with(expansions),
        }
    }
    pub fn reset(&mut self) {
        self.gens.reset();
        self.exps.reset();
    }
    pub fn report(&self) -> GensExpsCounts {
        GensExpsCounts {
            gens: self.gens.get(),
            exps: self.exps.get(),
        }
    }
}

pub struct GensExpsCounts {
    pub gens: usize,
    pub exps: usize,
}

#[derive(Serialize)]
pub struct SearchResult {
    halt_reason: HaltReason,
    initial_d: f64,
    initial_h: f64,
    solution_length: Option<usize>,
    solution_cost: Option<f64>,
    expansions: usize,
    generations: usize,
    overall_wall_sec: f64,
    overall_cpu_sec: f64,

    overall_cpu_time_valid: bool,
    alg_init_wall_sec: f64,
    alg_init_cpu_sec: f64,
    alg_init_cpu_time_valid: bool,
    search_cpu_sec_calculated: f64,
    search_wall_sec_calculated: f64,
    exp_rate: usize,
    max_rss_mb: Option<f64>,

    aux: serde_json::Value,
}

impl SearchResult {
    pub fn new(
        halt_reason: HaltReason,
        d_h: (f64, f64),
        solution: Option<Solution>,
        counters: Counters,
        tr: TimerResults,
        max_rss_bytes: Option<u64>,
        aux: Option<serde_json::Value>,
    ) -> Self {

        fn check_cpu_time_valid(tr: &OneTimerResult) -> bool {
            let time_delta = (tr.cpu_sec - tr.wall_sec).abs();

            time_delta < 0.01 * tr.cpu_sec
                || time_delta < 0.01 * tr.wall_sec
                || (tr.cpu_sec < 0.1 && tr.wall_sec < 0.1)
        }
        let cpu_time_valid = check_cpu_time_valid(&tr.overall);
        let alg_init_cpu_time_valid = check_cpu_time_valid(&tr.alg_init);
        let exp_rate: usize = (counters.exps.get() as f64 / tr.overall.wall_sec) as usize;
        let searching_cpu_sec_calculated = tr.overall.cpu_sec - tr.alg_init.cpu_sec;
        let searching_wall_sec_calculated = tr.overall.wall_sec - tr.alg_init.wall_sec;
        let max_rss_mb = max_rss_bytes.map(|bytes| bytes as f64 / BYTES_PER_MIB);

        Self {
            halt_reason,
            initial_d: d_h.0,
            initial_h: d_h.1,
            solution_length: solution.as_ref().map(|s| s.length),
            solution_cost: solution.map(|s| s.cost),
            expansions: counters.exps.get(),
            generations: counters.gens.get(),
            overall_wall_sec: tr.overall.wall_sec,
            overall_cpu_sec: tr.overall.cpu_sec,
            overall_cpu_time_valid: cpu_time_valid,
            alg_init_wall_sec: tr.alg_init.wall_sec,
            alg_init_cpu_sec: tr.alg_init.cpu_sec,
            alg_init_cpu_time_valid,
            search_cpu_sec_calculated: searching_cpu_sec_calculated,
            search_wall_sec_calculated: searching_wall_sec_calculated,
            exp_rate,
            max_rss_mb,
            aux: aux.unwrap_or(serde_json::Value::Null),
        }
    }
}

impl std::fmt::Display for SearchResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "  halt reason: {}", self.halt_reason)?;
        writeln!(
            f,
            "  solution length: {}",
            if let Some(inner) = self.solution_length.map(|l| l.to_string()) {
                inner.to_string()
            } else {
                "null".to_string()
            }
        )?;
        writeln!(
            f,
            "  solution cost: {}",
            if let Some(inner) = self.solution_cost.map(|l| l.to_string()) {
                inner.to_string()
            } else {
                "null".to_string()
            }
        )?;
        writeln!(f, "  expansions: {}", self.expansions)?;
        writeln!(f, "  generations: {}", self.generations)?;
        writeln!(f, "  wall sec: {}", self.overall_wall_sec)?;
        writeln!(f, "  overall cpu sec: {}", self.overall_cpu_sec)?;
        writeln!(
            f,
            "  overall cpu time valid: {}",
            self.overall_cpu_time_valid
        )?;
        writeln!(f, "  alg init wall sec: {}", self.alg_init_wall_sec)?;
        writeln!(f, "  alg init cpu sec: {}", self.alg_init_cpu_sec)?;
        writeln!(
            f,
            "  alg init cpu time valid: {}",
            self.alg_init_cpu_time_valid
        )?;
        writeln!(
            f,
            "  search cpu sec (calculated): {}",
            self.search_cpu_sec_calculated
        )?;
        writeln!(
            f,
            "  search cpu time valid (calculated): {}",
            self.search_wall_sec_calculated
        )?;
        writeln!(f, "  expansion rate: {}", self.exp_rate)?;
        if let Some(mrssmb) = self.max_rss_mb {
            write!(f, "  max rss mb: {}", mrssmb)?
        }
        if self.aux != serde_json::Value::Null {
            writeln!(f, "  note: aux is non-null (see stdout)")?
        }
        Ok(())
    }
}

pub struct Solution {
    length: usize,
    cost: f64,
}

impl Solution {
    pub fn new(length: usize, cost: f64) -> Self {
        Self { length, cost }
    }
}

#[derive(Serialize)]
pub struct RunReport {
    alg: Configuration,
    dom: Configuration,
    instance: String,

    limits: RunLimits,
    pub res: SearchResult,
}

impl RunReport {
    pub fn new(
        alg_conf: Configuration,
        dom_conf: Configuration,
        instance: String,
        limits: RunLimits,
        res: SearchResult,
    ) -> Self {
        Self {
            alg: alg_conf,
            dom: dom_conf,
            instance,
            limits,
            res,
        }
    }
}
