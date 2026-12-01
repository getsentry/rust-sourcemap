A small Emscripten build whose source map has `scopes` and `ranges` for the program's own code,
including a function that was inlined.

```sh
emcc app.c -O2 -fno-inline -gsource-map -Wl,--build-id -o app.js
```

emcc 7.0.1, Binaryen (wasm-opt) version 133. `app.js` is the Emscripten loader and isn't needed.

`-fno-inline` turns off LLVM's inlining, so `divide` reaches Binaryen as a separate function.
Binaryen's `-O2` then inlines it into `compute`, and Binaryen is the tool that writes `scopes` and
`ranges`. Without `-fno-inline`, LLVM inlines `divide` first and `app.c` gets no scopes entry.

## What the map contains

`python3 decode_scopes.py app.wasm.map` prints both fields (lines and columns 1-based, range
positions as byte offsets into `app.wasm`). For `compute`:

```
  START 0x019f  function
    START 0x01ad  inlined code from app.c (scope at line 6)
      CALLED FROM app.c 13:14
    END   0x01af
    START 0x01b6  inlined code from app.c (scope at line 6)
      CALLED FROM app.c 13:14
    END   0x01b7
  END   0x01c6
```

- `divide` is inlined into `compute` (func[3]) at the call on line 13, column 14. The two ranges
  match the disassembly: 0x1ad is `local.get 0` (the `a` argument) and 0x1b6 is `i32.div_s` (the
  `a / b`). `divide` is still exported as func[2].
- The map has 24 inlined call sites in total, most of them inside libc (for example `printf`
  inlined into `main`, `vfprintf` into `printf`).
- Each scope starts and ends at the same position (`app.c` is `"BEFL,CAA"`: line 6, column 12, in
  0-based form 5 and 11). Binaryen records where the inlined code came from, not the extent of
  the original function.
- The map's `names` is empty, so scopes carry no function names.

## Format

The map follows the scopes proposal's
[draft spec](https://tc39.es/ecma426/branch/proposal-scopes/) (source:
[tc39/ecma426, branch `proposal-scopes`](https://github.com/tc39/ecma426/tree/proposal-scopes),
last edited 10 Nov 2026):

- `scopes` is a list with one entry per source (a string, or null when the source has no scopes).
- `ranges` is a list of strings.
- Items start with a tag: `B`/`C` scope start/end, `E`/`F` range start/end, `I` callsite.
- A range's definition is a (source index, scope index) pair.

The explainer at
[tc39/source-map `proposals/scopes.md`](https://github.com/tc39/source-map/blob/main/proposals/scopes.md)
is out of date (last edited Sep 2025; it still describes a single `scopes` string), so use the
draft spec as the reference.

Binaryen reports `version 133`, but Emscripten 7.0.1 bundles Binaryen `main` at
[e7a4b90f](https://github.com/WebAssembly/binaryen/commit/e7a4b90f3c638d57dc5a9bf5b49a9a0342278af4)
(21 Nov 2026), which includes the scopes support added in
[binaryen#9400](https://github.com/WebAssembly/binaryen/pull/9400). The output may change with
[binaryen#9429](https://github.com/WebAssembly/binaryen/pull/9429) (full scopes for unnamed
functions), which is still open.

## Inspect

```sh
python3 decode_scopes.py app.wasm.map
jq -c '[.sources, .scopes] | transpose[] | select(.[1] != null)' app.wasm.map
jq -r '.ranges[0]' app.wasm.map
wasm-objdump -d app.wasm
```
