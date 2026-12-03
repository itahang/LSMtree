use crate::avtrees::AVLTree;
use crate::sstable::cons;

use std::{
    fs::File,
    io::{self, BufWriter, Write},
    path::{Path, PathBuf},
};

pub struct SSTableWriter {
    path: PathBuf,
}

impl SSTableWriter {
    pub fn new(path: impl AsRef<Path>) -> SSTableWriter {
        SSTableWriter {
            path: path.as_ref().with_extension("sst"),
        }
    }   

    pub fn save(&self, t: &AVLTree) -> io::Result<()> {
        let sorted = t.inorder_travelsal();

        let file = File::create(&self.path)?;
        let mut w = BufWriter::new(file);

        // For inserting k:v as a line
        for (k, v, d) in &sorted {
            let key_size: u32 = k.len() as u32;
            let value: &[u8] = if *d { &[] } else { v };
            let value_size = value.len() as u32;

            let kind: u8 = *d as u8;

            w.write_all(&key_size.to_le_bytes())?;
            w.write_all(&value_size.to_le_bytes())?;
            w.write_all(&[kind])?;
            w.write_all(&k)?;
            w.write_all(&value)?;
        }

        let num_rows = sorted.len() as u64;
        w.write_all(&num_rows.to_le_bytes())?;
        w.write_all(&[cons::MAJ_VERSION_NO])?;
        w.write_all(&cons::MAGIC_NUMBER.to_le_bytes())?;

        w.flush()?;
        w.get_ref().sync_all()?;
        Ok(())
    }
}
