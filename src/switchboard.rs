

register_algorithms! {
    "astar"      => Astar     (algorithms::best_first::astar::Astar),
    "wastar"     => WAstar    (algorithms::best_first::wastar::WAstar),
    "round-robin-rectangle" => RoundRobinRectangle (algorithms::round_robin_rectangle::RoundRobinRectangle),
    "rectangle-allowance" => RectangleAllowance (algorithms::rectangle_allowance::RectangleAllowance),
}

pub static DOMAINS: &[DomainEntry] = &[DomainEntry {
    name: "tiles",
    schema: <domains::tiles::Tiles as Parameterized>::schema,
    make: |conf, infile| {
        let d = <domains::tiles::Tiles as DomainFactory>::new(conf, infile)?;
        Ok(Box::new(d) as Box<dyn Runner>)
    },
}];

use log::info;

use crate::algorithms;
use crate::algorithms::Traceable;
use crate::base::limits::RunLimits;
use crate::base::parameter::{Configuration, Parameterized, Schema, parse_and_validate};
use crate::base::result::{RunReport, SearchResult};
use crate::base::step::run;
use crate::base::{Algorithm, AlgorithmFactory, Domain, DomainFactory};
use crate::domains;

use crate::register_algorithms;
mod register_algorithms;

pub struct AlgorithmEntry {
    pub name: &'static str,
    pub schema: fn() -> Schema,
    pub make: fn(&Configuration) -> AlgorithmBox,
}

pub trait Runner {
    fn instance(&self) -> &str;
    fn run_with(
        self: Box<Self>,
        alg: &mut AlgorithmBox,
        base_config: &Configuration,
    ) -> Result<SearchResult, String>;
}

impl<D: Domain + 'static> Runner for D {
    fn instance(&self) -> &str {
        <Self as Domain>::instance(self)
    }
    fn run_with(
        self: Box<Self>,
        alg: &mut AlgorithmBox,
        base_config: &Configuration,
    ) -> Result<SearchResult, String> {
        alg.run_on(*self, base_config)
    }
}

pub type MakeRunner = fn(&Configuration, Box<dyn std::io::Read>) -> Result<Box<dyn Runner>, String>;

pub struct DomainEntry {
    pub name: &'static str,
    pub schema: fn() -> Schema,
    pub make: MakeRunner,
}

pub fn dispatch_and_run(
    base_config: Configuration,
    alg_name: String,
    alg_args: Vec<String>,
    dom_name: String,
    dom_args: Vec<String>,
) -> Result<RunReport, String> {
    let alg_entry = ALGORITHMS
        .iter()
        .find(|e| e.name == alg_name)
        .ok_or_else(|| format!("unknown algorithm: {alg_name}"))?;
    let alg_schema = (alg_entry.schema)();
    let alg_conf = parse_and_validate(alg_name.clone(), alg_args, &alg_schema)?;
    let mut alg = (alg_entry.make)(&alg_conf);

    let dom_entry = DOMAINS
        .iter()
        .find(|e| e.name == dom_name)
        .ok_or_else(|| format!("unknown domain: {dom_name}"))?;
    let dom_schema = (dom_entry.schema)();
    let dom_conf = parse_and_validate(dom_name.clone(), dom_args, &dom_schema)?;
    let dom = (dom_entry.make)(&dom_conf, Box::new(std::io::stdin()))?;
    let instance = dom.instance().to_string();
    info!("instance: {instance}");

    let limits = RunLimits::from_config(&base_config);
    let res = dom.run_with(&mut alg, &base_config)?;
    Ok(RunReport::new(alg_conf, dom_conf, instance, limits, res))
}

pub fn usage_algs_doms() -> String {
    let mut out = String::new();
    out.push_str("algorithms:\n");
    for e in ALGORITHMS {
        out.push_str(&(e.schema)().format_usage_as(e.name));
    }
    out.push('\n');
    out.push_str("domains:\n");
    for e in DOMAINS {
        out.push_str(&(e.schema)().format_usage_as(e.name));
    }
    out
}
