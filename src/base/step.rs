use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use crate::base::{
    Algorithm, Domain, NodeFactory,
    limits::{RunLimits, current_max_rss_bytes},
    pool::{NodeId, NodePool},
    registry::StateRegistry,
    result::{Counters, GensExpsCounts, SearchResult, Solution, TimerResults},
    util::{OneCounter, Timers},
};
use crate::{
    algorithms::{Traceable, validate_solution},
    base::parameter::Configuration,
};
use ctrlc;
use log::{debug, info};
use serde::{Serialize, Serializer};

const HALT_CHECK_PERIOD: usize = 1000;

pub fn run<Alg, Dom>(
    alg: &mut Alg,
    dom: Dom,
    base_config: &Configuration,
) -> Result<SearchResult, String>
where
    Alg: Algorithm<Dom, Dom::TStateReg>,
    Alg::PoolNode: Traceable + std::fmt::Debug,
    Dom: Domain,
{
    debug!("got base args:\n{:#?}", base_config);

    let mut registry = Dom::TStateReg::new();
    let mut pool = NodePool::<Alg::PoolNode>::new();

    let mut steps = OneCounter::new();
    let mut counters = Counters::new();

    let init_state = dom.init();
    let init_state_id = registry.insert_if_novel(init_state);
    let (d, h) = dom.d_h_ab_initio(&init_state_id, &registry);
    info!("initial d: {d}");
    info!("initial h: {h}");

    info!("starting timers");
    let overall_timers = Timers::start();
    info!("starting algorithm initialization timers");
    let alg_init_timers = Timers::start();
    let init_node = Alg::PoolNode::new_start(init_state_id, d, h);
    counters.gens.incr();

    let init_node_id = pool.insert(init_node);

    alg.init(init_node_id, &mut pool);
    let alg_init_tr = alg_init_timers.query();
    info!(
        "stopped algorithm initialization timers: cpu={:.6}s wall={:.6}s",
        alg_init_tr.cpu_sec, alg_init_tr.wall_sec
    );

    let caught_interrupt = Arc::new(AtomicBool::new(false));
    let r = caught_interrupt.clone();
    ctrlc::set_handler(move || {
        r.store(true, Ordering::Relaxed);
    })
    .expect("error setting ctrlc handler");

    let limits = RunLimits::from_config(base_config);
    info!("halt limits: {limits}");

    loop {

        if steps.get().is_multiple_of(HALT_CHECK_PERIOD)
            && let Some(reason) = limits.check(&overall_timers, &caught_interrupt)
        {
            let tr = TimerResults::new_with(overall_timers.query(), alg_init_tr);
            info!(
                "stopped timers (limit halt): cpu={:.6}s wall={:.6}s",
                tr.overall.cpu_sec, tr.overall.wall_sec
            );
            return Ok(SearchResult::new(
                reason,
                (d.into(), h.into()),
                None,
                counters,
                tr,
                current_max_rss_bytes(),
                None,
            ));
        }

        let step_result = alg.step(&dom, &mut registry, &mut pool)?;
        steps.incr();
        counters.gens.add(step_result.counts.gens);
        counters.exps.add(step_result.counts.exps);

        if let AlgorithmStatus::Halt(halt_reason) = step_result.status {
            let tr = TimerResults::new_with(overall_timers.query(), alg_init_tr);
            info!(
                "stopped timers: cpu={:.6}s wall={:.6}s",
                tr.overall.cpu_sec, tr.overall.wall_sec
            );
            let (halt_reason, solution) = match halt_reason {
                HaltReason::Solved { goal } => {
                    match validate_solution(goal, &dom, &registry, &pool) {
                        Ok((length, cost)) => (
                            HaltReason::Solved { goal },
                            Some(Solution::new(length, cost)),
                        ),
                        Err(e) => (HaltReason::Other(format!("invalid solution: {e}")), None),
                    }
                }
                other => (other, None),
            };
            return Ok(SearchResult::new(
                halt_reason,
                (d.into(), h.into()),
                solution,
                counters,
                tr,
                current_max_rss_bytes(),
                None,
            ));
        }
    }
}

pub struct StepResult {

    pub counts: GensExpsCounts,

    pub status: AlgorithmStatus,
}

impl StepResult {
    pub fn new(counts: GensExpsCounts, status: AlgorithmStatus) -> Self {
        Self { counts, status }
    }
}

pub enum AlgorithmStatus {
    Continue,
    Halt(HaltReason),
}

#[derive(strum::Display)]
#[strum(serialize_all = "kebab-case", ascii_case_insensitive)]
pub enum HaltReason {
    Solved {
        goal: NodeId,
    },
    FrontierEmpty,

    MemLimitExceeded {
        rss_bytes: u64,
        limit_bytes: u64,
    },

    TimeLimitExceeded {
        wall_sec: f64,
        limit_sec: f64,
    },
    Other(String),
}

impl Serialize for HaltReason {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            HaltReason::Solved { .. } => {
                serializer.serialize_unit_variant("HaltReason", 0, "Solved")
            }
            HaltReason::FrontierEmpty => {
                serializer.serialize_unit_variant("HaltReason", 1, "FrontierEmpty")
            }
            HaltReason::MemLimitExceeded { .. } => {
                serializer.serialize_unit_variant("HaltReason", 2, "MemLimitExceeded")
            }
            HaltReason::TimeLimitExceeded { .. } => {
                serializer.serialize_unit_variant("HaltReason", 3, "TimeLimitExceeded")
            }
            HaltReason::Other(msg) => {
                serializer.serialize_newtype_variant("HaltReason", 4, "Other", msg)
            }
        }
    }
}
