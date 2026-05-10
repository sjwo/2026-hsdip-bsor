use std::cmp::Ordering;

use crate::{
    algorithms::round_robin_rectangle::node::Node,
    base::{
        ComparableMulti,
        pool::{NodeId, NodePool},
    },
    structures::binary_heap_multi::WhichHeap,
};

#[derive(Copy, Debug, Clone, PartialEq, Eq, Hash)]
pub struct FNodeId(NodeId);

impl std::fmt::Display for FNodeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Fnid:{}", self.0)
    }
}

impl ComparableMulti<FNodeId, Node, ()> for FNodeId {
    fn node_le(
        &self,
        other: &Self,
        _ctx: &(),
        _idx_handle: &WhichHeap,
        node_pool: &NodePool<Node>,
    ) -> bool {
        let s = &node_pool[self.0];
        let o = &node_pool[other.0];
        let sh = s.h;
        let oh = o.h;
        let f_cmp = (s.g + sh)
            .partial_cmp(&(o.g + oh))
            .unwrap_or_else(|| panic!("uncomparable f values"));
        match f_cmp {
            Ordering::Less => true,
            Ordering::Equal => sh <= oh,
            Ordering::Greater => false,
        }
    }
}

impl From<NodeId> for FNodeId {
    fn from(nid: NodeId) -> Self {
        Self(nid)
    }
}

impl From<FNodeId> for NodeId {
    fn from(nid: FNodeId) -> NodeId {
        nid.0
    }
}
