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

    insta::assert_debug_snapshot!(ranges, @r#"
    [
        GeneratedRange {
            start_line: 0,
            start_col: 408,
            end_line: 0,
            end_col: 414,
            stack_frame_type: Original,
            definition: None,
            children: [],
        },
        GeneratedRange {
            start_line: 0,
            start_col: 415,
            end_line: 0,
            end_col: 454,
            stack_frame_type: Original,
            definition: None,
            children: [
                GeneratedRange {
                    start_line: 0,
                    start_col: 429,
                    end_line: 0,
                    end_col: 431,
                    stack_frame_type: None,
                    definition: Some(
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
                    ),
                    call_site_source: Some(
                        "app.c",
                    ),
                    call_site_line: 12,
                    call_site_column: 13,
                    children: [],
                },
                GeneratedRange {
                    start_line: 0,
                    start_col: 438,
                    end_line: 0,
                    end_col: 439,
                    stack_frame_type: None,
                    definition: Some(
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
                    ),
                    call_site_source: Some(
                        "app.c",
                    ),
                    call_site_line: 12,
                    call_site_column: 13,
                    children: [],
                },
            ],
        },
        GeneratedRange {
            start_line: 0,
            start_col: 459,
            end_line: 0,
            end_col: 789,
            stack_frame_type: Original,
            definition: None,
            children: [
                GeneratedRange {
                    start_line: 0,
                    start_col: 477,
                    end_line: 0,
                    end_col: 488,
                    stack_frame_type: None,
                    definition: Some(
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
                    ),
                    call_site_source: Some(
                        "app.c",
                    ),
                    call_site_line: 18,
                    call_site_column: 2,
                    children: [],
                },
                GeneratedRange {
                    start_line: 0,
                    start_col: 490,
                    end_line: 0,
                    end_col: 780,
                    stack_frame_type: None,
                    definition: Some(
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
                    ),
                    call_site_source: Some(
                        "app.c",
                    ),
                    call_site_line: 18,
                    call_site_column: 2,
                    children: [
                        GeneratedRange {
                            start_line: 0,
                            start_col: 493,
                            end_line: 0,
                            end_col: 505,
                            stack_frame_type: None,
                            definition: Some(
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
                            ),
                            call_site_source: Some(
                                "/emsdk/emscripten/system/lib/libc/musl/src/stdio/printf.c",
                            ),
                            call_site_line: 20,
                            call_site_column: 7,
                            children: [
                                GeneratedRange {
                                    start_line: 0,
                                    start_col: 493,
                                    end_line: 0,
                                    end_col: 505,
                                    stack_frame_type: None,
                                    definition: Some(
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
                                    ),
                                    call_site_source: Some(
                                        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/vfprintf.c",
                                    ),
                                    call_site_line: 768,
                                    call_site_column: 8,
                                    children: [],
                                },
                            ],
                        },
                        GeneratedRange {
                            start_line: 0,
                            start_col: 507,
                            end_line: 0,
                            end_col: 773,
                            stack_frame_type: None,
                            definition: Some(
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
                            ),
                            call_site_source: Some(
                                "/emsdk/emscripten/system/lib/libc/musl/src/stdio/printf.c",
                            ),
                            call_site_line: 20,
                            call_site_column: 7,
                            children: [
                                GeneratedRange {
                                    start_line: 0,
                                    start_col: 507,
                                    end_line: 0,
                                    end_col: 773,
                                    stack_frame_type: None,
                                    definition: Some(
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
                                    ),
                                    call_site_source: Some(
                                        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/vfprintf.c",
                                    ),
                                    call_site_line: 768,
                                    call_site_column: 8,
                                    children: [],
                                },
                            ],
                        },
                    ],
                },
            ],
        },
        GeneratedRange {
            start_line: 0,
            start_col: 792,
            end_line: 0,
            end_col: 1153,
            stack_frame_type: Original,
            definition: None,
            children: [],
        },
        GeneratedRange {
            start_line: 0,
            start_col: 1155,
            end_line: 0,
            end_col: 1158,
            stack_frame_type: Original,
            definition: None,
            children: [],
        },
        GeneratedRange {
            start_line: 0,
            start_col: 1160,
            end_line: 0,
            end_col: 1163,
            stack_frame_type: Original,
            definition: None,
            children: [],
        },
        GeneratedRange {
            start_line: 0,
            start_col: 1167,
            end_line: 0,
            end_col: 1253,
            stack_frame_type: Original,
            definition: None,
            children: [],
        },
        GeneratedRange {
            start_line: 0,
            start_col: 1255,
            end_line: 0,
            end_col: 3958,
            stack_frame_type: Original,
            definition: None,
            children: [
                GeneratedRange {
                    start_line: 0,
                    start_col: 2594,
                    end_line: 0,
                    end_col: 2637,
                    stack_frame_type: None,
                    definition: Some(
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
                    ),
                    call_site_source: Some(
                        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/vfprintf.c",
                    ),
                    call_site_line: 615,
                    call_site_column: 7,
                    children: [],
                },
                GeneratedRange {
                    start_line: 0,
                    start_col: 2686,
                    end_line: 0,
                    end_col: 2725,
                    stack_frame_type: None,
                    definition: Some(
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
                    ),
                    call_site_source: Some(
                        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/vfprintf.c",
                    ),
                    call_site_line: 619,
                    call_site_column: 7,
                    children: [],
                },
                GeneratedRange {
                    start_line: 0,
                    start_col: 2832,
                    end_line: 0,
                    end_col: 2960,
                    stack_frame_type: None,
                    definition: Some(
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
                    ),
                    call_site_source: Some(
                        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/vfprintf.c",
                    ),
                    call_site_line: 632,
                    call_site_column: 7,
                    children: [],
                },
                GeneratedRange {
                    start_line: 0,
                    start_col: 3045,
                    end_line: 0,
                    end_col: 3047,
                    stack_frame_type: None,
                    definition: Some(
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
                    ),
                    call_site_source: Some(
                        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/vfprintf.c",
                    ),
                    call_site_line: 653,
                    call_site_column: 11,
                    children: [],
                },
                GeneratedRange {
                    start_line: 0,
                    start_col: 3067,
                    end_line: 0,
                    end_col: 3080,
                    stack_frame_type: None,
                    definition: Some(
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
                    ),
                    call_site_source: Some(
                        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/vfprintf.c",
                    ),
                    call_site_line: 653,
                    call_site_column: 11,
                    children: [
                        GeneratedRange {
                            start_line: 0,
                            start_col: 3069,
                            end_line: 0,
                            end_col: 3080,
                            stack_frame_type: None,
                            definition: Some(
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
                            ),
                            call_site_source: Some(
                                "/emsdk/emscripten/system/lib/libc/musl/src/string/strnlen.c",
                            ),
                            call_site_line: 4,
                            call_site_column: 17,
                            children: [],
                        },
                    ],
                },
                GeneratedRange {
                    start_line: 0,
                    start_col: 3095,
                    end_line: 0,
                    end_col: 3276,
                    stack_frame_type: None,
                    definition: Some(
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
                    ),
                    call_site_source: Some(
                        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/vfprintf.c",
                    ),
                    call_site_line: 653,
                    call_site_column: 11,
                    children: [
                        GeneratedRange {
                            start_line: 0,
                            start_col: 3097,
                            end_line: 0,
                            end_col: 3266,
                            stack_frame_type: None,
                            definition: Some(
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
                            ),
                            call_site_source: Some(
                                "/emsdk/emscripten/system/lib/libc/musl/src/string/strnlen.c",
                            ),
                            call_site_line: 4,
                            call_site_column: 17,
                            children: [],
                        },
                    ],
                },
            ],
        },
        GeneratedRange {
            start_line: 0,
            start_col: 3963,
            end_line: 0,
            end_col: 4159,
            stack_frame_type: Original,
            definition: None,
            children: [
                GeneratedRange {
                    start_line: 0,
                    start_col: 3978,
                    end_line: 0,
                    end_col: 4008,
                    stack_frame_type: None,
                    definition: Some(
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
                    ),
                    call_site_source: Some(
                        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/vfprintf.c",
                    ),
                    call_site_line: 178,
                    call_site_column: 17,
                    children: [],
                },
                GeneratedRange {
                    start_line: 0,
                    start_col: 4010,
                    end_line: 0,
                    end_col: 4158,
                    stack_frame_type: None,
                    definition: Some(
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
                    ),
                    call_site_source: Some(
                        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/vfprintf.c",
                    ),
                    call_site_line: 178,
                    call_site_column: 17,
                    children: [
                        GeneratedRange {
                            start_line: 0,
                            start_col: 4130,
                            end_line: 0,
                            end_col: 4132,
                            stack_frame_type: None,
                            definition: Some(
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
                            ),
                            call_site_source: Some(
                                "/emsdk/emscripten/system/lib/libc/musl/src/stdio/fwrite.c",
                            ),
                            call_site_line: 22,
                            call_site_column: 1,
                            children: [],
                        },
                        GeneratedRange {
                            start_line: 0,
                            start_col: 4136,
                            end_line: 0,
                            end_col: 4143,
                            stack_frame_type: None,
                            definition: Some(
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
                            ),
                            call_site_source: Some(
                                "/emsdk/emscripten/system/lib/libc/musl/src/stdio/fwrite.c",
                            ),
                            call_site_line: 22,
                            call_site_column: 1,
                            children: [],
                        },
                    ],
                },
            ],
        },
        GeneratedRange {
            start_line: 0,
            start_col: 4160,
            end_line: 0,
            end_col: 4275,
            stack_frame_type: Original,
            definition: None,
            children: [],
        },
        GeneratedRange {
            start_line: 0,
            start_col: 4278,
            end_line: 0,
            end_col: 4835,
            stack_frame_type: Original,
            definition: None,
            children: [],
        },
        GeneratedRange {
            start_line: 0,
            start_col: 4836,
            end_line: 0,
            end_col: 4950,
            stack_frame_type: Original,
            definition: None,
            children: [
                GeneratedRange {
                    start_line: 0,
                    start_col: 4888,
                    end_line: 0,
                    end_col: 4890,
                    stack_frame_type: None,
                    definition: Some(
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
                    ),
                    call_site_source: Some(
                        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/vfprintf.c",
                    ),
                    call_site_line: 186,
                    call_site_column: 1,
                    children: [],
                },
                GeneratedRange {
                    start_line: 0,
                    start_col: 4894,
                    end_line: 0,
                    end_col: 4900,
                    stack_frame_type: None,
                    definition: Some(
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
                    ),
                    call_site_source: Some(
                        "/emsdk/emscripten/system/lib/libc/musl/src/stdio/vfprintf.c",
                    ),
                    call_site_line: 186,
                    call_site_column: 1,
                    children: [],
                },
            ],
        },
        GeneratedRange {
            start_line: 0,
            start_col: 4952,
            end_line: 0,
            end_col: 4972,
            stack_frame_type: Original,
            definition: None,
            children: [],
        },
        GeneratedRange {
            start_line: 0,
            start_col: 4975,
            end_line: 0,
            end_col: 5261,
            stack_frame_type: Original,
            definition: None,
            children: [
                GeneratedRange {
                    start_line: 0,
                    start_col: 4986,
                    end_line: 0,
                    end_col: 4988,
                    stack_frame_type: None,
                    definition: Some(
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
                    ),
                    call_site_source: Some(
                        "/emsdk/emscripten/system/lib/libc/musl/src/multibyte/wctomb.c",
                    ),
                    call_site_line: 6,
                    call_site_column: 8,
                    children: [],
                },
                GeneratedRange {
                    start_line: 0,
                    start_col: 4990,
                    end_line: 0,
                    end_col: 5250,
                    stack_frame_type: None,
                    definition: Some(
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
                    ),
                    call_site_source: Some(
                        "/emsdk/emscripten/system/lib/libc/musl/src/multibyte/wctomb.c",
                    ),
                    call_site_line: 6,
                    call_site_column: 8,
                    children: [],
                },
            ],
        },
        GeneratedRange {
            start_line: 0,
            start_col: 5262,
            end_line: 0,
            end_col: 5268,
            stack_frame_type: Original,
            definition: None,
            children: [],
        },
        GeneratedRange {
            start_line: 0,
            start_col: 5270,
            end_line: 0,
            end_col: 5285,
            stack_frame_type: Original,
            definition: None,
            children: [],
        },
        GeneratedRange {
            start_line: 0,
            start_col: 5286,
            end_line: 0,
            end_col: 5290,
            stack_frame_type: Original,
            definition: None,
            children: [],
        },
        GeneratedRange {
            start_line: 0,
            start_col: 5292,
            end_line: 0,
            end_col: 5319,
            stack_frame_type: Original,
            definition: None,
            children: [],
        },
    ]
    "#);
}
