use std::{fmt, sync::Arc};

use crate::{
    types::{OriginalScopeIter, OriginalScopes, SourceMap},
    SourceView,
};

/// An original source file stored in a sourcemap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RawSource {
    /// The source file's name, including the source root
    /// prefix.
    pub(crate) name: Option<Arc<str>>,
    /// The source's base name without the root prefix.
    pub(crate) original_name: Option<Arc<str>>,
    /// The source file's contents.
    pub(crate) contents: Option<SourceView>,
    /// The source file's scope information.
    pub(crate) scopes: Option<OriginalScopes>,
}

/// An original source referenced by a sourcemap.
#[derive(Clone)]
pub struct Source<'a> {
    pub(crate) sm: &'a SourceMap,
    pub(crate) raw: &'a RawSource,
}

impl<'a> Source<'a> {
    pub(crate) fn new(sm: &'a SourceMap, idx: u32) -> Option<Self> {
        let raw = sm.sources.get(idx as usize)?;
        Some(Self { sm, raw })
    }

    /// Returns the source's file name.
    pub fn name(&self) -> Option<&'a str> {
        self.raw.name.as_deref()
    }

    /// Returns the source file's contents as a [`SourceView`].
    pub fn contents_view(&self) -> Option<&'a SourceView> {
        self.raw.contents.as_ref()
    }

    /// Returns the source file's contents as a [`SourceView`].
    pub fn contents(&self) -> Option<&'a str> {
        Some(self.raw.contents.as_ref()?.source())
    }

    /// Returns an iterator over the root scopes for this source.
    pub fn scopes(&self) -> OriginalScopeIter<'a> {
        let (scopes, indices) = self
            .raw
            .scopes
            .as_ref()
            .map_or_default(|scopes| (&scopes.all_scopes[..], &scopes.roots[..]));

        OriginalScopeIter {
            sm: self.sm,
            scopes,
            indices,
        }
    }
}

impl<'a> fmt::Debug for Source<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Source")
            .field("name", &self.raw.name)
            .field(
                "contents",
                &self
                    .raw
                    .contents
                    .as_ref()
                    .map(|contents| contents.source().get(..64).unwrap_or(contents.source())),
            )
            .finish()
    }
}
