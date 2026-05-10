use log::debug;

use crate::{
    algorithms::round_robin_rectangle::{
        Ctx, StepperStatus, node::Node, orderings::f::FNodeId, process_node,
        prune_node_f_gte_incumbent_g, rectangle::RectangleStepper, values::FValue,
    },
    base::{
        Domain, UpdateKeyMulti,
        pool::{NodeId, NodePool},
        registry::StateRegistry,
        step::{AlgorithmStatus, HaltReason},
    },
    structures::binary_heap_multi::{BinaryHeapMulti, WhichHeap},
};
use std::hash::Hash;

#[derive(Debug)]
pub struct OpenStepper {
    open: BinaryHeapMulti<FNodeId, Node>,
}

impl OpenStepper {
    pub fn new() -> Self {
        Self {
            open: BinaryHeapMulti::new(WhichHeap::Alpha),
        }
    }

    pub fn init(&mut self, start_node: NodeId, pool: &mut NodePool<Node>) {
        self.open.insert(start_node.into(), pool);
    }

    pub(super) fn step<
        State: Eq + Hash,
        Dom: Domain<TStateReg = StateReg>,
        StateReg: StateRegistry<State>,
    >(
        &mut self,
        ctx: &mut Ctx,
        rect: &mut RectangleStepper,
        dom: &Dom,
        reg: &mut StateReg,
        pool: &mut NodePool<Node>,
    ) -> Result<StepperStatus, String> {
        debug!("STEP OPEN");

        let nid = loop {
            let Some(nid): Option<NodeId> = self.open.extract(pool).map(Into::into) else {
                debug_assert!(!rect.is_empty());
                return Ok(Into::<StepperStatus>::into(AlgorithmStatus::Halt(
                    HaltReason::FrontierEmpty,
                )));
            };
            rect.remove_at_depth(nid.into(), pool[nid].depth, pool)
                .unwrap_or_else(|e| {
                    panic!(
                        "could not remove {nid:?} from rect at depth {}; received error: '{e}'",
                        pool[nid].depth,
                    )
                });
            if !prune_node_f_gte_incumbent_g(nid, ctx, pool) {
                break nid;
            }
        };
        process_node(nid, ctx, self, rect, dom, reg, pool)
    }

    pub fn f_min(&self, pool: &NodePool<Node>) -> Option<FValue> {
        if let Some(front) = self.open.peek() {
            let n: &Node = &pool[Into::<NodeId>::into(front)];
            Some(n.g + n.h)
        } else {
            None
        }
    }
    pub(super) fn is_empty(&self) -> bool {
        self.open.is_empty()
    }
    pub(super) fn insert(&mut self, nid: FNodeId, pool: &mut NodePool<Node>) {
        debug!("inserting {nid} into open");
        self.open.insert(nid, pool);
    }
    pub(super) fn fix_order(
        &mut self,
        nid: FNodeId,
        pool: &mut NodePool<Node>,
    ) -> Result<(), String> {
        self.open.fix_order_for_node(nid, pool)
    }
    pub fn remove(&mut self, nid: FNodeId, pool: &mut NodePool<Node>) -> Result<(), String> {
        debug!("OPEN: WILL ATTEMPT TO REMOVE NID {nid}");
        self.open.remove(nid, pool)
    }
}
