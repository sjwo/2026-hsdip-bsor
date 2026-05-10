use std::iter::once;
use std::{iter::Peekable, str::FromStr};

use indexmap::IndexMap;
use log::{info, trace};
use serde::Serialize;
use strum::IntoStaticStr;

pub trait Parameterized {
    fn schema() -> Schema;
}

#[derive(Debug)]
pub struct Schema {

    #[allow(dead_code)]

    pub name: &'static str,
    pub kind: SchemaKind,
    pub description: &'static str,

    pub positionals: &'static [Positional],

    pub flags: &'static [Flag],
}

#[derive(Debug, strum_macros::Display)]
#[strum(serialize_all = "kebab-case", ascii_case_insensitive)]
pub enum SchemaKind {
    Algorithm,
    Domain,
}

impl Schema {

    pub fn _format_usage(&self) -> String {
        self.format_usage_as(self.name)
    }

    pub fn format_usage_as(&self, display_name: &str) -> String {
        let mut out = format!("  {} - {}\n", display_name, self.description);
        if !self.positionals.is_empty() {
            out.push_str("    positionals (required):\n");
            for p in self.positionals {
                out.push_str(&p.format());
            }
        }
        if !self.flags.is_empty() {
            out.push_str("    flags (optional):\n");
            for f in self.flags {
                out.push_str(&f.usage());
            }
        }
        out
    }
}

#[derive(Debug, PartialEq)]
pub struct Positional {
    pub name: &'static str,
    pub description: &'static str,
    pub value_type: Type,
    pub constraints: &'static [Constraint],
}

impl Positional {
    fn format(&self) -> String {
        let cs = format_constraints(self.constraints);
        format!(
            "      {} ({:?}): {} {}\n",
            self.name, self.value_type, self.description, cs
        )
    }
}

#[derive(Debug, Clone)]
pub enum Flag {
    Toggle {
        name: &'static str,
        short: Option<char>,
        description: &'static str,
    },
    Value {
        name: &'static str,
        short: Option<char>,
        description: &'static str,
        value_type: Type,
        default: Value,
        constraints: &'static [Constraint],
    },
}

impl Flag {
    pub fn name(&self) -> &'static str {
        match self {
            Flag::Toggle { name, .. } => name,
            Flag::Value { name, .. } => name,
        }
    }
    pub fn short(&self) -> Option<char> {
        match self {
            Flag::Toggle { short, .. } => *short,
            Flag::Value { short, .. } => *short,
        }
    }
    pub fn format(&self) -> String {
        match self {
            Flag::Toggle { name, short, .. } => {
                let mut out = String::from("[");
                if let Some(short_inner) = short {
                    out.push_str(&format!("-{short_inner}|"));
                }
                out.push_str(&format!("--{name}]"));
                out
            }
            Flag::Value {
                name,
                short,
                value_type,
                ..
            } => {
                let mut out = String::new();
                if let Some(short_inner) = short {
                    out.push_str(&format!("-{short_inner}|"));
                }
                out.push_str(&format!("--{name}"));
                out.push_str(&format!(" {value_type}"));
                out
            }
        }
    }
    pub fn usage(&self) -> String {
        match self {
            Flag::Toggle {
                name,
                short,
                description,
            } => {
                let short_str = short.map(|c| format!(", -{c}")).unwrap_or_default();
                format!("      --{name}{short_str} (toggle): {description}\n")
            }
            Flag::Value {
                name,
                short,
                description,
                value_type,
                default,
                constraints,
            } => {
                let short_str = short.map(|c| format!(", -{c}")).unwrap_or_default();
                let cs = format_constraints(constraints);
                format!(
                    "      --{name}{short_str} ({value_type:?}, default={default}): {description} {cs}\n"
                )
            }
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Configuration {
    pub name: String,
    pub arguments: IndexMap<String, Value>,
}

impl From<IndexMap<String, Value>> for Configuration {
    fn from(arguments: IndexMap<String, Value>) -> Self {
        Self {
            name: "anonymous config from arguments".to_string(),
            arguments,
        }
    }
}

impl Configuration {
    fn arg(&self, key: &str) -> &Value {
        self.arguments
            .get(key)
            .unwrap_or_else(|| unreachable!("{key} must be validated before factory"))
    }

    pub fn f64(&self, key: &str) -> f64 {
        match self.arg(key) {
            Value::F64(v) => *v,
            v => unreachable!("{key}: expected F64, got {:?}", v.value_type()),
        }
    }
    pub fn _i64(&self, key: &str) -> i64 {

        match self.arg(key) {
            Value::I64(v) => *v,
            v => unreachable!("{key}: expected I64, got {:?}", v.value_type()),
        }
    }
    pub fn u64(&self, key: &str) -> u64 {

        match self.arg(key) {
            Value::U64(v) => *v,
            v => unreachable!("{key}: expected U64, got {:?}", v.value_type()),
        }
    }
    pub fn _bool(&self, key: &str) -> bool {

        match self.arg(key) {
            Value::Bool(v) => *v,
            v => unreachable!("{key}: expected Bool, got {:?}", v.value_type()),
        }
    }
    pub fn str(&self, key: &str) -> &str {
        match self.arg(key) {
            Value::String(s) => s,
            v => unreachable!("{key}: expected String, got {:?}", v.value_type()),
        }
    }

    pub fn parsed<T: FromStr>(&self, key: &str) -> T
    where
        T::Err: std::fmt::Debug,
    {
        T::from_str(self.str(key)).unwrap_or_else(|e| unreachable!("{key}: {e:?}"))
    }
}

impl std::fmt::Display for Configuration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            once(format!("name: {}", self.name))
                .chain(self.arguments.iter().map(|a| format!("{}: {}", a.0, a.1)))
                .collect::<Vec<_>>()
                .join(", ")
        )?;
        Ok(())
    }
}

