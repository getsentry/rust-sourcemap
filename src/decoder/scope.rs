use fallible_iterator::FallibleIterator;

use crate::types::{
    CallSiteOffset, GeneratedRanges, OriginalScopes, RangeCallSite, RawGeneratedRange,
    RawOriginalScope, RawRangeDefinition, RawSource, StackFrameType,
};
use crate::vlq;
use crate::{Error, Result};

#[derive(Debug, Clone, Default)]
struct PositionAccumulator {
    line: u32,
    column: u32,
}

impl PositionAccumulator {
    fn advance(&mut self, line_incr: u32, col_incr: u32) -> (u32, u32) {
        if line_incr == 0 {
            self.column = self.column.saturating_add(col_incr);
        } else {
            self.line = self.line.saturating_add(line_incr);
            self.column = col_incr;
        }

        (self.line, self.column)
    }
}

#[derive(Debug, Clone, Default)]
struct IndexAccumulator(u32);

impl IndexAccumulator {
    fn reset(&mut self) {
        self.0 = 0;
    }

    fn add_unsigned(&mut self, incr: u32) -> u32 {
        self.0 = self.0.saturating_add(incr);
        self.0
    }

    fn add_signed(&mut self, incr: i32) -> u32 {
        self.0 = self.0.saturating_add_signed(incr);
        self.0
    }
}

/// Running state for decoding the scopes for a source.
#[derive(Debug, Clone, Default)]
struct DecodeScopeState {
    /// The running position, used for the start and end of scopes.
    position: PositionAccumulator,
    /// The running name index.
    name_idx: IndexAccumulator,
    /// The running kind index.
    kind_idx: IndexAccumulator,
}

/// Scope start records are of the form
/// `B <flags> <line> <column> <name_or_kind>? <kind>?`.
///
/// This function assumes that the leading `B` has already been stripped, only the
/// numbers remain. `<line>` and `<column>` are relative offsets used to advance
/// the current position, `<name>` and `<kind>` are relative offsets used to advance
/// the respective indices in the decoding state.
///
/// This returns a partial `RawOriginalScope` in which the children and end position
/// aren't filled in yet. They are backfilled when the scope is closed by `decode_scope_end`.
fn decode_scope_start(item: &str, state: &mut DecodeScopeState) -> Result<RawOriginalScope> {
    // Indicates that `<name_or_kind>` is present and contains a name index.
    const NAME_FLAG: u32 = 0x1;
    // Indicates that either `<name_or_kind>` or `<kind>` is present and contains
    // a kind index, depending on whether `NAME_FLAG` is also set.
    const KIND_FLAG: u32 = 0x2;
    // Indicates that this scope creates a stack frame.
    const STACKFRAME_FLAG: u32 = 0x4;

    let mut vlqs = vlq::decode_vlqs(item);

    let flags = vlqs.next_required()?.unsigned();
    let line = vlqs.next_required()?.unsigned();
    let column = vlqs.next_required()?.unsigned();

    let has_name = (flags & NAME_FLAG) > 0;
    let has_kind = (flags & KIND_FLAG) > 0;
    let is_stack_frame = (flags & STACKFRAME_FLAG) > 0;

    let (name_id, kind_id) = match (has_name, has_kind) {
        (false, false) => (None, None),
        (true, false) => (Some(vlqs.next_required()?), None),
        (false, true) => (None, Some(vlqs.next_required()?)),
        (true, true) => (Some(vlqs.next_required()?), Some(vlqs.next_required()?)),
    };

    let (start_line, start_col) = state.position.advance(line, column);
    let name_id = name_id.map_or(u32::MAX, |name_incr| {
        state.name_idx.add_signed(name_incr.signed())
    });
    let kind_id = kind_id.map_or(u32::MAX, |kind_incr| {
        state.kind_idx.add_signed(kind_incr.signed())
    });

    Ok(RawOriginalScope {
        start_line,
        start_col,
        end_line: start_line,
        end_col: start_col,
        name_id,
        kind_id,
        is_stack_frame,
        parent: None,
        children: Vec::new(),
        variables: None,
    })
}

/// Scope end records are of the form `C <line> <column>`.
///
/// This function assumes that the leading `C` has already been stripped, only the
/// numbers remain. `<line>` and `<column>` are relative offsets used to advance
/// the current position.
///
/// This returns a `line` and `column` that are used to fill in the end position
/// of the scope closed by this record.
fn decode_scope_end(item: &str, state: &mut DecodeScopeState) -> Result<(u32, u32)> {
    let mut vlqs = vlq::decode_vlqs(item);
    let line = vlqs.next_required()?.unsigned();
    let column = vlqs.next_required()?.unsigned();

    Ok(state.position.advance(line, column))
}

