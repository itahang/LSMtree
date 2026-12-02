#[derive(Debug, Clone)]
pub struct AVLNode {
    pub key: String,
    pub value: String,
    pub left: Option<Box<AVLNode>>,
    pub right: Option<Box<AVLNode>>,
    pub height: u32,
    pub deleted: bool,
}

impl AVLNode {
    pub fn new(key: &str, value: &str) -> Self {
        Self {
            key: key.to_string(),
            value: value.to_string(),
            left: None,
            right: None,
            height: 0,
            deleted: false,
        }
    }
    pub fn set_deletion(&mut self) {
        self.deleted = true;
    }
}

#[derive(Debug, PartialEq)]
pub enum Returns<'a> {
    Found(&'a str),
    NotFound,
    Deleted,
}

#[derive(Debug, Clone)]
pub struct AVLTree {
    pub root: Option<Box<AVLNode>>,
    size: usize,
}

impl AVLTree {
    pub fn new() -> Self {
        Self {
            root: None,
            size: 0,
        }
    }
    pub fn get_size(&self) -> usize {
        self.size
    }

    pub fn insert(&mut self, key: &str, value: &str) -> bool {
        let mut current = &mut self.root;

        loop {
            match current {
                None => {
                    let insert_value = Some(Box::new(AVLNode::new(key, value)));
                    *current = insert_value;
                    self.size += key.len() + value.len();
                    break;
                }
                Some(node) => {
                    if key < node.key.as_str() {
                        current = &mut node.left;
                    } else if key > node.key.as_str() {
                        current = &mut node.right;
                    } else {
                        if node.deleted {
                            node.deleted = false;
                        }
                        self.size = self.size - node.value.len() + value.len();
                        node.value = value.to_string();
                        break;
                    }
                }
            }
        }
        return true;
    }

    /// Search for the `k:v` pair in the Tree and returns `Value` if found
    pub fn search<'a>(&'a self, key: &str) -> Returns<'a> {
        let mut current = &self.root;

        loop {
            match current {
                None => {
                    return Returns::NotFound;
                }
                Some(node) => {
                    if key < node.key.as_str() {
                        current = &node.left;
                    } else if key > node.key.as_str() {
                        current = &node.right;
                    } else {
                        if node.deleted {
                            return Returns::Deleted;
                        }
                        return Returns::Found(node.value.as_str());
                    }
                }
            }
        }
    }

    /// Deletes the `k:v` pair by setting the `deleted` flag to true
    pub fn delete(&mut self, key: &str) {
        let mut current = &mut self.root;

        loop {
            match current {
                None => {
                    let mut node = AVLNode::new(key, "");
                    node.set_deletion();
                    let insert_value = Some(Box::new(node));
                    *current = insert_value;
                    self.size += key.len();
                    return;
                }
                Some(node) => {
                    if key < node.key.as_str() {
                        current = &mut node.left;
                    } else if key > node.key.as_str() {
                        current = &mut node.right;
                    } else {
                        node.deleted = true;
                        self.size -= node.value.len();
                        node.value.clear();
                        break;
                    }
                }
            }
        }
    }

    fn inorder_inner<'a>(
        root: &'a Option<Box<AVLNode>>,
        res: &mut Vec<(&'a [u8], &'a [u8], bool)>,
    ) {
        match root {
            None => {
                return;
            }
            Some(node) => {
                AVLTree::inorder_inner(&node.left, res);
                res.push((node.key.as_bytes(), node.value.as_bytes(), node.deleted));
                AVLTree::inorder_inner(&node.right, res);
            }
        }
    }

    pub fn inorder_travelsal(&self) -> Vec<(&[u8], &[u8], bool)> {
        let mut res = Vec::<(&[u8], &[u8], bool)>::new();
        AVLTree::inorder_inner(&self.root, &mut res);
        return res;
    }
}
