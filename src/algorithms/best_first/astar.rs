use crate::{
    algorithms::{
        DuplicateHandlingPolicy,
        best_first::{BestFirstBase, BestFirstNode, COMMON_FLAGS},
    },
    base::{
        AlgorithmFactory, Comparable,
        parameter::{Configuration, Parameterized, Schema, SchemaKind},
        pool::{NodeId, NodePool},
    },
    structures::binary_heap::BinaryHeapUpdateable,
};
use std::cmp::Ordering;

pub type Astar = BestFirstBase<BinaryHeapUpdateable<AstarNodeId, BestFirstNode>>;

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct AstarNodeId(NodeId);

impl Comparable<AstarNodeId, BestFirstNode, ()> for AstarNodeId {
    fn node_le(&self, other: &Self, _ctx: &(), node_pool: &NodePool<BestFirstNode>) -> bool {
        let self_ref = &node_pool[self.0];
        let other_ref = &node_pool[other.0];
        let self_h = self_ref.h;
        let other_h = other_ref.h;
        let f_cmp = (self_ref.g + self_h)
            .partial_cmp(&(other_ref.g + other_h))
            .unwrap_or_else(|| {
                panic!(
                    "uncomparable f values: self (g, h): ({}, {}), other (g, h): ({}, {})",
                    self_ref.g, self_h, other_ref.g, other_h
                )
            });
        match f_cmp {
            Ordering::Less => true,
            Ordering::Equal => self_h <= other_h,
            Ordering::Greater => false,
        }
    }
}

impl From<NodeId> for AstarNodeId {
    fn from(nid: NodeId) -> Self {
        Self(nid)
    }
}

impl From<AstarNodeId> for NodeId {
    fn from(nid: AstarNodeId) -> NodeId {
        nid.0
    }
}

impl Parameterized for Astar {
    fn schema() -> Schema {
        Schema {
            name: "astar",
            kind: SchemaKind::Algorithm,
            description: "A* search",
            positionals: &[],
            flags: COMMON_FLAGS,
        }
    }
}

impl AlgorithmFactory for Astar {
    fn new(conf: &Configuration) -> Self {
        let dup = conf.parsed::<DuplicateHandlingPolicy>("dup");
        BestFirstBase::new(BinaryHeapUpdateable::new(), dup)
    }
}