/// Decodes one entry in a sourcemap's `scopes` array, containing
/// scope information corresponding to one particular source file.
///
/// The textual format is a comma-separated list of records. Each record
/// must start with `B`, in which case it starts a scope, or `C`, in which
/// case it ends a previously started scope, or `D`, in which case it
/// contains variable information for the current scope.
///
/// Scope trees are encoded by simply nesting `B` and `C` records appropriately.
///
/// The returned struct contains the parsed scopes in pre-order in the `all_scopes`
/// field. Each scope's `children` list contains the indices of its children
/// (which follow it) in `all_scopes`. Furthermore, the `roots` field contains
/// the indices of the elements of `all_scopes` which are root scopes.
///
/// Variable records are not parsed, but are added to their scope so they
/// survive roundtrips.
pub fn decode_scopes(items: &str) -> Result<OriginalScopes> {
    if items.is_empty() {
        return Ok(Default::default());
    }

    // A stack of nested in-progress scopes.
    let mut in_progress = vec![];
    let mut state = DecodeScopeState::default();
    let mut out = OriginalScopes::default();

    for item in items.split(',') {
        match item.split_at_checked(1) {
            Some(("B", start)) => {
                let mut current = decode_scope_start(start, &mut state)?;
                // The index of the current scope in the output list.
                let current_idx = out.all_scopes.len();

                // The scope on top of the stack is this scope's parent.
                // If there is none, this scope is a root.
                match in_progress.last() {
                    Some(&parent_idx) => {
                        let parent: &mut RawOriginalScope = &mut out.all_scopes[parent_idx];
                        parent.children.push(current_idx);
                        current.parent = Some(parent_idx);
                    }
                    None => {
                        out.roots.push(current_idx);
                    }
                }

                out.all_scopes.push(current);
                in_progress.push(current_idx);
            }
            Some(("C", end)) => {
                // If there's no scope in progress, we have unbalanced start and end records.
                let current = match in_progress.pop() {
                    Some(current) => &mut out.all_scopes[current],
                    None => return Err(Error::InvalidScopes),
                };

                let (end_line, end_col) = decode_scope_end(end, &mut state)?;
                current.end_line = end_line;
                current.end_col = end_col;
            }
            Some(("D", vars)) => {
                // If there's no scope in progress, this variable record is invalid.
                let current = match in_progress.last() {
                    Some(current) => &mut out.all_scopes[*current],
                    None => return Err(Error::InvalidScopes),
                };

                current.variables = Some(vars.to_owned().into());
            }
            Some(("V", _vendor)) => {
                // Vendor-defined records. We currently do not handle these.
            }
            Some((_, _invalid)) => {
                // Invalid items. We silently skip these.
            }
            // Empty segments are not allowed by the grammar.
            None => return Err(Error::InvalidScopes),
        }
    }

    // If the `in_progress` stack isn't empty at the point
    // where we run out of records, we have unbalanced
    // start and end records.
    if !in_progress.is_empty() {
        return Err(Error::InvalidScopes);
    }

    Ok(out)
}