pub fn parse_and_validate(
    name: String,
    raw_args: Vec<String>,
    schema: &Schema,
) -> Result<Configuration, String> {
    let mut errors: Vec<ArgumentValidationError> = Vec::new();
    let mut arguments: IndexMap<String, Value> = IndexMap::new();

    let mut iter = raw_args.into_iter().peekable();
    let mut raw_positionals: Vec<String> = Vec::new();
    while let Some(a) = iter.peek() {
        if a.starts_with("--") {
            break;
        }
        raw_positionals.push(iter.next().unwrap());
    }
    trace!("raw_positionals: {:?}", raw_positionals);

    for (idx, pos) in schema.positionals.iter().enumerate() {
        match raw_positionals.get(idx) {
            Some(raw) => {
                let parsed = Value::from_str(raw).unwrap();
                match validate_value(pos.name, pos.value_type, pos.constraints, parsed) {
                    Ok(v) => {
                        arguments.insert(pos.name.to_string(), v);
                    }
                    Err(e) => errors.push(e),
                }
            }
            None => errors.push(ArgumentValidationError::MissingPositional {
                name: pos.name.to_string(),
            }),
        }
    }
    if raw_positionals.len() > schema.positionals.len() {
        let extras: Vec<Value> = raw_positionals[schema.positionals.len()..]
            .iter()
            .map(|s| Value::String(s.clone()))
            .collect();
        errors.push(ArgumentValidationError::UnexpectedPositionalArgument { values: extras });
    }

    process_flags(&mut iter, schema.flags, &mut errors, &mut arguments);

    if errors.is_empty() {
        let conf = Configuration { name, arguments };
        info!("validated configuration: {}, {conf}", schema.kind,);
        Ok(conf)
    } else {
        Err(format_errors(&errors))
    }
}

pub fn process_flags(
    iter: &mut Peekable<std::vec::IntoIter<String>>,
    flags: &[Flag],
    errors: &mut Vec<ArgumentValidationError>,
    arguments: &mut IndexMap<String, Value>,
) {

    for flag in flags.iter() {
        match flag {
            Flag::Toggle { name, .. } => {
                arguments.insert(name.to_string(), Value::Bool(false));
            }
            Flag::Value { name, default, .. } => {
                arguments.insert(name.to_string(), normalize_if_str(default.clone()));
            }
        }
    }

    enum Key {
        Long(String),
        Short(char),
    }

    impl From<Key> for String {
        fn from(key: Key) -> String {
            match key {
                Key::Long(name) => name,
                Key::Short(short) => short.into(),
            }
        }
    }

    while let Some(tok) = iter.next() {
        let key = {
            if let Some(long_key) = tok.strip_prefix("--") {
                Key::Long(long_key.into())
            } else if let Some(short_key) = tok.strip_prefix('-')
                && short_key.len() == 1
            {
                Key::Short(short_key.chars().next().expect("unreachable"))
            } else {
                errors.push(ArgumentValidationError::UnexpectedToken { value: tok });
                continue;
            }
        };
        let flag = match key {
            Key::Long(ref name) => flags.iter().find(|f| f.name() == name),
            Key::Short(short) => flags.iter().find(|f| f.short().is_some_and(|s| s == short)),
        };
        match flag {
            None => {
                errors.push(ArgumentValidationError::UnknownParameter { name: key.into() });

                if let Some(next) = iter.peek()
                    && !next.starts_with("--")
                {
                    iter.next();
                }
            }
            Some(Flag::Toggle { name, .. }) => {
                arguments.insert(name.to_string(), Value::Bool(true));
            }
            Some(Flag::Value {
                name,
                value_type,
                constraints,
                ..
            }) => {
                let next = iter.next();
                match next {
                    None => errors.push(ArgumentValidationError::MissingFlagValue {
                        name: name.to_string(),
                    }),
                    Some(raw) if raw.starts_with("--") => {
                        errors.push(ArgumentValidationError::MissingFlagValue {
                            name: name.to_string(),
                        });

                        let key2 = raw.strip_prefix("--").unwrap().to_string();
                        process_one_flag(key2, iter, flags, arguments, errors);
                    }
                    Some(raw) => {
                        let parsed = Value::from_str(&raw).unwrap();
                        match validate_value(name, *value_type, constraints, parsed) {
                            Ok(v) => {
                                arguments.insert(name.to_string(), v);
                            }
                            Err(e) => errors.push(e),
                        }
                    }
                }
            }
        }
    }
}

