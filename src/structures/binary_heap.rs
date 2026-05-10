use std::marker::PhantomData;

use crate::base::{
    Comparable, Open, UpdateKey, Updateable,
    pool::{NodeId, NodePool},
};

pub trait HeapIndex<NodeIdT, NodeT> {
    fn record(&mut self, nid: NodeIdT, hix: usize, pool: &NodePool<NodeT>);
    fn forget(&mut self, nid: NodeIdT, pool: &NodePool<NodeT>);
    fn position_of(&self, nid: NodeIdT, pool: &NodePool<NodeT>) -> Option<usize>;
}

#[derive(Default)]
pub struct NoIndex;

impl<T: Copy, NodeT> HeapIndex<T, NodeT> for NoIndex {
    #[inline(always)]
    fn record(&mut self, _nid: T, _hix: usize, _pool: &NodePool<NodeT>) {}
    #[inline(always)]
    fn forget(&mut self, _nid: T, _pool: &NodePool<NodeT>) {}
    #[inline(always)]
    fn position_of(&self, _nid: T, _pool: &NodePool<NodeT>) -> Option<usize> {
        None
    }
}

#[derive(Default)]
pub struct NodeIndex;

impl<T, NodeT> HeapIndex<T, NodeT> for NodeIndex
where
    T: Copy + Into<NodeId>,
    NodeT: Updateable,
{
    fn record(&mut self, nid: T, hix: usize, pool: &NodePool<NodeT>) {

        pool[nid.into()].set_hix(hix as u32);
    }
    fn forget(&mut self, nid: T, pool: &NodePool<NodeT>) {
        pool[nid.into()].clear_hix();
    }
    fn position_of(&self, nid: T, pool: &NodePool<NodeT>) -> Option<usize> {
        pool[nid.into()].get_hix().map(|h| h as usize)
    }
}

pub type BinaryHeapUpdateable<NodeIdT, NodeT, Ctx = ()> =
    BinaryHeap<NodeIdT, NodeT, Ctx, NodeIndex>;

pub struct BinaryHeap<NodeIdT, NodeT, Ctx = (), Idx = NoIndex> {
    data: Vec<NodeIdT>,
    ctx: Ctx,
    idx: Idx,
    _nodet: PhantomData<NodeT>,
}

impl<NodeIdT, NodeT, Ctx, Idx> BinaryHeap<NodeIdT, NodeT, Ctx, Idx>
where
    Ctx: Default,
    Idx: Default,
{
    pub fn new() -> Self {
        Self::new_with(Ctx::default())
    }
}

impl<NodeIdT, NodeT, Ctx, Idx> BinaryHeap<NodeIdT, NodeT, Ctx, Idx>
where
    Idx: Default,
{
    pub fn new_with(ctx: Ctx) -> Self {
        Self {
            data: Vec::new(),
            ctx,
            idx: Idx::default(),
            _nodet: PhantomData,
        }
    }
}

impl<TNodeId, TNode, Ctx, Idx> Open for BinaryHeap<TNodeId, TNode, Ctx, Idx>
where
    TNodeId: Comparable<TNodeId, TNode, Ctx> + Into<NodeId> + From<NodeId> + Copy,
    Idx: HeapIndex<TNodeId, TNode>,
{
    type Ctx = Ctx;
    type TOpenNodeId = TNodeId;
    type TOpenNode = TNode;

    fn insert(&mut self, nid: TNodeId, pool: &NodePool<TNode>) {
        let hix = self.data.len();
        self.data.push(nid);
        self.idx.record(nid, hix, pool);
        self.pull_up(hix, pool);
    }

    fn extract(&mut self, pool: &NodePool<TNode>) -> Option<TNodeId> {
        match self.data.len() {
            0 => None,
            1 => {
                let ret = self.data.pop().unwrap();
                self.idx.forget(ret, pool);
                Some(ret)
            }
            _ => {
                let ret = self.data.swap_remove(0);
                self.idx.forget(ret, pool);
                self.idx.record(self.data[0], 0, pool);
                self.push_down(0, pool);
                Some(ret)
            }
        }
    }
    fn _peek(&self) -> Option<TNodeId> {
        match self.data.len() {
            0 => None,
            _ => self.data.first().copied(),
        }
    }
}

