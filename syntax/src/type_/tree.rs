/// A tree value.
///
/// A node has an optional left subtree, a root value and an optional right
/// subtree. At least one child must be present; leaves only occur as children.
/// Use [`Tree::leaf`] to construct a child leaf and [`Tree::new`] to construct
/// a node.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Tree<T> {
    left: Option<Box<Tree<T>>>,
    root: Box<T>,
    right: Option<Box<Tree<T>>>,
}

impl<T> Tree<T> {
    pub fn leaf(root: T) -> Self {
        Self { left: None, root: Box::new(root), right: None }
    }

    pub fn new(left: Option<Box<Tree<T>>>, root: T, right: Option<Box<Tree<T>>>) -> Self {
        debug_assert!(left.is_some() || right.is_some(), "a tree node needs a child");
        Self { left, root: Box::new(root), right }
    }

    pub fn root(&self) -> &T {
        &self.root
    }

    pub fn into_root(self) -> T {
        *self.root
    }

    pub fn left(&self) -> Option<&Tree<T>> {
        self.left.as_deref()
    }

    pub fn right(&self) -> Option<&Tree<T>> {
        self.right.as_deref()
    }

    pub fn is_leaf(&self) -> bool {
        self.left.is_none() && self.right.is_none()
    }
}
