use std::fmt::Write;

use crate::{
    types::{OriginalScopes, RawOriginalScope},
    vlq::Vlq,
};

#[derive(Debug)]
enum WriteRecord<'a> {
    Start(&'a RawOriginalScope),
    Variables(&'a str),
    End(u32, u32),
}

#[derive(Debug, Clone, Default)]
struct PositionAccumulator {
    line: u32,
    column: u32,
}

impl PositionAccumulator {
    /// Sets this accumulator to a new position and returns the
    /// difference from the old position.
    ///
    /// If the line is unchanged, the returned column is the difference
    /// between the new and current column. Otherwise, the returned
    /// column is equal to the new column.
    fn set(&mut self, line: u32, col: u32) -> (u32, u32) {
        let out = if line == self.line {
            (0, col.saturating_sub(self.column))
        } else {
            (line.saturating_sub(self.line), col)
        };

        self.line = line;
        self.column = col;

        out
    }
}

#[derive(Debug, Clone, Default)]
struct IndexAccumulator(u32);

impl IndexAccumulator {
    /// Sets this accumulator to a new value and returns the difference
    /// from the previous value.
    fn set(&mut self, idx: u32) -> i32 {
        let out = (idx as i64 - self.0 as i64) as i32;
        self.0 = idx;
        out
    }
}

/// Running state for encoding the scopes for a source.
#[derive(Debug, Clone, Default)]
struct EncodeScopeState {
    /// The running position, used for the start and end of scopes.
    position: PositionAccumulator,
    /// The running name index.
    name_idx: IndexAccumulator,
    /// The running kind index.
    kind_idx: IndexAccumulator,
}

/// Encode the collection of scopes corresponding to one source file.
///
/// The returned string is one entry in the encoded sourcemap's `scopes` array.
pub fn encode_scopes(scopes: &OriginalScopes) -> String {
    let OriginalScopes { all_scopes, roots } = scopes;

    // A scope is recursively encoded as `start_record` ~ `variables` ~ `children` ~ `end_record`.
    // We organize this using a stack containing "start", "vars", and "end" entries.
    //
    // Initially the stack contains `start r_1`, … , `start r_n` for the root scopes r_1, … ,r_n,
    // with `start r_1` on top.
    //
    // When we pop `start s` we write the start record for s to the output string, then we push
    // `end s`, then we push `start c` for all children c of s in reverse order, and finally we push `vars v`. So a stack
    // `start s, [rest]` gets replaced by `vars v, start c_1, …, start c_n, end s, [rest]` where c_i are the
    // children of s.
    //
    // When we pop `end s` we simply write the end record for s to the output string.
    let mut in_progress = Vec::new();
    let mut state = EncodeScopeState::default();
    let mut out = String::new();
    let mut first = true;

    for idx in roots.iter().rev() {
        in_progress.push(WriteRecord::Start(&all_scopes[*idx]));
    }

    while let Some(record) = in_progress.pop() {
        if !first {
            out.push(',');
        } else {
            first = false;
        }

        match record {
            WriteRecord::Start(scope) => {
                encode_scope_start(scope, &mut state, &mut out);
                in_progress.push(WriteRecord::End(scope.end_line, scope.end_col));

                for idx in scope.children.iter().rev() {
                    in_progress.push(WriteRecord::Start(&all_scopes[*idx]));
                }

                if let Some(vars) = scope.variables.as_ref() {
                    in_progress.push(WriteRecord::Variables(&vars));
                }
            }
            WriteRecord::Variables(vars) => {
                encode_scope_variables(vars, &mut out);
            }
            WriteRecord::End(end_line, end_col) => {
                encode_scope_end(end_line, end_col, &mut state, &mut out);
            }
        }
    }

    out
}

/// Encodes one scope start record of the form
/// `B <flags> <line> <column> <name_or_kind>? <kind>?`.
fn encode_scope_start(scope: &RawOriginalScope, state: &mut EncodeScopeState, out: &mut String) {
    // Indicates that `<name_or_kind>` is present and contains a name index.
    const NAME_FLAG: u32 = 0x1;
    // Indicates that either `<name_or_kind>` or `<kind>` is present and contains
    // a kind index, depending on whether `NAME_FLAG` is also set.
    const KIND_FLAG: u32 = 0x2;
    // Indicates that this scope creates a stack frame.
    const STACKFRAME_FLAG: u32 = 0x4;

    let RawOriginalScope {
        start_line,
        start_col,
        name_id,
        kind_id,
        is_stack_frame,
        end_line: _,
        end_col: _,
        children: _,
        parent: _,
        variables: _,
    } = scope;

    let name_id = (*name_id != u32::MAX).then_some(*name_id);
    let kind_id = (*kind_id != u32::MAX).then_some(*kind_id);

    let mut flags = 0u32;

    if name_id.is_some() {
        flags |= NAME_FLAG;
    }

    if kind_id.is_some() {
        flags |= KIND_FLAG;
    }

    if *is_stack_frame {
        flags |= STACKFRAME_FLAG;
    }

    let (line_incr, col_incr) = state.position.set(*start_line, *start_col);

    let name_incr = name_id.map(|id| state.name_idx.set(id));
    let kind_incr = kind_id.map(|id| state.kind_idx.set(id));

    let _ = write!(
        out,
        "B{}{}{}",
        Vlq::from(flags),
        Vlq::from(line_incr),
        Vlq::from(col_incr)
    );

    if let Some(name_incr) = name_incr {
        let _ = write!(out, "{}", Vlq::from(name_incr));
    }

    if let Some(kind_incr) = kind_incr {
        let _ = write!(out, "{}", Vlq::from(kind_incr));
    }
}

/// Encodes one scope variable record of the form `V <variables>`.
///
/// `<variables>` here is the unparsed string from the original sourcemap.
fn encode_scope_variables(vars: &str, out: &mut String) {
    let _ = write!(out, "V{vars}");
}

/// Encodes one scope end record of the form `C <line> <column>`.
fn encode_scope_end(end_line: u32, end_col: u32, state: &mut EncodeScopeState, out: &mut String) {
    let (line_incr, col_incr) = state.position.set(end_line, end_col);

    let _ = write!(out, "C{}{}", Vlq::from(line_incr), Vlq::from(col_incr));
}
