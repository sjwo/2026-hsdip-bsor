use std::io::Read;

pub mod args;
pub mod constants;
pub mod limits;
pub mod log;
pub mod parameter;
pub mod pool;
pub mod registry;
pub mod result;
pub mod step;
pub mod util;

use step::StepResult;

use crate::{
    base::{
        parameter::{Configuration, Parameterized},
        pool::{NodeId, NodePool},
        registry::{StateId, StateRegistry},
    },
    structures::binary_heap_multi::WhichHeap,
};

pub trait Domain {
    type TState: Eq + std::hash::Hash + std::fmt::Debug + std::fmt::Display;
    type TAction: std::fmt::Display;
    type TActionIter<'a>: Iterator<Item = Self::TAction> + 'a
    where
        Self: 'a;
    type TStateReg: StateRegistry<Self::TState>;

    fn init(&self) -> Self::TState;
    fn goal(&self, sid: StateId) -> bool;

    fn instance(&self) -> &str;

    fn actions<'a: 'a>(&'a self, sid: StateId) -> Self::TActionIter<'a>;

    fn generate(
        &self,
        sid: StateId,
        action: Self::TAction,

        parent_d: Option<f32>,
        parent_h: Option<f32>,
        reg: &mut Self::TStateReg,
    ) -> Option<Successor>;
    fn d_h_ab_initio(&self, state: &StateId, reg: &Self::TStateReg) -> (f32, f32);

    fn validate_edge(
        &self,
        parent: StateId,
        child: StateId,
        reg: &Self::TStateReg,
    ) -> Result<f64, String>;
}

pub trait DomainFactory
where
    Self: Parameterized + Sized,
{
    fn new(conf: &Configuration, infile: impl Read) -> Result<Self, String>;
}

pub struct Successor {
    pub sid: StateId,
    pub edge_cost: f32,
    pub d: Option<f32>,
    pub h: Option<f32>,
}

impl Successor {
    pub fn new(child_sid: StateId, edge_cost: f32, d: Option<f32>, h: Option<f32>) -> Self {
        Self {
            sid: child_sid,
            edge_cost,
            d,
            h,
        }
    }
}

pub trait Algorithm<TDom: Domain, StateReg: StateRegistry<TDom::TState>> {

    type PoolNode: NodeFactory;

    fn init(&mut self, start_node: NodeId, pool: &mut NodePool<Self::PoolNode>);
    fn step(
        &mut self,
        domain: &TDom,
        registry: &mut StateReg,
        pool: &mut NodePool<Self::PoolNode>,
    ) -> Result<StepResult, String>;
}

pub trait AlgorithmFactory
where
    Self: Parameterized,
{
    fn new(conf: &Configuration) -> Self;
}

pub trait NodeFactory {
    fn new_start(state: StateId, g: f32, h: f32) -> Self;
}

pub trait Open {
    type Ctx;
    type TOpenNodeId: Comparable<Self::TOpenNodeId, Self::TOpenNode, Self::Ctx>
        + From<NodeId>
        + Into<NodeId>
        + Copy;
    type TOpenNode;

    fn insert(&mut self, nid: Self::TOpenNodeId, pool: &NodePool<Self::TOpenNode>);
    fn extract(&mut self, pool: &NodePool<Self::TOpenNode>) -> Option<Self::TOpenNodeId>;
    fn _peek(&self) -> Option<Self::TOpenNodeId>;
}

pub trait Updateable {
    fn set_hix(&self, hix: u32);
    fn clear_hix(&self);
    fn get_hix(&self) -> Option<u32>;
}

pub trait UpdateableMulti {
    fn set_hix(&mut self, hix: u32, idx_handle: &WhichHeap);
    fn clear_hix(&mut self, idx_handle: &WhichHeap);
    fn get_hix(&self, idx_handle: &WhichHeap) -> Option<u32>;
    fn is_in(&self, idx_handle: &WhichHeap) -> bool;
}

pub trait Comparable<TNodeId, TNode, Ctx = ()> {
    fn node_le(&self, other: &Self, ctx: &Ctx, node_pool: &NodePool<TNode>) -> bool;
}

pub trait ComparableMulti<TNodeId, TNode, Ctx = ()> {
    fn node_le(
        &self,
        other: &Self,
        ctx: &Ctx,
        idx_handle: &WhichHeap,
        node_pool: &NodePool<TNode>,
    ) -> bool;
}

pub trait UpdateKey {
    type TNodeId;
    type TNode;

    fn contains(&self, nid: Self::TNodeId, pool: &NodePool<Self::TNode>) -> bool;
    fn update_key(
        &mut self,
        nid: Self::TNodeId,
        new_value: f32,
        node_pool: &NodePool<Self::TNode>,
    ) -> Result<(), String>;
}

pub trait UpdateKeyMulti {
    type TNodeId;
    type TNode;

    fn _contains(&self, nid: Self::TNodeId, pool: &NodePool<Self::TNode>) -> bool;

    fn fix_order_for_node(
        &mut self,
        nid: Self::TNodeId,
        node_pool: &mut NodePool<Self::TNode>,
    ) -> Result<(), String>;
}
