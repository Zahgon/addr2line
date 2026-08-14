use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::cell::OnceCell;
use std::ffi::OsStr;
use std::fs::File;
use std::path::{Path, PathBuf};

use gimli::Reader;
use memmap2::Mmap;
use object::{Object, ObjectMapFile, ObjectSection, SymbolMap, SymbolMapName};
use typed_arena::Arena;

use crate::{
    Context, FrameIter, Location, LocationRangeIter, LookupContinuation, LookupResult,
    SplitDwarfLoad,
};

type LoaderReader<'a> =
    gimli::RelocateReader<gimli::EndianSlice<'a, gimli::RunTimeEndian>, &'a LoaderRelocationMap>;

type Error = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, Error>;

#[derive(Default)]
struct LoaderArena {
    data: Arena<Vec<u8>>,
    mmap: Arena<Mmap>,
    relocation: Arena<LoaderRelocationMap>,
}

pub struct Loader {
    internal: LoaderInternal<'static>,
    arena: LoaderArena,
}

impl Loader {
    
    #[inline]
    pub fn new(path: impl AsRef<Path>) -> Result<Self> { panic!("STUB: not implemented") }

    pub fn new_with_sup(
        path: impl AsRef<Path>,
        sup_path: Option<impl AsRef<Path>>,
    ) -> Result<Self> { panic!("STUB: not implemented") }

    fn borrow_internal<'a, F, T>(&'a self, f: F) -> T
    where
        F: FnOnce(&'a LoaderInternal<'a>, &'a LoaderArena) -> T,
    { panic!("STUB: not implemented") }

    pub fn relative_address_base(&self) -> u64 { panic!("STUB: not implemented") }

    pub fn find_location(&self, probe: u64) -> Result<Option<Location<'_>>> { panic!("STUB: not implemented") }

    pub fn find_location_range(
        &self,
        probe_low: u64,
        probe_high: u64,
    ) -> Result<LocationRangeIter<'_, impl gimli::Reader + '_>> {
        self.borrow_internal(|i, arena| i.find_location_range(probe_low, probe_high, arena))
    }

    pub fn find_frames(&self, probe: u64) -> Result<FrameIter<'_, impl gimli::Reader + '_>> {
        self.borrow_internal(|i, arena| i.find_frames(probe, arena))
    }

    pub fn find_symbol(&self, probe: u64) -> Option<&str> { panic!("STUB: not implemented") }

    pub fn find_symbol_info(&self, probe: u64) -> Option<Symbol<'_>> { panic!("STUB: not implemented") }

    pub fn get_section_range(&self, section_name: &[u8]) -> Option<gimli::Range> { panic!("STUB: not implemented") }
}

struct LoaderInternal<'a> {
    ctx: Context<LoaderReader<'a>>,
    object: object::File<'a>,
    relative_address_base: u64,
    symbols: SymbolMap<SymbolMapName<'a>>,
    dwarf_package: Option<gimli::DwarfPackage<LoaderReader<'a>>>,
    
    object_map: object::ObjectMap<'a>,
    
    objects: Vec<OnceCell<Option<ObjectContext<'a>>>>,
}

impl<'a> LoaderInternal<'a> {
    fn new(path: &Path, sup_path: Option<&Path>, arena: &'a LoaderArena) -> Result<Self> { panic!("STUB: not implemented") }

    fn ctx(&self, probe: u64, arena: &'a LoaderArena) -> (&Context<LoaderReader<'a>>, u64) { panic!("STUB: not implemented") }

    fn object_ctx(
        &self,
        probe: u64,
        arena: &'a LoaderArena,
    ) -> Option<(&Context<LoaderReader<'a>>, u64)> { panic!("STUB: not implemented") }

    fn find_symbol_info(&self, probe: u64) -> Option<Symbol<'a>> { panic!("STUB: not implemented") }

    fn get_section_range(&self, section_name: &[u8]) -> Option<gimli::Range> { panic!("STUB: not implemented") }

    fn find_location(&'a self, probe: u64, arena: &'a LoaderArena) -> Result<Option<Location<'a>>> { panic!("STUB: not implemented") }

    fn find_location_range(
        &self,
        probe_low: u64,
        probe_high: u64,
        arena: &'a LoaderArena,
    ) -> Result<LocationRangeIter<'_, LoaderReader<'a>>> { panic!("STUB: not implemented") }

    fn find_frames(
        &self,
        probe: u64,
        arena: &'a LoaderArena,
    ) -> Result<FrameIter<'_, LoaderReader<'a>>> { panic!("STUB: not implemented") }

    fn load_dwo(
        &self,
        load: SplitDwarfLoad<LoaderReader<'a>>,
        arena: &'a LoaderArena,
    ) -> Result<Option<Arc<gimli::Dwarf<LoaderReader<'a>>>>> { panic!("STUB: not implemented") }
}

struct ObjectContext<'a> {
    ctx: Context<LoaderReader<'a>>,
    symbols: SymbolMap<SymbolMapName<'a>>,
}

impl<'a> ObjectContext<'a> {
    fn new(object: &ObjectMapFile<'a>, arena: &'a LoaderArena) -> Option<Self> { panic!("STUB: not implemented") }

    fn ctx(&self, symbol_name: &[u8], probe: u64) -> Option<(&Context<LoaderReader<'a>>, u64)> { panic!("STUB: not implemented") }
}

fn load_section<'input>(
    name: Option<&'static str>,
    file: &object::File<'input>,
    endian: gimli::RunTimeEndian,
    arena: &'input LoaderArena,
) -> Result<LoaderReader<'input>> { panic!("STUB: not implemented") }

#[cfg(unix)]
fn convert_path(bytes: &[u8]) -> Result<PathBuf> { panic!("STUB: not implemented") }

#[cfg(not(unix))]
fn convert_path(bytes: &[u8]) -> Result<PathBuf> { panic!("STUB: not implemented") }

pub struct Symbol<'a> {
    name: &'a str,
    address: u64,
}

impl<'a> Symbol<'a> {
    
    pub fn name(&self) -> &'a str { panic!("STUB: not implemented") }

    pub fn address(&self) -> u64 { panic!("STUB: not implemented") }
}

#[derive(Debug, Default)]
struct LoaderRelocationMap(object::read::RelocationMap);

impl LoaderRelocationMap {
    fn add(&mut self, file: &object::File, section: &object::Section) { panic!("STUB: not implemented") }
}

impl gimli::read::Relocate for &'_ LoaderRelocationMap {
    fn relocate_address(&self, offset: usize, value: u64) -> gimli::Result<u64> { panic!("STUB: not implemented") }

    fn relocate_offset(&self, offset: usize, value: usize) -> gimli::Result<usize> { panic!("STUB: not implemented") }
}
