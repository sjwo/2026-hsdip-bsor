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
pub struct DNodeId(NodeId);

impl std::fmt::Display for DNodeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Dnid:{}", self.0)
    }
}

impl ComparableMulti<DNodeId, Node, ()> for DNodeId {
    fn node_le(
        &self,
        other: &Self,
        _ctx: &(),
        _idx_handle: &WhichHeap,
        node_pool: &NodePool<Node>,
    ) -> bool {
        let s = &node_pool[self.0];
        let o = &node_pool[other.0];
        let d_cmp =
            s.d.partial_cmp(&o.d)
                .unwrap_or_else(|| panic!("uncomparable d values {:?}, {:?}", s.d, o.d));
        match d_cmp {
            Ordering::Less => true,
            Ordering::Greater => false,
            Ordering::Equal => {
                let sh = s.h;
                let oh = o.h;
                let f_cmp = (s.g + sh).partial_cmp(&(o.g + oh));
                match f_cmp.unwrap_or_else(|| {
                    panic!(
                        "uncomparable f values {:?} + {:?} = {:?}, {:?} + {:?} = {:?}",
                        s.g,
                        sh,
                        s.g + sh,
                        o.g,
                        oh,
                        o.g + oh
                    )
                }) {
                    Ordering::Less => true,
                    Ordering::Greater => false,
                    Ordering::Equal => sh <= oh,
                }
            }
        }
    }
}

impl From<NodeId> for DNodeId {
    fn from(nid: NodeId) -> Self {
        Self(nid)
    }
}

impl From<DNodeId> for NodeId {
    fn from(nid: DNodeId) -> NodeId {
        nid.0
    }
}