fn process_one_flag(
    key: String,
    iter: &mut std::iter::Peekable<std::vec::IntoIter<String>>,
    flags: &[Flag],
    arguments: &mut IndexMap<String, Value>,
    errors: &mut Vec<ArgumentValidationError>,
) {
    let flag = flags.iter().find(|f| f.name() == key);
    match flag {
        None => errors.push(ArgumentValidationError::UnknownParameter { name: key }),
        Some(Flag::Toggle { name, .. }) => {
            arguments.insert(name.to_string(), Value::Bool(true));
        }
        Some(Flag::Value {
            name,
            value_type,
            constraints,
            ..
        }) => match iter.next() {
            None => errors.push(ArgumentValidationError::MissingFlagValue {
                name: name.to_string(),
            }),
            Some(raw) if raw.starts_with("--") => {
                errors.push(ArgumentValidationError::MissingFlagValue {
                    name: name.to_string(),
                })
            }
            Some(raw) => {
                let parsed = Value::from_str(&raw).unwrap();
                match validate_value(name, *value_type, constraints, parsed) {
                    Ok(v) => {
                        arguments.insert(name.to_string(), v);
                    }
                    Err(e) => errors.push(e),
                }
            }
        },
    }
}

pub fn format_errors(errors: &[ArgumentValidationError]) -> String {
    let mut out = String::from("argument validation failed:\n");
    for e in errors {
        out.push_str(&format!("  - {e:?}\n"));
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Type {
    Bool,
    I64,
    U64,
    F64,
    String,
    Enum,
}

impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Value {
    Bool(bool),
    I64(i64),
    U64(u64),
    F64(f64),

    String(String),

    Str(&'static str),
}

impl Eq for Value {}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Bool(inner) => write!(f, "{inner}"),
            Value::I64(inner) => write!(f, "{inner}"),
            Value::U64(inner) => write!(f, "{inner}"),
            Value::F64(inner) => write!(f, "{inner}"),
            Value::String(inner) => write!(f, "{inner}"),
            Value::Str(inner) => write!(f, "{inner}"),
        }
    }
}

impl Value {
    fn value_type(&self) -> Type {
        match self {
            Self::Bool(_) => Type::Bool,
            Self::I64(_) => Type::I64,
            Self::U64(_) => Type::U64,
            Self::F64(_) => Type::F64,
            Self::String(_) | Self::Str(_) => Type::String,
        }
    }
}

impl FromStr for Value {
    type Err = String;

    fn from_str(string: &str) -> Result<Self, Self::Err> {
        if let Ok(value) = string.parse::<u64>() {
            Ok(Value::U64(value))
        } else if let Ok(value) = string.parse::<i64>() {
            Ok(Value::I64(value))
        } else if let Ok(value) = string.parse::<f64>() {
            Ok(Value::F64(value))
        } else if let Ok(value) = string.parse::<bool>() {
            Ok(Value::Bool(value))
        } else {
            Ok(Value::String(string.to_string()))
        }
    }
}

impl From<Value> for String {
    fn from(value: Value) -> String {
        format!("{value}")
    }
}

impl From<&Value> for String {
    fn from(value: &Value) -> String {
        format!("{value}")
    }
}

fn normalize_if_str(v: Value) -> Value {
    match v {
        Value::Str(s) => Value::String(s.to_string()),
        other => other,
    }
}

