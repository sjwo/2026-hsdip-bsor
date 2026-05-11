use std::ops::{Add, Mul};

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd, Default)]
pub struct Depth(u32);

impl Depth {
    pub fn zero() -> Self {
        Self(0)
    }
    pub fn incr(&mut self) {
        self.0 += 1
    }
    pub fn reset(&mut self) {
        *self = Self::zero()
    }
}

impl Add<u32> for Depth {
    type Output = Depth;

    fn add(self, i: u32) -> Self::Output {
        Depth(self.0 + i)
    }
}

impl From<usize> for Depth {
    fn from(value: usize) -> Self {
        Self(value as u32)
    }
}

impl From<u32> for Depth {
    fn from(value: u32) -> Self {
        Self(value)
    }
}

impl From<Depth> for usize {
    fn from(value: Depth) -> Self {
        value.0 as usize
    }
}

impl PartialEq<usize> for Depth {
    fn eq(&self, other: &usize) -> bool {
        self.0 as usize == *other
    }
}

impl PartialOrd<usize> for Depth {
    fn partial_cmp(&self, other: &usize) -> Option<std::cmp::Ordering> {
        (self.0 as usize).partial_cmp(other)
    }
}

impl PartialEq<f64> for Depth {
    fn eq(&self, other: &f64) -> bool {
        self.0 as f64 == *other
    }
}

impl PartialOrd<f64> for Depth {
    fn partial_cmp(&self, other: &f64) -> Option<std::cmp::Ordering> {
        (self.0 as f64).partial_cmp(other)
    }
}

impl std::fmt::Display for Depth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
pub struct DValue(f32);

impl From<f32> for DValue {
    fn from(value: f32) -> Self {
        Self(value)
    }
}

impl From<DValue> for f32 {
    fn from(value: DValue) -> Self {
        value.0
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
pub struct GValue(f32);

impl From<GValue> for f32 {
    fn from(value: GValue) -> Self {
        value.0
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
pub struct HValue(f32);

impl From<f32> for HValue {
    fn from(value: f32) -> Self {
        Self(value)
    }
}

impl From<HValue> for f32 {
    fn from(value: HValue) -> Self {
        value.0
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
pub struct FValue(f32);

impl Add<HValue> for GValue {
    type Output = FValue;

    fn add(self, h: HValue) -> Self::Output {
        FValue(self.0 + h.0)
    }
}

impl Add<f32> for GValue {
    type Output = GValue;

    fn add(self, edge_cost: f32) -> Self::Output {
        GValue(self.0 + edge_cost)
    }
}

impl From<f32> for GValue {
    fn from(value: f32) -> Self {
        Self(value)
    }
}

impl PartialEq<FValue> for GValue {
    fn eq(&self, other: &FValue) -> bool {
        self.0 == other.0
    }
}

impl PartialOrd<FValue> for GValue {
    fn partial_cmp(&self, other: &FValue) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
pub struct Weight(f32);

impl From<f64> for Weight {
    fn from(value: f64) -> Self {
        Self(value as f32)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
pub struct WHValue(f32);

impl Mul<HValue> for Weight {
    type Output = WHValue;

    fn mul(self, h: HValue) -> Self::Output {
        WHValue(self.0 * h.0)
    }
}

impl Mul<FValue> for Weight {
    type Output = WFValue;

    fn mul(self, f: FValue) -> Self::Output {
        WFValue(self.0 * f.0)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
pub struct FPrimeValue(f32);

impl PartialEq<GValue> for FPrimeValue {
    fn eq(&self, other: &GValue) -> bool {
        self.0 == other.0
    }
}

impl PartialOrd<GValue> for FPrimeValue {
    fn partial_cmp(&self, other: &GValue) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(&(*other).into())
    }
}

impl Add<WHValue> for GValue {
    type Output = FPrimeValue;

    fn add(self, wh: WHValue) -> Self::Output {
        FPrimeValue(self.0 + wh.0)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
pub struct WFValue(f32);

impl PartialEq<GValue> for WFValue {
    fn eq(&self, other: &GValue) -> bool {
        self.0 == other.0
    }
}

impl PartialOrd<GValue> for WFValue {
    fn partial_cmp(&self, other: &GValue) -> Option<std::cmp::Ordering> {
        self.0.partial_cmp(&(*other).into())
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
pub struct Aspect(f64);

impl std::fmt::Display for Aspect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<f64> for Aspect {
    fn from(value: f64) -> Self {
        Self(value)
    }
}

impl Mul<Aspect> for u32 {
    type Output = f64;

    fn mul(self, aspect: Aspect) -> Self::Output {
        self as f64 * aspect.0
    }
}

impl Mul<Aspect> for usize {
    type Output = f64;

    fn mul(self, aspect: Aspect) -> Self::Output {
        self as f64 * aspect.0
    }
}
