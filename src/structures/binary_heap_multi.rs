use std::marker::PhantomData;

use crate::base::{
    ComparableMulti, UpdateKeyMulti, UpdateableMulti,
    pool::{NodeId, NodePool},
};

#[derive(Default, Debug)]
pub enum WhichHeap {
    #[default]
    Alpha,
    Bravo,
}

#[derive(Debug)]
pub struct BinaryHeapMulti<NodeIdT, TNode, Ctx = ()> {
    data: Vec<NodeIdT>,
    ctx: Ctx,
    idx_handle: WhichHeap,
    _nodet: PhantomData<TNode>,
}

impl<TNodeId, TNode, Ctx> BinaryHeapMulti<TNodeId, TNode, Ctx>
where
    Ctx: Default,
    TNodeId: ComparableMulti<TNodeId, TNode, Ctx> + From<NodeId> + Into<NodeId> + Copy,
    TNode: UpdateableMulti,
{
    pub fn new(idx_handle: WhichHeap) -> Self {
        Self::new_with(Ctx::default(), idx_handle)
    }

    pub fn new_with(ctx: Ctx, idx_handle: WhichHeap) -> Self {
        Self {
            data: Vec::new(),
            ctx,
            idx_handle,
            _nodet: PhantomData,
        }
    }
    pub fn insert(&mut self, nid: TNodeId, pool: &mut NodePool<TNode>) {
        let hix = self.data.len();
        self.data.push(nid);
        pool[nid.into()].set_hix(hix as u32, &self.idx_handle);
        self.pull_up(hix, pool);
    }

    pub fn extract(&mut self, pool: &mut NodePool<TNode>) -> Option<TNodeId> {
        match self.data.len() {
            0 => None,
            1 => {
                let ret = self.data.pop().unwrap();
                pool[ret.into()].clear_hix(&self.idx_handle);
                Some(ret)
            }
            _ => {
                let ret = self.data.swap_remove(0);
                pool[ret.into()].clear_hix(&self.idx_handle);
                pool[self.data[0].into()].set_hix(0, &self.idx_handle);
                self.push_down(0, pool);
                Some(ret)
            }
        }
    }

    pub fn peek(&self) -> Option<TNodeId> {
        match self.data.len() {
            0 => None,
            _ => self.data.first().copied(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn remove(&mut self, nid: TNodeId, pool: &mut NodePool<TNode>) -> Result<(), String> {
        let hix = pool[nid.into()]
            .get_hix(&self.idx_handle)
            .expect("attempted to remove node that is not in heap");
        self.data.swap_remove(hix as usize);
        pool[nid.into()].clear_hix(&self.idx_handle);

        if (hix as usize) < self.data.len() {
            pool[self.data[hix as usize].into()].set_hix(hix, &self.idx_handle);
            self.fix_order_at_hix(hix as usize, pool)
        } else {
            Ok(())
        }
    }
    pub fn len(&self) -> usize {
        self.data.len()
    }

    fn pull_up(&mut self, hix: usize, pool: &mut NodePool<TNode>) -> usize {
        if hix != 0 {
            let e: TNodeId = self.data[hix];
            let p_hix = parent(hix);
            let p: TNodeId = self.data[p_hix];
            if !p.node_le(&e, &self.ctx, &self.idx_handle, pool) {
                self.swap(hix, p_hix, pool);
                self.pull_up(p_hix, pool)
            } else {
                hix
            }
        } else {
            hix
        }
    }

    fn swap(&mut self, hix_a: usize, hix_b: usize, pool: &mut NodePool<TNode>) {
        self.data.swap(hix_a, hix_b);
        pool[self.data[hix_a].into()].set_hix(hix_a as u32, &self.idx_handle);
        pool[self.data[hix_b].into()].set_hix(hix_b as u32, &self.idx_handle);
    }

    fn push_down(&mut self, hix: usize, pool: &mut NodePool<TNode>) {
        let mut best_hix = hix;

        if let Some(lc_hix) = self.checked_left(hix) {
            let best: TNodeId = self.data[best_hix];
            let lc: TNodeId = self.data[lc_hix];
            if !best.node_le(&lc, &self.ctx, &self.idx_handle, pool) {
                best_hix = lc_hix;
            }
        }
        if let Some(rc_hix) = self.checked_right(hix) {
            let best: TNodeId = self.data[best_hix];
            let rc: TNodeId = self.data[rc_hix];
            if !best.node_le(&rc, &self.ctx, &self.idx_handle, pool) {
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

    fn fix_order_at_hix(&mut self, hix: usize, pool: &mut NodePool<TNode>) -> Result<(), String> {
        let hix = self.pull_up(hix, pool);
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

impl<TNodeId, TNode: UpdateableMulti, Ctx: Default> UpdateKeyMulti
    for BinaryHeapMulti<TNodeId, TNode, Ctx>
where
    TNodeId:
        ComparableMulti<TNodeId, TNode, Ctx> + From<NodeId> + Into<NodeId> + Copy + std::fmt::Debug,
{
    type TNodeId = TNodeId;
    type TNode = TNode;

    fn _contains(&self, nid: Self::TNodeId, pool: &NodePool<Self::TNode>) -> bool {
        pool[nid.into()].get_hix(&self.idx_handle).is_some()
    }

    fn fix_order_for_node(
        &mut self,
        nid: Self::TNodeId,
        pool: &mut NodePool<Self::TNode>,
    ) -> Result<(), String> {
        let hix = pool[nid.into()]
            .get_hix(&self.idx_handle)
            .ok_or_else(|| format!("fix_order: node {nid:?} not in heap {:?}", self.idx_handle))?
            as usize;
        self.fix_order_at_hix(hix, pool)
    }
}