#[derive(Debug)]
pub struct RangeLimit<T> {
    lim: T,
    exclusive: bool,
}

impl<T: PartialEq> PartialEq for RangeLimit<T> {
    fn eq(&self, other: &Self) -> bool {
        self.lim == other.lim && self.exclusive == other.exclusive
    }
}

impl<T: PartialOrd> RangeLimit<T> {
    pub const fn new(value: T, exclusive: bool) -> Self {
        Self {
            lim: value,
            exclusive,
        }
    }
    pub fn validate(&self, value: T, is_min: bool) -> bool {
        (is_min && ((self.exclusive && self.lim < value) || (!self.exclusive && self.lim <= value)))
            || (!is_min
                && ((self.exclusive && value < self.lim) || (!self.exclusive && value <= self.lim)))
    }
}

#[derive(Debug, PartialEq, IntoStaticStr)]
pub enum Constraint {
    _RangeI64Inclusive {
        min: Option<i64>,
        max: Option<i64>,
    },
    RangeU64Inclusive {
        min: Option<u64>,
        max: Option<u64>,
    },
    RangeF64Inclusive {
        min: Option<f64>,
        max: Option<f64>,
    },
    RangeF64 {
        min: Option<RangeLimit<f64>>,
        max: Option<RangeLimit<f64>>,
    },

    Enum(&'static [&'static str]),
}

impl Constraint {
    pub const fn _new_range_i64_inclusive(min: Option<i64>, max: Option<i64>) -> Self {
        Self::_RangeI64Inclusive { min, max }
    }
    pub const fn _new_range_u64_inclusive(min: Option<u64>, max: Option<u64>) -> Self {
        Self::RangeU64Inclusive { min, max }
    }
    pub const fn new_range_f64_inclusive(min: Option<f64>, max: Option<f64>) -> Self {
        Self::RangeF64Inclusive { min, max }
    }
    pub const fn new_range_f64(min: Option<RangeLimit<f64>>, max: Option<RangeLimit<f64>>) -> Self {
        Self::RangeF64 { min, max }
    }

    pub const fn new_enum(options: &'static [&'static str]) -> Self {

        const fn str_eq(a: &str, b: &str) -> bool {
            let a = a.as_bytes();
            let b = b.as_bytes();
            if a.len() != b.len() {
                return false;
            }
            let mut i = 0;
            while i < a.len() {
                if a[i] != b[i] {
                    return false;
                }
                i += 1;
            }
            true
        }
        let mut i = 0;
        while i < options.len() {
            let mut j = i + 1;
            while j < options.len() {
                assert!(!str_eq(options[i], options[j]), "duplicate enum variant");
                j += 1;
            }
            i += 1;
        }
        Self::Enum(options)
    }
    pub fn fmt_range_inclusive<N: std::fmt::Display>(min: &Option<N>, max: &Option<N>) -> String {
        let mut ret = Self::fmt_lim_inclusive(min, true);
        ret.push_str(", ");
        ret.push_str(&Self::fmt_lim_inclusive(max, false));
        ret
    }
    pub fn fmt_lim_inclusive<N: std::fmt::Display>(opt: &Option<N>, is_min: bool) -> String {
        match (opt, is_min) {
            (None, true) => String::from("(-inf"),
            (None, false) => String::from("inf)"),
            (Some(v), true) => format!("[{v}"),
            (Some(v), false) => format!("{v}]"),
        }
    }
    pub fn fmt_range<N: std::fmt::Display>(
        min: &Option<RangeLimit<N>>,
        max: &Option<RangeLimit<N>>,
    ) -> String {
        let mut ret = Self::fmt_lim(min, true);
        ret.push_str(", ");
        ret.push_str(&Self::fmt_lim(max, false));
        ret
    }
    pub fn fmt_lim<N: std::fmt::Display>(lim: &Option<RangeLimit<N>>, is_min: bool) -> String {
        match (lim, is_min) {
            (None, true) => String::from("(-inf"),
            (None, false) => String::from("inf)"),
            (
                Some(RangeLimit {
                    lim: value,
                    exclusive: false,
                }),
                true,
            ) => format!("[{value}"),
            (
                Some(RangeLimit {
                    lim: value,
                    exclusive: true,
                }),
                true,
            ) => format!("({value}"),
            (
                Some(RangeLimit {
                    lim: value,
                    exclusive: false,
                }),
                false,
            ) => format!("{value}]"),
            (
                Some(RangeLimit {
                    lim: value,
                    exclusive: true,
                }),
                false,
            ) => format!("{value})"),
        }
    }
}

