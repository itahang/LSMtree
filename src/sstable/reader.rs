use std::{
    fs::File,
    io::{self, Read, Seek},
    os::unix::fs::FileExt,
    path::Path,
    vec,
};

use crate::sstable::cons::FOOTER_SIZE;

#[derive(Debug)]
pub enum Kind {
    PUT,
    DELETE,
}

#[derive(Debug)]

pub struct Row {
    pub key_size: u32,
    pub value_size: u32,
    pub kind: Kind,
    pub key: Vec<u8>,
    pub value: Vec<u8>,
}

impl Row {
    fn new(key: &[u8], value: &[u8], deleted: bool) -> Self {
        let k = if deleted { Kind::DELETE } else { Kind::PUT };
        Self {
            key_size: key.len() as u32,
            value_size: value.len() as u32,
            kind: k,
            key: key.to_vec(),
            value: value.to_vec(),
        }
    }
}

pub struct SSTableReader {
    num_rows: u64,
    file: File,
    
}

impl SSTableReader {
    pub fn new(path: impl AsRef<Path>) -> io::Result<Self> {
        let file = File::open(path)?;
        let row_end = file.metadata()?.len() as u32 - FOOTER_SIZE;

        let mut num_rows = [0u8; 8];
        file.read_exact_at(&mut num_rows, row_end as u64).unwrap();
        let num_rows = u64::from_le_bytes(num_rows.try_into().unwrap());
        Ok(SSTableReader {
            num_rows,
            
            file,
        })
    }
    pub fn open(&mut self) -> io::Result<Vec<Row>> {
        self.file.seek(io::SeekFrom::Start(0))?;

        let mut rows: Vec<Row> = Vec::new();

        for _ in 0..self.num_rows {
           

            let mut buf = [0u8; 9];
            self.file.read_exact(&mut buf).unwrap();
            let key_size = u32::from_le_bytes(buf[0..4].try_into().unwrap());
            let value_size = u32::from_le_bytes(buf[4..8].try_into().unwrap());

            let kind: u8 = buf[8];
            let deleted = kind == 1;

            let mut key = vec![0u8; key_size as usize];
            self.file.read_exact(&mut key).unwrap();

            let mut value = vec![0u8; value_size as usize];
            self.file.read_exact(&mut value).unwrap();

            let r = Row::new(&key, &value, deleted);

            rows.push(r);
        }
        Ok(rows)
    }
}
