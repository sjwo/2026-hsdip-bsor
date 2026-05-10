mod algorithms;
mod base;
mod domains;
mod structures;
mod switchboard;

use base::args;
use log::info;

use crate::base::parameter::Value;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let (base_flags, rest_args) = args::partition_base_flags(args);
    let base_args = args::parse_base_flags(base_flags)?;

    if let Value::Bool(true) = base_args["help"] {
        eprintln!("\nusage: {}", args::usage_base());
        eprintln!("{}", switchboard::usage_algs_doms());
        return Ok(());
    }

    base::log::configure_logging(&base_args)?;

    match args::partition_args(rest_args) {
        Ok((alg_name, alg_args, dom_name, dom_args)) => {
            let run_report = switchboard::dispatch_and_run(
                base_args.into(),
                alg_name,
                alg_args,
                dom_name,
                dom_args,
            )?;
            info!("search result:\n{}", run_report.res);
            println!("{}", serde_json::to_string(&run_report).unwrap());
            Ok(())
        }
        Err(e) => Err(e),
    }
}
