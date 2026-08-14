use alloc::borrow::Cow;
use alloc::string::String;
use core::iter;

use crate::{maybe_small, Error, Function, InlinedFunction, ResUnit};

pub struct Location<'a> {
    
    pub file: Option<&'a str>,
    
    pub line: Option<u32>,
    
    pub column: Option<u32>,
}

pub struct Frame<'ctx, R: gimli::Reader> {
    
    pub dw_die_offset: Option<gimli::UnitOffset<R::Offset>>,
    
    pub function: Option<FunctionName<R>>,
    
    pub location: Option<Location<'ctx>>,
}

pub struct FrameIter<'ctx, R>(FrameIterState<'ctx, R>)
where
    R: gimli::Reader;

enum FrameIterState<'ctx, R>
where
    R: gimli::Reader,
{
    Empty,
    Location(Option<Location<'ctx>>),
    Frames(FrameIterFrames<'ctx, R>),
}

struct FrameIterFrames<'ctx, R>
where
    R: gimli::Reader,
{
    unit: &'ctx ResUnit<R>,
    sections: &'ctx gimli::Dwarf<R>,
    function: &'ctx Function<R>,
    inlined_functions: iter::Rev<maybe_small::IntoIter<&'ctx InlinedFunction<R>>>,
    next: Option<Location<'ctx>>,
}

impl<'ctx, R> FrameIter<'ctx, R>
where
    R: gimli::Reader + 'ctx,
{
    pub(crate) fn new_empty() -> Self { panic!("STUB: not implemented") }

    pub(crate) fn new_location(location: Location<'ctx>) -> Self { panic!("STUB: not implemented") }

    pub(crate) fn new_frames(
        unit: &'ctx ResUnit<R>,
        sections: &'ctx gimli::Dwarf<R>,
        function: &'ctx Function<R>,
        inlined_functions: maybe_small::Vec<&'ctx InlinedFunction<R>>,
        location: Option<Location<'ctx>>,
    ) -> Self { panic!("STUB: not implemented") }

    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Result<Option<Frame<'ctx, R>>, Error> { panic!("STUB: not implemented") }
}

#[cfg(feature = "fallible-iterator")]
impl<'ctx, R> fallible_iterator::FallibleIterator for FrameIter<'ctx, R>
where
    R: gimli::Reader + 'ctx,
{
    type Item = Frame<'ctx, R>;
    type Error = Error;

    #[inline]
    fn next(&mut self) -> Result<Option<Frame<'ctx, R>>, Error> { panic!("STUB: not implemented") }
}

pub struct FunctionName<R: gimli::Reader> {
    
    pub name: R,
    
    pub language: Option<gimli::DwLang>,
}

impl<R: gimli::Reader> FunctionName<R> {
    
    pub fn raw_name(&self) -> Result<Cow<'_, str>, Error> { panic!("STUB: not implemented") }

    pub fn demangle(&self) -> Result<Cow<'_, str>, Error> { panic!("STUB: not implemented") }
}

#[allow(unused_variables)]
pub fn demangle(name: &str, language: gimli::DwLang) -> Option<String> { panic!("STUB: not implemented") }

pub fn demangle_auto(name: Cow<'_, str>, language: Option<gimli::DwLang>) -> Cow<'_, str> { panic!("STUB: not implemented") }
