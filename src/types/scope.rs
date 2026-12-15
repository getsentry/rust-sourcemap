use std::fmt;
use std::sync::Arc;

use crate::types::Source;
use crate::SourceMap;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct RawOriginalScope {
    pub(crate) start_line: u32,
    pub(crate) start_col: u32,
    pub(crate) end_line: u32,
    pub(crate) end_col: u32,
    pub(crate) name_id: u32,
    pub(crate) kind_id: u32,
    pub(crate) is_stack_frame: bool,
    pub(crate) children: Vec<usize>,
    pub(crate) parent: Option<usize>,
    pub(crate) variables: Option<Arc<str>>,
}

/// A lexical scope in an original source file.
#[derive(Clone)]
pub struct OriginalScope<'a> {
    sm: &'a SourceMap,
    scopes: &'a [RawOriginalScope],
    raw: &'a RawOriginalScope,
}

impl<'a> OriginalScope<'a> {
    /// The original name of this scope (e.g. the class or function name).
    pub fn get_name(&self) -> Option<&'a str> {
        if self.raw.name_id == !0 {
            None
        } else {
            self.sm.get_name(self.raw.name_id)
        }
    }

    /// Get this scope's kind.
    pub fn get_kind(&self) -> Option<&'a str> {
        if self.raw.kind_id == !0 {
            None
        } else {
            self.sm.get_name(self.raw.kind_id)
        }
    }

    /// Get the scope's (inclusive) start position.
    pub fn get_start(&self) -> (u32, u32) {
        (self.raw.start_line, self.raw.start_col)
    }

    /// Get the scope's (exclusive) end position.
    pub fn get_end(&self) -> (u32, u32) {
        (self.raw.end_line, self.raw.end_col)
    }

    /// Whether this scope would introduce a stack frame when run.
    pub fn is_stack_frame(&self) -> bool {
        self.raw.is_stack_frame
    }

    /// Returns an iterator over this scope's children.
    pub fn children(&self) -> OriginalScopeIter<'a> {
        OriginalScopeIter {
            sm: self.sm,
            scopes: self.scopes,
            indices: &self.raw.children[..],
        }
    }

    /// Returns this scope's parent, or `None` if it is a root scope.
    pub fn parent(&self) -> Option<Self> {
        let parent_idx = self.raw.parent?;
        let raw = self.scopes.get(parent_idx)?;

        Some(Self {
            sm: self.sm,
            scopes: self.scopes,
            raw,
        })
    }
}

impl fmt::Debug for OriginalScope<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let verbose = f.alternate();
        let mut debug_struct = f.debug_struct("OriginalScope");
        debug_struct
            .field("start_line", &self.raw.start_line)
            .field("start_col", &self.raw.start_col)
            .field("end_line", &self.raw.end_line)
            .field("end_col", &self.raw.end_col)
            .field("name", &self.get_name())
            .field("kind", &self.get_kind())
            .field("is_stack_frame", &self.raw.is_stack_frame);

        if verbose {
            debug_struct.field("children", &self.children().collect::<Vec<_>>());
        } else {
            debug_struct.field("children", &["[...]"]);
        }

        debug_struct.finish()
    }
}

pub struct OriginalScopeIter<'a> {
    sm: &'a SourceMap,
    scopes: &'a [RawOriginalScope],
    indices: &'a [usize],
}

impl<'a> OriginalScopeIter<'a> {
    pub(crate) fn roots(sm: &'a SourceMap, scopes: Option<&'a OriginalScopes>) -> Self {
        let (scopes, indices) =
            scopes.map_or_default(|scopes| (&scopes.all_scopes[..], &scopes.roots[..]));

        Self {
            sm,
            scopes,
            indices,
        }
    }
}

impl<'a> Iterator for OriginalScopeIter<'a> {
    type Item = OriginalScope<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let (next, rest) = self.indices.split_first()?;
        self.indices = rest;
        let raw = self.scopes.get(*next)?;
        Some(OriginalScope {
            sm: self.sm,
            scopes: self.scopes,
            raw,
        })
    }
}

