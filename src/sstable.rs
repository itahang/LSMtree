use std::path::{ PathBuf};

use crate::avtrees;

const MAGIC_NUMBER:u32 = 2026_12_01;
const MAJ_VERSION_NO:u8=1;
const MINOR_VERSION_NO:u8=0;


#[derive(Debug, PartialEq)]
pub enum DiskLookup {
    Found(String),
    Deleted,
    NotFound,
}



pub struct SSTable{


}
