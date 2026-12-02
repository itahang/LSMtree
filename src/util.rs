use crate::avtrees::AVLTree;

pub fn as_string(t: & AVLTree) -> Vec<(String, String, bool)> {
    t.inorder_travelsal()
        .into_iter()
        .map(|(k, v, d)| {
            (
                String::from_utf8(k.to_vec()).unwrap(),
                String::from_utf8(v.to_vec()).unwrap(),
                d,
            )
        })
        .collect()
}