/// A collection of scopes for one source.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct OriginalScopes {
    /// A forest of scopes.
    ///
    /// Scopes without a parent are root scopes.
    /// A scope's parent index as well as its children indices
    /// are the indices of its parent and children in this list,
    /// respectively.
    pub(crate) all_scopes: Vec<RawOriginalScope>,
    /// The list of indices of root scopes in this collection.
    pub(crate) roots: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RawRangeDefinition {
    pub(crate) source_id: u32,
    pub(crate) scope_id: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RangeCallSite {
    /// The call site is given as a source/line/column triple.
    Absolute {
        source_id: u32,
        line: u32,
        column: u32,
    },
    /// The call site is given in relation to (the start position of) an original scope.
    Relative {
        scope: RawRangeDefinition,
        offset: CallSiteOffset,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CallSiteOffset {
    /// A line offset and absolute column.
    Line { line_offset: u32, column: u32 },
    /// A column offset.
    Column { column_offset: u32 },
}

/// The stack frame type of a [`GeneratedRange`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackFrameType {
    /// The range is a JavaScript/WASM function.
    Original,
    /// The range is an outlined JavaScript/WASM function,
    /// i.e. it corresponds to a non-function scope in the
    /// original code.
    Hidden,
    /// The range is not a function.
    None,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RawGeneratedRange {
    pub(crate) start_line: u32,
    pub(crate) start_col: u32,
    pub(crate) end_line: u32,
    pub(crate) end_col: u32,
    pub(crate) definition: Option<RawRangeDefinition>,
    pub(crate) stack_frame_type: StackFrameType,
    pub(crate) bindings: Option<Arc<str>>,
    pub(crate) sub_range_bindings: Vec<Arc<str>>,
    pub(crate) call_site: Option<RangeCallSite>,
    pub(crate) children: Vec<usize>,
    pub(crate) parent: Option<usize>,
}

#[derive(Clone)]
pub struct GeneratedRange<'a> {
    sm: &'a SourceMap,
    ranges: &'a [RawGeneratedRange],
    raw: &'a RawGeneratedRange,
}

impl<'a> GeneratedRange<'a> {
    /// Get the range's (inclusive) start position.
    pub fn get_start(&self) -> (u32, u32) {
        (self.raw.start_line, self.raw.start_col)
    }

    /// Get the range's (exclusive) end position.
    pub fn get_end(&self) -> (u32, u32) {
        (self.raw.end_line, self.raw.end_col)
    }

    /// Returns the type of this range.
    pub fn get_stack_frame_type(&self) -> StackFrameType {
        self.raw.stack_frame_type
    }

    /// Returns this range's call site as `(source_id, line, column)`.
    ///
    /// If this exists, that means the range represents an inlined function.
    pub fn get_call_site(&self) -> Option<(Source<'a>, u32, u32)> {
        match self.raw.call_site? {
            RangeCallSite::Absolute {
                source_id,
                line,
                column,
            } => Some((self.sm.get_source(source_id)?, line, column)),
            RangeCallSite::Relative { scope, offset } => {
                let (raw_scope, _) = self.sm.get_range_definition(scope);

                let (line, column) = match offset {
                    CallSiteOffset::Line {
                        line_offset,
                        column,
                    } => (raw_scope.start_line.saturating_add(line_offset), column),
                    CallSiteOffset::Column { column_offset } => (
                        raw_scope.start_line,
                        raw_scope.start_col.saturating_add(column_offset),
                    ),
                };

                Some((self.sm.get_source(scope.source_id)?, line, column))
            }
        }
    }

    /// Returns this range's definition, if it has one.
    pub fn get_definition(&self) -> Option<RangeDefinition<'a>> {
        Some(RangeDefinition {
            sm: self.sm,
            raw: self.raw.definition?,
        })
    }

    /// Returns an iterator over this range's children.
    pub fn children(&self) -> GeneratedRangeIter<'a> {
        GeneratedRangeIter {
            sm: self.sm,
            ranges: self.ranges,
            indices: &self.raw.children[..],
        }
    }

    /// Returns this scope's parent, or `None` if it is a root scope.
    pub fn parent(&self) -> Option<Self> {
        let parent_idx = self.raw.parent?;
        let raw = self.ranges.get(parent_idx)?;

        Some(Self {
            sm: self.sm,
            ranges: self.ranges,
            raw,
        })
    }
}

