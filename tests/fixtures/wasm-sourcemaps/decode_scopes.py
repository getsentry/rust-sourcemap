"""Print the `scopes` and `ranges` of a source map written by Binaryen (Emscripten 7.0.1).

Usage: python3 decode_scopes.py app.wasm.map

The layout follows the scopes proposal's draft spec (https://tc39.es/ecma426/branch/proposal-scopes/):
  - `scopes` has one entry per source, `ranges` is a list of strings,
  - items start with a tag (B/C scope start/end, E/F range start/end, I callsite),
  - a range's definition is a (source index, scope index) pair.

This is a minimal reader for this fixture: it handles only the items listed above and the first
`ranges` string. Lines and columns are printed 1-based; range positions are byte offsets into the
.wasm file.
"""

import json
import sys

B64 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"


def vlqs(item):
    """Decode one comma-separated item into its unsigned VLQ values."""
    out, cur, shift = [], 0, 0
    for ch in item:
        digit = B64.index(ch)
        cur |= (digit & 31) << shift
        if digit & 32:
            shift += 5
        else:
            out.append(cur)
            cur, shift = 0, 0
    return out


def signed(u):
    return -(u >> 1) if u & 1 else u >> 1


def short(path):
    return path.rsplit("/", 1)[-1]


source_map = json.load(open(sys.argv[1]))
sources = source_map["sources"]

print("== scopes (one tree per source) ==")
scope_lines = {}  # source index -> 1-based start line of each scope, in order
for src_idx, tree in enumerate(source_map["scopes"]):
    if not tree:
        continue
    line = col = 0
    for item in tree.split(","):
        v = vlqs(item)
        if v[0] == 1:  # B: scope start (flags, line, column, ...)
            flags, d_line, c = v[1], v[2], v[3]
            line += d_line
            col = c if d_line else col + c
            scope_lines.setdefault(src_idx, []).append(line + 1)
            print(f"  {short(sources[src_idx]):20} START {line + 1}:{col + 1}  flags={flags:#x}")
        elif v[0] == 2:  # C: scope end (line, column)
            d_line, c = v[1], v[2]
            line += d_line
            col = c if d_line else col + c
            print(f"  {short(sources[src_idx]):20} END   {line + 1}:{col + 1}")

print("\n== ranges (byte offsets into the .wasm) ==")
offset, depth = 0, 0
def_src, def_scope = 0, 0
for item in source_map["ranges"][0].split(","):
    v = vlqs(item)
    if v[0] == 4:  # E: range start (flags, [line], column, [definition])
        flags, i = v[1], 2
        if flags & 1:  # has line; a wasm map is a single line, so it is unused
            i += 1
        offset += v[i]
        i += 1
        what = "function"
        if flags & 2:  # has definition: (source index, scope index), both relative
            d_src, d_scope = signed(v[i]), signed(v[i + 1])
            def_scope = def_scope + d_scope if d_src == 0 else d_scope
            def_src += d_src
            line = scope_lines[def_src][def_scope]
            what = f"inlined code from {short(sources[def_src])} (scope at line {line})"
        print(f"  {'  ' * depth}START {offset:#06x}  {what}")
        depth += 1
    elif v[0] == 5:  # F: range end ([line], column)
        offset += v[-1]
        depth -= 1
        print(f"  {'  ' * depth}END   {offset:#06x}")
    elif v[0] == 8:  # I: callsite (source index, line, column)
        print(f"  {'  ' * depth}CALLED FROM {short(sources[v[1]])} {v[2] + 1}:{v[3] + 1}")