/// Decodes the `ranges` list in a sourcemap, containing a forest
/// of ranges in the generated code.
///
/// The format is similar to that for scopes (see `decode_scopes`).
///
/// The `sources` parameter is used to validate that source and scope
/// references in the decoded ranges are valid.
pub fn decode_ranges(items_list: &[String], sources: &[RawSource]) -> Result<GeneratedRanges> {
    if items_list.is_empty() {
        return Ok(Default::default());
    }

    let mut out = GeneratedRanges::default();

    for items in items_list {
        // A stack of nested in-progress ranges.
        let mut in_progress = vec![];
        let mut state = DecodeRangeState::default();

        for item in items.split(',') {
            match item.split_at_checked(1) {
                Some(("E", start)) => {
                    let mut current = decode_range_start(start, &mut state, sources)?;
                    // The index of the current range in the output list.
                    let current_idx = out.all_ranges.len();

                    // The range on top of the stack is this range's parent.
                    // If there is none, this range is a root.
                    match in_progress.last() {
                        Some(&parent_idx) => {
                            let parent: &mut RawGeneratedRange = &mut out.all_ranges[parent_idx];
                            parent.children.push(current_idx);
                            current.parent = Some(parent_idx);
                        }
                        None => {
                            out.roots.push(current_idx);
                        }
                    }

                    // Mark that no definition has been pushed for the current range, then
                    // push its definition if it has one. This makes sure that the current
                    // range's definition is skipped in `decode_range_relative_call_site`.
                    state.definitions.reset_pushed();
                    if let Some(definition) = current.definition {
                        state.definitions.push(definition);
                    }

                    out.all_ranges.push(current);
                    in_progress.push(current_idx);
                }
                Some(("F", end)) => {
                    // If there's no range in progress, we have unbalanced start and end records.
                    let current = match in_progress.pop() {
                        Some(current) => &mut out.all_ranges[current],
                        None => return Err(Error::InvalidRanges),
                    };

                    let (end_line, end_col) = decode_range_end(end, &mut state)?;
                    current.end_line = end_line;
                    current.end_col = end_col;

                    if current.definition.is_some() {
                        state.definitions.pop();
                    }
                }
                Some(("G", bindings)) => {
                    // If there's no range in progress, this binding record is invalid.
                    let current = match in_progress.last() {
                        Some(current) => &mut out.all_ranges[*current],
                        None => return Err(Error::InvalidRanges),
                    };

                    current.bindings = Some(bindings.to_owned().into());
                }
                Some(("H", sub_range_bindings)) => {
                    // If there's no range in progress, this sub range bindings record is invalid.
                    let current = match in_progress.last() {
                        Some(current) => &mut out.all_ranges[*current],
                        None => return Err(Error::InvalidRanges),
                    };

                    current
                        .sub_range_bindings
                        .push(sub_range_bindings.to_owned().into());
                }
                Some(("I", call_site)) => {
                    // If there's no range in progress, this call site record is invalid.
                    let current = match in_progress.last() {
                        Some(current) => &mut out.all_ranges[*current],
                        None => return Err(Error::InvalidRanges),
                    };

                    let call_site = decode_range_call_site(call_site)?;
                    current.call_site = Some(call_site);
                }
                Some(("J", relative_call_site)) => {
                    // If there's no range in progress, this call site record is invalid.
                    let current = match in_progress.last() {
                        Some(current) => &mut out.all_ranges[*current],
                        None => return Err(Error::InvalidRanges),
                    };

                    let call_site = decode_range_relative_call_site(relative_call_site, &state)?;
                    current.call_site = Some(call_site);
                }
                Some(("V", _vendor)) => {
                    // Vendor-defined records. We currently do not handle these.
                }
                Some((_, _invalid)) => {
                    // Invalid items. We silently skip these.
                }
                // Empty segments are not allowed by the grammar.
                None => return Err(Error::InvalidRanges),
            }
        }

        // If the `in_progress` stack isn't empty at the point
        // where we run out of records, we have unbalanced
        // start and end records.
        if !in_progress.is_empty() {
            return Err(Error::InvalidRanges);
        }
    }

    Ok(out)
}

/// Range start records are of the form
/// `E <flags> <line>? <column> <definition>?`.
///
/// This function returns a `RawGeneratedRange` in which the start line/column,
/// stack frame type, and definition are correctly filled in.
///
/// The `sources` parameter is used to validate that source and scope
/// references in the range's definition are valid.
fn decode_range_start(
    item: &str,
    state: &mut DecodeRangeState,
    sources: &[RawSource],
) -> Result<RawGeneratedRange> {
    const LINE_FLAG: u32 = 0x1;
    const DEFINITION_FLAG: u32 = 0x2;
    const FUNCTION_FLAG: u32 = 0x4;
    const OUTLINED_FLAG: u32 = 0x8;

    let mut vlqs = vlq::decode_vlqs(item);

    let flags = vlqs.next_required()?.unsigned();

    let has_line = flags & LINE_FLAG > 0;
    let has_definition = flags & DEFINITION_FLAG > 0;
    let is_function = flags & FUNCTION_FLAG > 0;
    let is_outlined = flags & OUTLINED_FLAG > 0;

    let stack_frame_type = match (is_function, is_outlined) {
        (true, true) => StackFrameType::Hidden,
        (true, false) => StackFrameType::Original,
        (false, true) => return Err(Error::InvalidRanges),
        (false, false) => StackFrameType::None,
    };

    let line = if has_line {
        vlqs.next_required()?.unsigned()
    } else {
        0
    };

    let column = vlqs.next_required()?.unsigned();

    let definition = if has_definition {
        let source_offset = vlqs.next_required()?.signed();
        let source_id = state.source_idx.add_signed(source_offset);

        let scope_offset = vlqs.next_required()?;

        let scope_id = if source_offset == 0 {
            state.scope_idx.add_signed(scope_offset.signed())
        } else {
            state.scope_idx.reset();
            state.scope_idx.add_unsigned(scope_offset.unsigned())
        };

        let source = sources
            .get(source_id as usize)
            .ok_or(Error::BadSourceReference(source_id))?;
        if scope_id
            >= source
                .scopes
                .as_ref()
                .map_or_default(|scopes| scopes.all_scopes.len() as u32)
        {
            return Err(Error::BadScopeReference(scope_id));
        }

        Some(RawRangeDefinition {
            source_id,
            scope_id,
        })
    } else {
        None
    };

    let (start_line, start_col) = state.position.advance(line, column);

    Ok(RawGeneratedRange {
        start_line,
        start_col,
        end_line: start_line,
        end_col: start_col,
        definition,
        stack_frame_type,
        call_site: None,
        children: Vec::new(),
        parent: None,
        bindings: None,
        sub_range_bindings: Vec::new(),
    })
}