impl<'a> fmt::Debug for GeneratedRange<'a> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let verbose = f.alternate();
        let mut debug_struct = f.debug_struct("GeneratedRange");
        debug_struct
            .field("start_line", &self.raw.start_line)
            .field("start_col", &self.raw.start_col)
            .field("end_line", &self.raw.end_line)
            .field("end_col", &self.raw.end_col)
            .field("stack_frame_type", &self.raw.stack_frame_type)
            .field("definition", &self.get_definition());

        if let Some((source, line, column)) = self.get_call_site() {
            debug_struct
                .field("call_site_source", &source.name())
                .field("call_site_line", &line)
                .field("call_site_column", &column);
        }

        if verbose {
            debug_struct.field("children", &self.children().collect::<Vec<_>>());
        } else {
            debug_struct.field("children", &["[...]"]);
        }

        debug_struct.finish()
    }
}

pub struct GeneratedRangeIter<'a> {
    sm: &'a SourceMap,
    ranges: &'a [RawGeneratedRange],
    indices: &'a [usize],
}

impl<'a> Iterator for GeneratedRangeIter<'a> {
    type Item = GeneratedRange<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let (next, rest) = self.indices.split_first()?;
        self.indices = rest;
        let raw = self.ranges.get(*next)?;
        Some(GeneratedRange {
            sm: self.sm,
            ranges: self.ranges,
            raw,
        })
    }
}

#[derive(Clone)]
pub struct RangeDefinition<'a> {
    sm: &'a SourceMap,
    raw: RawRangeDefinition,
}

impl<'a> RangeDefinition<'a> {
    pub fn source(&self) -> Source<'a> {
        let raw = &self.sm.sources[self.raw.source_id as usize];
        Source { sm: self.sm, raw }
    }

    pub fn scope(&self) -> OriginalScope<'a> {
        let (raw, scopes) = self.sm.get_range_definition(self.raw);

        OriginalScope {
            sm: self.sm,
            scopes,
            raw,
        }
    }
}

impl fmt::Debug for RangeDefinition<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RangeDefinition")
            .field("source", &self.source().name())
            .field("scope", &self.scope())
            .finish()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct GeneratedRanges {
    /// A forest of ranges.
    ///
    /// Ranges without a parent are root ranges.
    /// A range's parent index as well as its children indices
    /// are the indices of its parent and children in this list,
    /// respectively.
    pub(crate) all_ranges: Vec<RawGeneratedRange>,
    /// The list of indices of root ranges in this collection.
    pub(crate) roots: Vec<usize>,
}

impl SourceMap {
    /// Returns an iterator oevr the root ranges in the generated file.
    pub fn ranges(&self) -> GeneratedRangeIter<'_> {
        let (ranges, indices) = self
            .ranges
            .as_ref()
            .map_or_default(|ranges| (&ranges.all_ranges[..], &ranges.roots[..]));

        GeneratedRangeIter {
            sm: self,
            ranges,
            indices,
        }
    }

    fn get_range_definition(
        &self,
        RawRangeDefinition {
            source_id,
            scope_id,
        }: RawRangeDefinition,
    ) -> (&RawOriginalScope, &[RawOriginalScope]) {
        let all_scopes = &self.sources[source_id as usize]
            .scopes
            .as_ref()
            .unwrap()
            .all_scopes;
        let scope = &all_scopes[scope_id as usize];
        (scope, all_scopes)
    }
}
