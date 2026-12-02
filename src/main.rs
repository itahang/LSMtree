use lsm_tree::avtrees::AVLTree;

fn main() {
    let mut t = AVLTree::new();
    t.insert("key", "value");
    t.insert("key2", "value");
    t.insert("key100", "value");
    t.insert("1", "value");
    t.insert("-1", "value");

    let sorted = t.inorder_travelsal();
    for item in sorted {
        let key = std::str::from_utf8(item.0).expect("Invalid UTF-8");
        let value = std::str::from_utf8(item.1).expect("Invalid UTF-8");

        println!("keys:{} {} ", key, value);
    }
}