/// Range end records are of the form `F <line> <column>`.
///
/// This returns a `line` and `column` that are used to fill in the end position
/// of the range closed by this record.
fn decode_range_end(item: &str, state: &mut DecodeRangeState) -> Result<(u32, u32)> {
    let mut vlqs = vlq::decode_vlqs(item);

    let line_or_col = vlqs.next_required()?.unsigned();

    let (line, column) = match vlqs.next()? {
        Some(col) => (line_or_col, col.unsigned()),
        None => (0, line_or_col),
    };

    Ok(state.position.advance(line, column))
}

/// Call site records have the form `I <source_id> <line> <column>`.
fn decode_range_call_site(item: &str) -> Result<RangeCallSite> {
    let mut vlqs = vlq::decode_vlqs(item);

    let source_id = vlqs.next_required()?.unsigned();
    let line = vlqs.next_required()?.unsigned();
    let column = vlqs.next_required()?.unsigned();

    Ok(RangeCallSite::Absolute {
        source_id,
        line,
        column,
    })
}

/// Relative call site records have one of the forms
/// * `J <parent_idx> <line_offset> <column>`
/// * `J <line_offset> <column>`
/// * `J <column_offset>`
fn decode_range_relative_call_site(item: &str, state: &DecodeRangeState) -> Result<RangeCallSite> {
    let mut vlqs = vlq::decode_vlqs(item);

    let n1 = vlqs.next_required()?;

    let (parent_idx, offset) = match vlqs.next()? {
        Some(n2) => match vlqs.next()? {
            Some(n3) => (
                n1.unsigned(),
                CallSiteOffset::Line {
                    line_offset: n2.unsigned(),
                    column: n3.unsigned(),
                },
            ),
            None => (
                0,
                CallSiteOffset::Line {
                    line_offset: n1.unsigned(),
                    column: n2.unsigned(),
                },
            ),
        },
        None => (
            0,
            CallSiteOffset::Column {
                column_offset: n1.unsigned(),
            },
        ),
    };

    let scope = state.definitions.get(parent_idx)?;
    Ok(RangeCallSite::Relative { scope, offset })
}

/// A stack of range definitions for ranges currently on the `in_progress` stack.
///
/// `current_pushed` keeps track of whether the range on top of `in_progress`
/// (the "current" range) pushed a definition.
#[derive(Debug, Clone, Default)]
struct DefinitionStack {
    stack: Vec<RawRangeDefinition>,
    current_pushed: bool,
}

impl DefinitionStack {
    fn push(&mut self, definition: RawRangeDefinition) {
        self.current_pushed = true;
        self.stack.push(definition);
    }

    fn pop(&mut self) {
        self.current_pushed = false;
        self.stack.pop();
    }

    /// Returns the `idx`'th element counting from the top
    /// of the stack.
    ///
    fn get(&self, mut idx: u32) -> Result<RawRangeDefinition> {
        // `idx` is always given assuming that the _current_
        // range's definition has not been pushed to the stack.
        // If it has been pushed, we need to increment `idx` to
        // account for this.
        if self.current_pushed {
            idx += 1;
        }

        let res = self
            .stack
            .len()
            .checked_sub(idx as usize + 1)
            .and_then(|idx| self.stack.get(idx))
            .ok_or(Error::InvalidRanges)?;

        Ok(*res)
    }

    fn reset_pushed(&mut self) {
        self.current_pushed = false;
    }
}

/// Running state for decoding ranges in a sourcemap.
#[derive(Debug, Clone, Default)]
struct DecodeRangeState {
    position: PositionAccumulator,
    source_idx: IndexAccumulator,
    scope_idx: IndexAccumulator,
    definitions: DefinitionStack,
}
