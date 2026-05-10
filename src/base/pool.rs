use std::ops::{Index, IndexMut};

#[derive(Copy, Debug, Clone, PartialEq, Eq, Hash)]
pub struct NodeId(u32);

impl std::fmt::Display for NodeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "nid:{}", self.0)
    }
}

#[derive(Debug)]
pub struct NodePool<Node>(Pool<Node>);

impl From<usize> for NodeId {
    fn from(v: usize) -> Self {
        Self(u32::try_from(v).expect("NodeId overflow: pool exceeded u32::MAX entries"))
    }
}

impl From<NodeId> for usize {
    fn from(v: NodeId) -> Self {
        v.0 as usize
    }
}

impl<TNode: std::fmt::Debug> NodePool<TNode> {
    pub fn new() -> Self {
        Self(Pool::new())
    }
    pub fn insert(&mut self, new: TNode) -> NodeId {
        self.0.insert(new).into()
    }
    pub fn _get(&self, node_id: NodeId) -> Option<&TNode> {
        self.0._get(node_id.0 as usize)
    }
}

#[derive(Debug)]
struct Pool<V> {
    elements: Vec<Option<V>>,
    freed: Vec<usize>,
    size: usize,
}

impl<V: std::fmt::Debug> Pool<V> {
    fn new() -> Self {
        Self {
            elements: Vec::new(),
            freed: Vec::new(),
            size: 0,
        }
    }

    pub fn insert(&mut self, new_element: V) -> usize {
        self.size += 1;
        if self.freed.is_empty() {
            let ix = self.elements.len();
            self.elements.push(Some(new_element));
            ix
        } else {
            let ix = self.freed.pop().unwrap();
            self.elements[ix] = Some(new_element);
            ix
        }
    }

    pub fn _iter_some(&self) -> impl Iterator<Item = &V> {
        self.elements.iter().filter_map(|x| x.as_ref())
    }

    pub fn _get(&self, ix: usize) -> Option<&V> {
        self.elements[ix].as_ref()
    }

    pub fn _delete(&mut self, ix: usize) {
        self.elements[ix] = None;
        self.size -= 1;
        self.freed.push(ix);
    }
}

impl<V> Index<usize> for Pool<V> {
    type Output = V;
    fn index(&self, index: usize) -> &Self::Output {
        self.elements[index]
            .as_ref()
            .expect("attempted to access element already freed from pool")
    }
}

impl<V> IndexMut<usize> for Pool<V> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        self.elements[index]
            .as_mut()
            .expect("attempted to access element already freed from pool")
    }
}

impl<Node> Index<NodeId> for NodePool<Node> {
    type Output = Node;
    fn index(&self, index: NodeId) -> &Self::Output {
        self.0.elements[index.0 as usize]
            .as_ref()
            .expect("attempted to access element already freed from pool")
    }
}

impl<Node> IndexMut<NodeId> for NodePool<Node> {
    fn index_mut(&mut self, index: NodeId) -> &mut Self::Output {
        self.0.elements[index.0 as usize]
            .as_mut()
            .expect("attempted to access element already freed from pool")
    }
}

impl<Node> Index<&NodeId> for NodePool<Node> {
    type Output = Node;
    fn index(&self, index: &NodeId) -> &Self::Output {
        self.0.elements[index.0 as usize]
            .as_ref()
            .expect("attempted to access element already freed from pool")
    }
}

impl<V> IndexMut<&NodeId> for NodePool<V> {
    fn index_mut(&mut self, index: &NodeId) -> &mut Self::Output {
        self.0.elements[index.0 as usize]
            .as_mut()
            .expect("attempted to access element already freed from pool")
    }
}