fn format_constraints(constraints: &[Constraint]) -> String {
    constraints
        .iter()
        .map(|c| c.to_string())
        .collect::<Vec<_>>()
        .join("; ")
}

impl std::fmt::Display for Constraint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Constraint::Enum(opts) => opts.join(", "),
                Constraint::_RangeI64Inclusive { min, max } => {
                    Constraint::fmt_range_inclusive(min, max)
                }
                Constraint::RangeU64Inclusive { min, max } =>
                    Constraint::fmt_range_inclusive(min, max),
                Constraint::RangeF64Inclusive { min, max } =>
                    Constraint::fmt_range_inclusive(min, max),
                Constraint::RangeF64 { min, max } => Constraint::fmt_range(min, max),
            }
        )
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum ArgumentValidationError {
    UnknownParameter {
        name: String,
    },
    TypeMismatch {
        name: String,
        expected: Type,
        actual: Type,
    },
    ConstraintViolation {
        name: String,
        message: String,
    },
    MissingPositional {
        name: String,
    },
    MissingFlagValue {
        name: String,
    },
    UnexpectedPositionalArgument {
        values: Vec<Value>,
    },
    UnexpectedToken {
        value: String,
    },
}

fn validate_value(
    name: &str,
    expected_type: Type,
    constraints: &[Constraint],
    value: Value,
) -> Result<Value, ArgumentValidationError> {
    let value = normalize_if_str(value);

    let value = match (expected_type, value) {
        (Type::F64, Value::U64(v)) => Value::F64(v as f64),
        (Type::F64, Value::I64(v)) => Value::F64(v as f64),
        (other_type, other_value) => {
            let _ = other_type;
            other_value
        }
    };
    let actual_type = value.value_type();
    let type_ok = matches!(
        (expected_type, &value),
        (Type::Bool, Value::Bool(_))
            | (Type::I64, Value::I64(_))
            | (Type::U64, Value::U64(_))
            | (Type::F64, Value::F64(_))
            | (Type::String, Value::String(_))
            | (Type::Enum, Value::String(_))
    );
    if !type_ok {
        return Err(ArgumentValidationError::TypeMismatch {
            name: name.to_string(),
            expected: expected_type,
            actual: actual_type,
        });
    }

    for constraint in constraints {
        match (constraint, &value) {
            (Constraint::_RangeI64Inclusive { min, max }, Value::I64(v)) => {
                if (min.is_some() && v < &min.unwrap()) || (max.is_some() && v > &max.unwrap()) {
                    return Err(ArgumentValidationError::ConstraintViolation {
                        name: name.to_string(),
                        message: format!(
                            "must be in {}",
                            Constraint::fmt_range_inclusive(min, max)
                        ),
                    });
                }
            }
            (Constraint::RangeU64Inclusive { min, max }, Value::U64(v)) => {
                if (min.is_some() && v < &min.unwrap()) || (max.is_some() && v > &max.unwrap()) {
                    return Err(ArgumentValidationError::ConstraintViolation {
                        name: name.to_string(),
                        message: format!(
                            "must be in {}",
                            Constraint::fmt_range_inclusive(min, max)
                        ),
                    });
                }
            }
            (Constraint::RangeF64Inclusive { min, max }, Value::F64(v)) => {
                if (min.is_some() && v < &min.unwrap()) || (max.is_some() && v > &max.unwrap()) {
                    return Err(ArgumentValidationError::ConstraintViolation {
                        name: name.to_string(),
                        message: format!(
                            "must be in {}",
                            Constraint::fmt_range_inclusive(min, max)
                        ),
                    });
                }
            }
            (Constraint::Enum(options), Value::String(s)) => {
                if !options.contains(&s.as_str()) {
                    return Err(ArgumentValidationError::ConstraintViolation {
                        name: name.to_string(),
                        message: format!("must be one of: {}", options.join(", ")),
                    });
                }
            }
            (Constraint::RangeF64 { min, max }, Value::F64(v)) => {
                if min.as_ref().is_some_and(|rl| !rl.validate(*v, true))
                    || max.as_ref().is_some_and(|rl| !rl.validate(*v, false))
                {
                    return Err(ArgumentValidationError::ConstraintViolation {
                        name: name.to_string(),
                        message: format!("must be in {}", Constraint::fmt_range(min, max)),
                    });
                }
            }
            _ => panic!(
                "unexpected constraint {} of type {} for value {} of type {}",
                constraint,
                Into::<&'static str>::into(constraint),
                value,
                value.value_type()
            ),
        }
    }

    Ok(value)
}
