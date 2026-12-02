use std::iter::Zip;

use lsm_tree::avtrees::*;
use lsm_tree::util::as_string;

#[test]
fn avl_tst1() {
    let mut tree = AVLTree::new();

    tree.insert("1", "111");
    assert_eq!(tree.get_size(), 4);
    tree.insert("2", "111");
    assert_eq!(tree.get_size(), 8);
    tree.insert("3", "1");
    assert_eq!(tree.get_size(), 10);
    // insert to same index
    tree.insert("1", "1");
    assert_eq!(tree.get_size(), 8);
    tree.delete("1");
    assert_eq!(tree.get_size(), 7);
}

#[test]
fn tombstone_semantics() {
    let mut t = AVLTree::new();
    t.insert("a", "1");
    t.delete("a");
    assert_eq!(t.search("a"), Returns::Deleted);
    t.delete("zzz");
    assert_eq!(t.search("zzz"), Returns::Deleted);
    t.insert("a", "2");
    assert_eq!(t.search("a"), Returns::Found("2"));
    assert_eq!(t.search("nope"), Returns::NotFound);
}

#[test]
fn size_tracking() {
    let mut t = AVLTree::new();
    t.insert("a", "111");
    assert_eq!(t.get_size(), 4);
    t.insert("a", "1");
    assert_eq!(t.get_size(), 2);
    t.delete("a");
    assert_eq!(t.get_size(), 1);
    t.delete("zzz");
    assert_eq!(t.get_size(), 4);
    t.insert("a", "22");
    assert_eq!(t.get_size(), 6);
}

#[test]
fn empty_tree() {
    let t = AVLTree::new();
    assert!(t.inorder_travelsal().is_empty());
}

#[test]
fn sorted_regardless_of_insert_order() {
    let mut t = AVLTree::new();
    let mut expected = vec!["a", "d", "s", "e", "k", "y", "z", "g", "p","1","2","3","4","5","100"];

    for k in &expected {
        t.insert(k, "value");
    }
    expected.sort();

    let keys: Vec<String> = as_string(&t).into_iter().map(|(k, _, _)| k).collect();
    assert_eq!(keys, expected);
}