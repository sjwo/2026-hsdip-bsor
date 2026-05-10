use indexmap::IndexMap;
use log::{LevelFilter, debug};
use simple_logger::SimpleLogger;
use time::{UtcOffset, macros::format_description};

use crate::base::parameter::Value;

pub fn configure_logging(base_args: &IndexMap<String, Value>) -> Result<(), String> {
    let local_offset = UtcOffset::current_local_offset();
    let log_level = match (&base_args["debug"], &base_args["trace"]) {
        (_, Value::Bool(true)) => LevelFilter::Trace,
        (Value::Bool(true), Value::Bool(false)) => LevelFilter::Debug,
        _ => LevelFilter::Info,
    };
    SimpleLogger::new()
        .with_level(log_level)
        .with_utc_offset(local_offset.unwrap())
        .with_timestamp_format(format_description!(
            "[year][month][day].[hour][minute].[second].[subsecond digits:6]"
        ))
        .init()
        .unwrap();
    debug!("log level: {:?}", log_level);
    Ok(())
}
