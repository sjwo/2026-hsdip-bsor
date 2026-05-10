use std::collections::HashMap;
use std::hash::Hash;
use std::ops::AddAssign;

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct StateId(usize);

impl std::fmt::Display for StateId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "sid:{}", self.0)
    }
}

impl From<usize> for StateId {
    fn from(v: usize) -> Self {
        Self(v)
    }
}

impl From<u64> for StateId {
    fn from(v: u64) -> Self {
        debug_assert!(std::mem::size_of::<u64>() == std::mem::size_of::<usize>());
        Self(v as usize)
    }
}

impl From<StateId> for u64 {
    fn from(id: StateId) -> Self {
        debug_assert!(std::mem::size_of::<u64>() == std::mem::size_of::<usize>());
        id.0 as u64
    }
}

impl AddAssign<usize> for StateId {
    fn add_assign(&mut self, rhs: usize) {
        self.0 += rhs
    }
}

pub trait StateRegistry<State>
where
    State: Eq + Hash,
{
    fn new() -> Self;
    fn _contains(&self, state: &State) -> bool;
    fn _get_id(&self, state: &State) -> Option<StateId>;
    fn insert_if_novel(&mut self, state: State) -> StateId;
}

pub struct _InternStateRegistry<State> {
    data: HashMap<State, StateId>,
    _next_id: StateId,
}

impl<State: Eq + Hash> StateRegistry<State> for _InternStateRegistry<State> {
    fn new() -> Self {
        Self {
            data: HashMap::new(),
            _next_id: Default::default(),
        }
    }
    fn _contains(&self, state: &State) -> bool {
        self.data.contains_key(state)
    }
    fn _get_id(&self, state: &State) -> Option<StateId> {
        self.data.get(state).copied()
    }
    fn insert_if_novel(&mut self, state: State) -> StateId {
        let next = &mut self._next_id;
        *self.data.entry(state).or_insert({
            let ret = *next;
            *next += 1;
            ret
        })
    }
}
