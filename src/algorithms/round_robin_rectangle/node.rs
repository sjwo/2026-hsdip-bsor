use crate::{
    algorithms::{
        Traceable,
        round_robin_rectangle::values::{DValue, Depth, FValue, GValue, HValue},
    },
    base::{NodeFactory, UpdateableMulti, pool::NodeId, registry::StateId},
    structures::binary_heap_multi::WhichHeap,
};

#[derive(Debug)]
pub struct Node {
    pub sid: StateId,
    pub depth: Depth,
    pub g: GValue,
    pub d: DValue,
    pub h: HValue,
    pub parent: Option<NodeId>,
    hix_global: Option<HixGlobal>,
    hix_rect: Option<HixRect>,
}

impl Node {
    pub fn new_child(
        state_id: StateId,
        depth: Depth,
        g: GValue,
        d: DValue,
        h: HValue,
        parent: NodeId,
    ) -> Self {
        Self {
            sid: state_id,
            depth,
            g,
            d,
            h,
            parent: parent.into(),
            hix_global: None,
            hix_rect: None,
        }
    }
}

impl Node {
    pub fn _f(&self) -> FValue {
        self.g + self.h
    }
}

impl NodeFactory for Node {
    fn new_start(state_id: StateId, d: f32, h: f32) -> Self {
        Node {
            sid: state_id,
            depth: Default::default(),
            g: 0.0.into(),
            d: d.into(),
            h: h.into(),
            parent: None,
            hix_global: None,
            hix_rect: None,
        }
    }
}

impl Traceable for Node {
    fn state_id(&self) -> StateId {
        self.sid
    }
    fn parent(&self) -> Option<NodeId> {
        self.parent
    }
}

impl UpdateableMulti for Node {
    fn set_hix(&mut self, hix: u32, idx_handle: &WhichHeap) {
        match idx_handle {
            WhichHeap::Alpha => self.hix_global = Some(hix.into()),
            WhichHeap::Bravo => self.hix_rect = Some(hix.into()),
        }
    }
    fn clear_hix(&mut self, idx_handle: &WhichHeap) {
        match idx_handle {
            WhichHeap::Alpha => self.hix_global = None,
            WhichHeap::Bravo => self.hix_rect = None,
        }
    }
    fn get_hix(&self, idx_handle: &WhichHeap) -> Option<u32> {
        match idx_handle {
            WhichHeap::Alpha => self.hix_global.map(|hix| hix.into()),
            WhichHeap::Bravo => self.hix_rect.map(|hix| hix.into()),
        }
    }
    fn is_in(&self, idx_handle: &WhichHeap) -> bool {
        match idx_handle {
            WhichHeap::Alpha => self.hix_global.is_some(),
            WhichHeap::Bravo => self.hix_rect.is_some(),
        }
    }
}

#[derive(Copy, Debug, Clone)]
pub struct HixGlobal(u32);

impl From<u32> for HixGlobal {
    fn from(value: u32) -> Self {
        Self(value)
    }
}

impl From<HixGlobal> for u32 {
    fn from(value: HixGlobal) -> Self {
        value.0
    }
}

#[derive(Copy, Clone, Debug)]
pub struct HixRect(u32);

impl From<u32> for HixRect {
    fn from(value: u32) -> Self {
        Self(value)
    }
}

impl From<HixRect> for u32 {
    fn from(value: HixRect) -> Self {
        value.0
    }
}
