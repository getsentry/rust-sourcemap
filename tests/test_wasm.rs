use std::collections::BTreeMap;

use sourcemap::SourceMap;

#[test]
fn test_wasm_sourcemap_scopes() {
    let input: &[_] = include_bytes!("./fixtures/wasm-sourcemaps/app.wasm.map");

    let map = SourceMap::from_reader(input).unwrap();

    let mut scopes = BTreeMap::new();

    for (idx, source) in map.sources().enumerate() {
        let roots = map.scopes_for_source(idx as u32).collect::<Vec<_>>();
        scopes.insert(source, roots);
    }

    insta::assert_debug_snapshot!(scopes, @r#"
    {
        "/emsdk/emscripten/system/lib/libc/emscripten_memcpy.c": [
            OriginalScope {
                start_line: 24,
                start_col: 6,
                end_line: 24,
                end_col: 6,
                name: None,
                kind: None,
                is_stack_frame: true,
                children: [],
            },
        ],
        "/emsdk/emscripten/system/lib/libc/emscripten_memset.c": [
            OriginalScope {
                start_line: 28,
                start_col: 6,
                end_line: 28,
                end_col: 6,
                name: None,
                kind: None,
                is_stack_frame: true,
                children: [],
            },
        ],
        "/emsdk/emscripten/system/lib/libc/musl/src/errno/__errno_location.c": [],
        "/emsdk/emscripten/system/lib/libc/musl/src/multibyte/wcrtomb.c": [
            OriginalScope {
                start_line: 7,
                start_col: 5,
                end_line: 7,
                end_col: 5,
                name: None,
                kind: None,
                is_stack_frame: true,
                children: [],
            },
        ],
        "/emsdk/emscripten/system/lib/libc/musl/src/multibyte/wctomb.c": [],
        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/__stdio_write.c": [],
        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/__towrite.c": [],
        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/fwrite.c": [
            OriginalScope {
                start_line: 7,
                start_col: 9,
                end_line: 7,
                end_col: 9,
                name: None,
                kind: None,
                is_stack_frame: true,
                children: [],
            },
        ],
        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/printf.c": [
            OriginalScope {
                start_line: 16,
                start_col: 0,
                end_line: 16,
                end_col: 0,
                name: None,
                kind: None,
                is_stack_frame: true,
                children: [],
            },
        ],
        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/stdout.c": [],
        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/vfprintf.c": [
            OriginalScope {
                start_line: 198,
                start_col: 1,
                end_line: 198,
                end_col: 1,
                name: None,
                kind: None,
                is_stack_frame: true,
                children: [],
            },
        ],
        "/emsdk/emscripten/system/lib/libc/musl/src/string/memchr.c": [
            OriginalScope {
                start_line: 11,
                start_col: 0,
                end_line: 11,
                end_col: 0,
                name: None,
                kind: None,
                is_stack_frame: true,
                children: [],
            },
        ],
        "/emsdk/emscripten/system/lib/libc/musl/src/string/strnlen.c": [
            OriginalScope {
                start_line: 4,
                start_col: 17,
                end_line: 4,
                end_col: 17,
                name: None,
                kind: None,
                is_stack_frame: true,
                children: [],
            },
        ],
        "/emsdk/emscripten/system/lib/libc/wasi-helpers.c": [],
        "/emsdk/emscripten/system/lib/libemcc/emscripten_exception_builtins.c": [],
        "/emsdk/emscripten/system/lib/libemcc/stack_ops.S": [],
        "app.c": [
            OriginalScope {
                start_line: 5,
                start_col: 11,
                end_line: 5,
                end_col: 11,
                name: None,
                kind: None,
                is_stack_frame: true,
                children: [],
            },
        ],
    }
    "#);

    let mut out = Vec::new();

    map.to_writer(&mut out).unwrap();

    let map_in = serde_json::from_slice::<serde_json::Value>(input).unwrap();
    let scopes_in = map_in.get("scopes").unwrap();

    let map_out = serde_json::from_slice::<serde_json::Value>(&out).unwrap();
    let scopes_out = map_out.get("scopes").unwrap();

    assert_eq!(scopes_in, scopes_out);
}

#[test]
fn test_wasm_sourcemap_ranges() {
    let input: &[_] = include_bytes!("./fixtures/wasm-sourcemaps/app.wasm.map");

    let map = SourceMap::from_reader(input).unwrap();

    let ranges: Vec<_> = map.ranges().collect();

    insta::assert_debug_snapshot!(ranges);
}
