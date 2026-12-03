use lsm_tree::{
    avtrees::*,
    sstable::{reader::SSTableReader, writer::*},
    util::as_string,
};
use rand;

fn to_string(val: &Vec<u8>) -> &str {
    std::str::from_utf8(&val).unwrap()
}

#[test]
fn tst1() {
    let mut t = AVLTree::new();

    t.insert("key", "value");

    t.insert("key2", "value");
    t.insert("key100", "value");

    let sw = SSTableWriter::new("rand1");
    sw.save(&t).unwrap();

    let mut rd = SSTableReader::new("rand1.sst").unwrap();
    let rows = rd.open().unwrap();

    let mut s: &str = to_string(&rows[0].key);
    assert_eq!(s, "key");
    s = to_string(&rows[1].key);
    assert_eq!(s, "key100");
    s = to_string(&rows[2].key);
    assert_eq!(s, "key2");
}