impl<TNodeId, TNode, Ctx, Idx> BinaryHeap<TNodeId, TNode, Ctx, Idx>
where
    TNodeId: Comparable<TNodeId, TNode, Ctx> + From<NodeId> + Into<NodeId> + Copy,
    Idx: HeapIndex<TNodeId, TNode>,
{
    fn pull_up(&mut self, hix: usize, pool: &NodePool<TNode>) {
        if hix != 0 {
            let e: TNodeId = self.data[hix];
            let p_hix = parent(hix);
            let p: TNodeId = self.data[p_hix];
            if !p.node_le(&e, &self.ctx, pool) {
                self.swap(hix, p_hix, pool);
                self.pull_up(p_hix, pool);
            }
        }
    }

    fn swap(&mut self, hix_a: usize, hix_b: usize, pool: &NodePool<TNode>) {
        self.data.swap(hix_a, hix_b);
        self.idx.record(self.data[hix_a], hix_a, pool);
        self.idx.record(self.data[hix_b], hix_b, pool);
    }

    fn push_down(&mut self, hix: usize, pool: &NodePool<TNode>) {
        let mut best_hix = hix;

        if let Some(lc_hix) = self.checked_left(hix) {
            let best: TNodeId = self.data[best_hix];
            let lc: TNodeId = self.data[lc_hix];
            if !best.node_le(&lc, &self.ctx, pool) {
                best_hix = lc_hix;
            }
        }
        if let Some(rc_hix) = self.checked_right(hix) {
            let best: TNodeId = self.data[best_hix];
            let rc: TNodeId = self.data[rc_hix];
            if !best.node_le(&rc, &self.ctx, pool) {
                best_hix = rc_hix;
            }
        }
        if best_hix != hix {
            self.swap(best_hix, hix, pool);
            self.push_down(best_hix, pool);
        }
    }

    fn checked_left(&self, hix: usize) -> Option<usize> {
        let lc = left(hix);
        if lc < self.data.len() { Some(lc) } else { None }
    }

    fn checked_right(&self, hix: usize) -> Option<usize> {
        let rc = right(hix);
        if rc < self.data.len() { Some(rc) } else { None }
    }
}

impl<TNodeId, TNode, Ctx, Idx> UpdateKey for BinaryHeap<TNodeId, TNode, Ctx, Idx>
where
    TNodeId: Comparable<TNodeId, TNode, Ctx> + From<NodeId> + Into<NodeId> + Copy,
    Idx: HeapIndex<TNodeId, TNode>,
{
    type TNodeId = TNodeId;
    type TNode = TNode;

    fn contains(&self, nid: Self::TNodeId, pool: &NodePool<Self::TNode>) -> bool {
        self.idx.position_of(nid, pool).is_some()
    }

    fn update_key(
        &mut self,
        nid: Self::TNodeId,
        _new_value: f32,
        pool: &NodePool<Self::TNode>,
    ) -> Result<(), String> {
        let hix = self
            .idx
            .position_of(nid, pool)
            .ok_or_else(|| "update_key: node not in heap".to_string())?;
        self.pull_up(hix, pool);
        let hix = self
            .idx
            .position_of(nid, pool)
            .expect("node lost from index during pull_up");
        self.push_down(hix, pool);
        Ok(())
    }
}

fn parent(i: usize) -> usize {
    debug_assert!(i > 0);
    (i - 1) / 2
}

fn left(i: usize) -> usize {
    2 * i + 1
}

fn right(i: usize) -> usize {
    2 * i + 2
}
