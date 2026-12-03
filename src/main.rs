use lsm_tree::avtrees::AVLTree;
use lsm_tree::sstable::reader::SSTableReader;
use lsm_tree::sstable::writer::SSTableWriter;

fn main() {
    let mut t = AVLTree::new();
    t.insert("key", "value");
    t.insert("key2", "value");
    t.insert("key100", "value");
    t.insert("21", "value");
    t.insert("-100", "value");
    t.insert("-1000", "value");
    t.insert("-10000", "value");
    t.insert("-100000", "value");

    t.delete("key");

    let sw = SSTableWriter::new("rand1");
    sw.save(&t).unwrap();

    let mut rd = SSTableReader::new("rand1.sst").unwrap();
    let _=rd.open();
    
}
