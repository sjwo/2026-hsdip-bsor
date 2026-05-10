use crate::{
    algorithms::{
        DuplicateHandlingPolicy,
        best_first::{BestFirstBase, BestFirstNode, COMMON_FLAGS},
    },
    base::{
        AlgorithmFactory, Comparable,
        parameter::{
            Configuration, Constraint, Parameterized, Positional, Schema, SchemaKind, Type,
        },
        pool::{NodeId, NodePool},
    },
    structures::binary_heap::BinaryHeapUpdateable,
};
use std::cmp::Ordering;

pub type WAstar = BestFirstBase<BinaryHeapUpdateable<WAstarNodeId, BestFirstNode, f32>>;

#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct WAstarNodeId(NodeId);

impl Comparable<WAstarNodeId, BestFirstNode, f32> for WAstarNodeId {
    fn node_le(&self, other: &Self, weight: &f32, pool: &NodePool<BestFirstNode>) -> bool {
        let self_node = &pool[self.0];
        let other_node = &pool[other.0];
        let self_f = self_node.g + weight * self_node.h;
        let other_f = other_node.g + weight * other_node.h;
        match self_f.partial_cmp(&other_f).unwrap_or_else(|| {
            panic!(
                "uncomparable f values: self (g, h): ({}, {}), other (g, h): ({}, {})",
                self_node.g, self_node.h, other_node.g, other_node.h
            )
        }) {
            Ordering::Less => true,
            Ordering::Equal => self_node.h <= other_node.h,
            Ordering::Greater => false,
        }
    }
}

impl From<NodeId> for WAstarNodeId {
    fn from(nid: NodeId) -> Self {
        Self(nid)
    }
}

impl From<WAstarNodeId> for NodeId {
    fn from(nid: WAstarNodeId) -> NodeId {
        nid.0
    }
}

impl Parameterized for WAstar {
    fn schema() -> Schema {
        Schema {
            name: "wastar",
            kind: SchemaKind::Algorithm,
            description: "Weighted A* search",
            positionals: &[Positional {
                name: "weight",
                description: "scalar weight applied to heuristic",
                value_type: Type::F64,
                constraints: &[Constraint::RangeF64Inclusive {
                    min: Some(1.0),
                    max: None,
                }],
            }],
            flags: COMMON_FLAGS,
        }
    }
}

impl AlgorithmFactory for WAstar {
    fn new(conf: &Configuration) -> Self {

        let weight = conf.f64("weight") as f32;
        let dup = conf.parsed::<DuplicateHandlingPolicy>("dup");
        BestFirstBase::new(BinaryHeapUpdateable::new_with(weight), dup)
    }
}
