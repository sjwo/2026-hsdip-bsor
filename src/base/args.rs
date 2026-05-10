use indexmap::IndexMap;

use crate::base::parameter::{self, Constraint, Flag, Type, Value, process_flags};

pub static BASE_FLAGS: &[Flag] = &[
    Flag::Toggle {
        name: "help",
        short: Some('h'),
        description: "show usage for this algorithm/domain and exit",
    },
    Flag::Toggle {
        name: "debug",
        short: Some('v'),
        description: "set debug log level",
    },
    Flag::Toggle {
        name: "trace",
        short: None,
        description: "set trace log level (overrides -v/--debug)",
    },
    Flag::Value {
        name: "mem-limit-gb",
        short: None,
        description: "halt search when max-RSS exceeds this many GiB; \
                      0 = auto (total system RAM - 1 GiB)",
        value_type: Type::F64,
        default: Value::F64(0.0),
        constraints: &[Constraint::RangeF64Inclusive {
            min: Some(0.0),
            max: None,
        }],
    },
    Flag::Value {
        name: "time-limit-sec",
        short: None,
        description: "halt search when wall-clock seconds exceed this; \
                      0 = no limit",
        value_type: Type::F64,
        default: Value::F64(0.0),
        constraints: &[Constraint::RangeF64Inclusive {
            min: Some(0.0),
            max: None,
        }],
    },
    Flag::Value {
        name: "limit-check-period",
        short: None,
        description: "how many steps to wait between limit checks (all are checked at once)",
        value_type: Type::U64,
        default: Value::U64(10000),
        constraints: &[Constraint::RangeU64Inclusive {
            min: Some(1),
            max: None,
        }],
    },
];

pub fn usage_base() -> String {
    format!(
        "search {} <ALGORITHM> [ALGORITHM_ARGS] -- <DOMAIN> [DOMAIN_ARGS]\n\noptions:\n{}",
        BASE_FLAGS
            .iter()
            .map(|f| f.format())
            .collect::<Vec<_>>()
            .join(" "),
        BASE_FLAGS
            .iter()
            .map(|f| f.usage())
            .collect::<Vec<_>>()
            .join("")
    )
}

pub fn partition_base_flags(args: Vec<String>) -> (Vec<String>, Vec<String>) {

    let mut base_flags: Vec<String> = Vec::new();
    let mut iter = args.into_iter().peekable();
    while let Some(tok) = iter.peek() {
        if !tok.starts_with('-') {
            break;
        }
        let tok = iter.next().unwrap();
        let key = tok.trim_start_matches('-');
        let is_value_flag = BASE_FLAGS.iter().any(|f| match f {
            Flag::Value { name, short, .. } => {
                *name == key || short.map(|c| c.to_string() == key).unwrap_or(false)
            }
            _ => false,
        });
        base_flags.push(tok);
        if is_value_flag
            && let Some(next) = iter.peek()
            && !next.starts_with('-')
        {
            base_flags.push(iter.next().unwrap());
        }
    }
    (base_flags, iter.collect())
}

pub fn parse_base_flags(base_flags: Vec<String>) -> Result<IndexMap<String, Value>, String> {
    let mut iter = base_flags.into_iter().peekable();
    let mut errors = Vec::new();
    let mut arguments = IndexMap::new();
    process_flags(&mut iter, BASE_FLAGS, &mut errors, &mut arguments);
    if errors.is_empty() {
        Ok(arguments)
    } else {
        Err(parameter::format_errors(&errors))
    }
}

pub fn partition_args(
    args: Vec<String>,
) -> Result<(String, Vec<String>, String, Vec<String>), String> {
    let sep = args
        .iter()
        .position(|a| *a == "--")
        .ok_or("missing separator '--' between algorithm and domain arguments")?;
    let (lhs, sep_rhs) = args.split_at(sep);

    let rhs = &sep_rhs[1..];

    if rhs.iter().any(|elt| *elt == "--") {
        return Err("too many separators: '--'".into());
    }

    let (alg_name, alg_args) = lhs
        .split_first()
        .ok_or_else(|| "missing algorithm name".to_string())?;
    let (dom_name, dom_args) = rhs
        .split_first()
        .ok_or_else(|| "missing domain name".to_string())?;

    Ok((
        alg_name.into(),
        alg_args.iter().map(|s| s.to_string()).collect(),
        dom_name.into(),
        dom_args.iter().map(|s| s.to_string()).collect(),
    ))
}
