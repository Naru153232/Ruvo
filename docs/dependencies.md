# 依存パッケージ一覧

[採用理由とコスト](../DEPENDENCIES.md) ・ [生成スクリプト](../scripts/dependencies.ts)

Cargo の全機能、開発・テスト用、別の OS 用を含む一覧です。個々の成果物に含むものは異なります。
「下位」はそのパッケージから直接または間接的に参照する外部パッケージの数です。
同一の名前と版を重複して数えず、別の版は別々に扱います。ライセンスは各パッケージの宣言です。

## Rust の直接依存 41 件

| 名前 | 版 | ライセンス | 下位 |
|---|---|---|---:|
| anyhow | 1.0.105 | MIT OR Apache-2.0 | 0 |
| base64 | 0.22.1 | MIT OR Apache-2.0 | 0 |
| block2 | 0.6.2 | MIT | 2 |
| clap | 4.6.10 | MIT OR Apache-2.0 | 20 |
| cssparser | 0.38.0 | MPL-2.0 | 11 |
| ctrlc | 3.5.4 | MIT OR Apache-2.0 | 11 |
| dispatch2 | 0.3.1 | Zlib OR Apache-2.0 OR MIT | 5 |
| getrandom | 0.3.4 | MIT OR Apache-2.0 | 5 |
| glifo | 0.6.0 | Apache-2.0 OR MIT | 52 |
| jni | 0.22.5 | MIT OR Apache-2.0 | 19 |
| lightningcss | 1.0.0-alpha.72 | MPL-2.0 | 74 |
| notify | 9.0.1 | CC0-1.0 | 24 |
| objc2-app-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 17 |
| objc2-av-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| objc2-core-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 6 |
| objc2-core-graphics | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 10 |
| objc2-core-haptics | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| objc2-core-location | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| objc2-foundation | 0.3.2 | MIT | 7 |
| objc2-image-io | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 11 |
| objc2-quartz-core | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 12 |
| objc2-ui-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 19 |
| objc2-user-notifications | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| objc2 | 0.6.5 | MIT | 1 |
| oxc | 0.155.0 | MIT | 124 |
| oxc_codegen | 0.155.0 | MIT | 92 |
| parley | 0.14.0 | Apache-2.0 OR MIT | 83 |
| png | 0.18.1 | MIT OR Apache-2.0 | 10 |
| rquickjs | 0.15.0 | MIT | 49 |
| serde | 1.0.230 | MIT OR Apache-2.0 | 6 |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | 10 |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | 9 |
| skrifa | 0.50.0 | MIT OR Apache-2.0 | 20 |
| tempfile | 3.27.0 | MIT OR Apache-2.0 | 31 |
| ttf-parser | 0.25.1 | MIT OR Apache-2.0 | 0 |
| tungstenite | 0.30.0 | MIT OR Apache-2.0 | 39 |
| unicode-bidi | 0.3.18 | MIT OR Apache-2.0 | 0 |
| unicode-linebreak | 0.1.5 | Apache-2.0 | 0 |
| unicode-segmentation | 1.14.0 | MIT OR Apache-2.0 | 0 |
| usvg | 0.51.0 | Apache-2.0 OR MIT | 30 |
| vello_cpu | 0.5.0 | Apache-2.0 OR MIT | 53 |

## Rust の間接依存 310 件

| 名前 | 版 | ライセンス | 下位 |
|---|---|---|---:|
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | 0 |
| ahash | 0.8.17 | MIT OR Apache-2.0 | 29 |
| aho-corasick | 1.1.5 | Unlicense OR MIT | 1 |
| allocator-api2 | 0.2.21 | MIT OR Apache-2.0 | 0 |
| android_system_properties | 0.1.7 | MIT OR Apache-2.0 | 1 |
| anstream | 1.0.1 | MIT OR Apache-2.0 | 10 |
| anstyle-parse | 1.0.1 | MIT OR Apache-2.0 | 1 |
| anstyle-query | 1.1.6 | MIT OR Apache-2.0 | 2 |
| anstyle-wincon | 3.0.12 | MIT OR Apache-2.0 | 4 |
| anstyle | 1.0.15 | MIT OR Apache-2.0 | 0 |
| arrayref | 0.3.9 | BSD-2-Clause | 0 |
| arrayvec | 0.7.9 | MIT OR Apache-2.0 | 0 |
| autocfg | 1.5.2 | Apache-2.0 OR MIT | 0 |
| base64-simd | 0.8.0 | MIT | 2 |
| base64 | 0.23.1 | MIT OR Apache-2.0 | 0 |
| bindgen | 0.72.1 | BSD-3-Clause | 25 |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | 0 |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | 3 |
| block-buffer | 0.12.3 | MIT OR Apache-2.0 | 2 |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 | 0 |
| bytecount | 0.6.9 | Apache-2.0/MIT | 0 |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | 5 |
| bytemuck_derive | 1.12.1 | Zlib OR Apache-2.0 OR MIT | 4 |
| bytes | 1.12.2 | MIT | 0 |
| castaway | 0.2.4 | MIT | 1 |
| cc | 1.15.0 | MIT OR Apache-2.0 | 2 |
| cexpr | 0.6.0 | Apache-2.0/MIT | 3 |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | 0 |
| cfg_aliases | 0.2.2 | MIT | 0 |
| chacha20 | 0.10.2 | MIT OR Apache-2.0 | 4 |
| clang-sys | 1.9.1 | Apache-2.0 | 5 |
| clap_builder | 4.6.10 | MIT OR Apache-2.0 | 13 |
| clap_derive | 4.6.9 | MIT OR Apache-2.0 | 5 |
| clap_lex | 1.1.2 | MIT OR Apache-2.0 | 0 |
| cobs | 0.3.0 | MIT OR Apache-2.0 | 6 |
| color | 0.3.3 | Apache-2.0 OR MIT | 6 |
| colorchoice | 1.0.6 | MIT OR Apache-2.0 | 0 |
| compact_str | 0.10.0 | MIT | 6 |
| const-oid | 0.10.3 | Apache-2.0 OR MIT | 0 |
| const-str | 1.1.0 | MIT | 0 |
| convert_case | 0.12.0 | MIT | 1 |
| convert_case | 0.6.0 | MIT | 1 |
| cow-utils | 0.1.3 | MIT | 0 |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | 1 |
| cpufeatures | 0.3.2 | MIT OR Apache-2.0 | 1 |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | 1 |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | 3 |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 | 2 |
| cssparser-color | 0.5.0 | MPL-2.0 | 20 |
| cssparser-macros | 0.7.1 | MPL-2.0 | 4 |
| cssparser | 0.37.0 | MPL-2.0 | 19 |
| data-encoding | 2.11.1 | MIT | 0 |
| data-url | 0.3.2 | MIT OR Apache-2.0 | 0 |
| digest | 0.10.7 | MIT OR Apache-2.0 | 5 |
| digest | 0.11.3 | MIT OR Apache-2.0 | 5 |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | 4 |
| dlib | 0.5.3 | MIT | 3 |
| dragonbox_ecma | 0.1.12 | Apache-2.0 WITH LLVM-exception OR BSL-1.0 | 0 |
| dtoa-short | 0.3.5 | MPL-2.0 | 1 |
| dtoa | 1.0.11 | MIT OR Apache-2.0 | 0 |
| either | 1.19.0 | MIT OR Apache-2.0 | 0 |
| embedded-io | 0.4.0 | MIT OR Apache-2.0 | 0 |
| embedded-io | 0.6.1 | MIT OR Apache-2.0 | 0 |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | 0 |
| errno | 0.3.15 | MIT OR Apache-2.0 | 3 |
| escape-simd | 0.1.1 | MIT AND Apache-2.0 | 0 |
| etagere | 0.3.1 | MIT OR Apache-2.0 | 3 |
| euclid | 0.22.14 | MIT OR Apache-2.0 | 2 |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | 0 |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | 1 |
| fearless_simd | 1.4.0 | Apache-2.0 OR MIT | 0 |
| fearless_simd_macros | 0.1.0 | Apache-2.0 OR MIT | 4 |
| filtra_types | 0.1.1 | Apache-2.0 OR MIT | 0 |
| find-msvc-tools | 0.1.18 | MIT OR Apache-2.0 | 0 |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | 6 |
| float-cmp | 0.9.0 | MIT | 0 |
| foldhash | 0.2.0 | Zlib | 0 |
| font-types | 0.12.7 | MIT OR Apache-2.0 | 6 |
| fontique | 0.14.0 | Apache-2.0 OR MIT | 57 |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | 0 |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | 0 |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | 4 |
| generic-array | 0.14.7 | MIT | 2 |
| getrandom | 0.4.4 | MIT OR Apache-2.0 | 20 |
| glob | 0.3.4 | MIT OR Apache-2.0 | 0 |
| guillotiere | 0.7.0 | MIT/Apache-2.0 | 3 |
| harfrust | 0.16.2 | MIT | 21 |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | 3 |
| heck | 0.5.0 | MIT OR Apache-2.0 | 0 |
| hmac-sha1-compact | 1.1.10 | ISC | 0 |
| http | 1.6.0 | MIT OR Apache-2.0 | 2 |
| httparse | 1.10.1 | MIT OR Apache-2.0 | 0 |
| hybrid-array | 0.4.16 | MIT OR Apache-2.0 | 1 |
| icu_collections | 2.4.0 | Unicode-3.0 | 20 |
| icu_locale_core | 2.4.0 | Unicode-3.0 | 19 |
| icu_locale_fallback | 2.4.0 | Unicode-3.0 | 24 |
| icu_locale_fallback_data | 2.4.0 | Unicode-3.0 | 0 |
| icu_normalizer | 2.4.0 | Unicode-3.0 | 30 |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 | 0 |
| icu_properties | 2.4.0 | Unicode-3.0 | 27 |
| icu_properties_data | 2.4.0 | Unicode-3.0 | 0 |
| icu_provider | 2.4.0 | Unicode-3.0 | 21 |
| icu_segmenter | 2.4.0 | Unicode-3.0 | 30 |
| icu_segmenter_data | 2.4.0 | Unicode-3.0 | 0 |
| imagesize | 0.15.0 | MIT | 0 |
| indexmap | 2.15.0 | Apache-2.0 OR MIT | 11 |
| inotify-sys | 0.1.8 | ISC | 1 |
| inotify | 0.11.5 | ISC | 3 |
| is_terminal_polyfill | 1.70.2 | MIT OR Apache-2.0 | 0 |
| itertools | 0.10.5 | MIT/Apache-2.0 | 1 |
| itertools | 0.15.0 | MIT OR Apache-2.0 | 1 |
| itoa | 1.0.19 | MIT OR Apache-2.0 | 0 |
| jni-macros | 0.22.5 | MIT OR Apache-2.0 | 8 |
| jni-sys-macros | 0.4.1 | MIT OR Apache-2.0 | 4 |
| jni-sys | 0.4.1 | MIT OR Apache-2.0 | 5 |
| js-sys | 0.3.107 | MIT OR Apache-2.0 | 16 |
| json-escape-simd | 3.1.3 | MIT | 1 |
| kqueue-sys | 1.1.2 | MIT | 2 |
| kqueue | 1.2.1 | MIT | 3 |
| kurbo | 0.13.2 | Apache-2.0 OR MIT | 13 |
| lazy_static | 1.5.1 | MIT OR Apache-2.0 | 0 |
| libc | 0.2.192 | MIT OR Apache-2.0 | 0 |
| libloading | 0.8.9 | ISC | 2 |
| lightningcss-derive | 1.0.0-alpha.43 | MPL-2.0 | 6 |
| linebender_resource_handle | 0.1.1 | Apache-2.0 OR MIT | 0 |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 0 |
| litemap | 0.8.3 | Unicode-3.0 | 0 |
| log | 0.4.35 | MIT OR Apache-2.0 | 0 |
| memchr | 2.8.4 | Unlicense OR MIT | 0 |
| memmap2 | 0.9.12 | MIT OR Apache-2.0 | 1 |
| minimal-lexical | 0.2.1 | MIT/Apache-2.0 | 0 |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | 2 |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | 2 |
| mio | 1.2.6 | MIT | 5 |
| nix | 0.32.0 | MIT | 4 |
| nom | 7.1.3 | MIT | 2 |
| nonmax | 0.5.5 | MIT OR Apache-2.0 | 0 |
| notify-types | 2.3.1 | MIT OR Apache-2.0 | 1 |
| num-bigint | 0.5.1 | MIT OR Apache-2.0 | 3 |
| num-integer | 0.1.47 | MIT OR Apache-2.0 | 2 |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | 1 |
| objc2-cloud-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| objc2-core-data | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| objc2-core-image | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| objc2-core-services | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 7 |
| objc2-core-text | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 11 |
| objc2-core-video | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 11 |
| objc2-encode | 4.1.0 | MIT | 0 |
| objc2-io-surface | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 7 |
| objc2-metal | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | 0 |
| once_cell_polyfill | 1.70.2 | MIT OR Apache-2.0 | 0 |
| outref | 0.5.2 | MIT | 0 |
| oxc-browserslist | 5.0.2 | MIT | 31 |
| oxc_allocator | 0.155.0 | MIT | 16 |
| oxc_ast | 0.155.0 | MIT | 74 |
| oxc_ast_macros | 0.155.0 | MIT | 14 |
| oxc_ast_visit | 0.155.0 | MIT | 75 |
| oxc_compat | 0.155.0 | MIT | 65 |
| oxc_data_structures | 0.155.0 | MIT | 10 |
| oxc_diagnostics | 0.155.0 | MIT | 66 |
| oxc_ecmascript | 0.155.0 | MIT | 79 |
| oxc_estree | 0.155.0 | MIT | 0 |
| oxc_index | 5.0.1 | MIT | 8 |
| oxc_parser | 0.155.0 | MIT | 81 |
| oxc_regular_expression | 0.155.0 | MIT | 69 |
| oxc_semantic | 0.155.0 | MIT | 84 |
| oxc_sourcemap | 9.0.0 | BSD-3-Clause | 17 |
| oxc_span | 0.155.0 | MIT | 35 |
| oxc_str | 0.155.0 | MIT | 26 |
| oxc_syntax | 0.155.0 | MIT | 42 |
| oxc_transformer | 0.155.0 | MIT | 113 |
| oxc_transformer_plugins | 0.155.0 | MIT | 116 |
| oxc_traverse | 0.155.0 | MIT | 85 |
| parcel_selectors | 0.28.3 | MPL-2.0 | 30 |
| parlance | 0.1.2 | Apache-2.0 OR MIT | 0 |
| parley_data | 0.14.0 | Apache-2.0 OR MIT | 28 |
| parley_emoji | 0.14.0 | MIT | 0 |
| parley_engine | 0.14.0 | Apache-2.0 OR MIT | 47 |
| pastey | 0.1.1 | MIT OR Apache-2.0 | 0 |
| pathdiff | 0.2.3 | MIT/Apache-2.0 | 0 |
| peniko | 0.6.1 | Apache-2.0 OR MIT | 18 |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | 0 |
| phf | 0.11.3 | MIT | 2 |
| phf | 0.13.1 | MIT | 13 |
| phf | 0.14.0 | MIT | 13 |
| phf_codegen | 0.11.3 | MIT | 5 |
| phf_generator | 0.11.3 | MIT | 4 |
| phf_generator | 0.13.1 | MIT | 3 |
| phf_generator | 0.14.0 | MIT | 3 |
| phf_macros | 0.13.1 | MIT | 8 |
| phf_macros | 0.14.0 | MIT | 8 |
| phf_shared | 0.11.3 | MIT | 1 |
| phf_shared | 0.13.1 | MIT | 1 |
| phf_shared | 0.14.0 | MIT | 1 |
| pico-args | 0.5.0 | MIT | 0 |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | 0 |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | 0 |
| polycool | 0.4.0 | MIT OR Apache-2.0 | 1 |
| postcard | 1.2.0 | MIT OR Apache-2.0 | 12 |
| potential_utf | 0.1.6 | Unicode-3.0 | 16 |
| precomputed-hash | 0.1.1 | MIT | 0 |
| prettyplease | 0.2.37 | MIT OR Apache-2.0 | 4 |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | 17 |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | 1 |
| quote | 1.0.47 | MIT OR Apache-2.0 | 2 |
| r-efi | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | 0 |
| r-efi | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | 0 |
| rand | 0.10.5 | MIT OR Apache-2.0 | 23 |
| rand | 0.8.8 | MIT OR Apache-2.0 | 1 |
| rand_core | 0.10.1 | MIT OR Apache-2.0 | 0 |
| rand_core | 0.6.4 | MIT OR Apache-2.0 | 0 |
| read-fonts | 0.47.0 | MIT OR Apache-2.0 | 19 |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | 3 |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | 0 |
| regex | 1.13.2 | MIT OR Apache-2.0 | 4 |
| relative-path | 2.1.0 | MIT OR Apache-2.0 | 6 |
| ropey | 1.6.1 | MIT | 9 |
| roxmltree | 0.21.3 | MIT OR Apache-2.0 | 1 |
| rquickjs-core | 0.15.0 | MIT | 38 |
| rquickjs-macro | 0.15.0 | MIT | 48 |
| rquickjs-sys | 0.15.0 | MIT | 29 |
| rustc-hash | 2.1.5 | Apache-2.0 OR MIT | 0 |
| rustc_version | 0.4.1 | MIT OR Apache-2.0 | 1 |
| rustix | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 8 |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | 0 |
| same-file | 1.0.6 | Unlicense/MIT | 3 |
| self_cell | 1.3.0 | Apache-2.0 OR GPL-2.0-only | 0 |
| semver | 1.0.28 | MIT OR Apache-2.0 | 0 |
| seq-macro | 0.3.6 | MIT OR Apache-2.0 | 0 |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | 5 |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | 4 |
| sha1 | 0.11.0 | MIT OR Apache-2.0 | 9 |
| shlex | 1.3.0 | MIT OR Apache-2.0 | 0 |
| shlex | 2.0.1 | MIT OR Apache-2.0 | 0 |
| simd-adler32 | 0.3.10 | MIT | 0 |
| simd_cesu8 | 1.2.1 | Apache-2.0 OR MIT | 1 |
| simdutf8 | 0.1.5 | MIT OR Apache-2.0 | 0 |
| simplecss | 0.2.2 | Apache-2.0 OR MIT | 1 |
| siphasher | 1.0.5 | MIT OR Apache-2.0 | 0 |
| slab | 0.4.12 | MIT | 0 |
| smallvec | 1.16.7 | MIT OR Apache-2.0 | 7 |
| smawk | 0.3.3 | MIT | 0 |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | 0 |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | 0 |
| str_indices | 0.4.4 | MIT OR Apache-2.0 | 0 |
| strict-num | 0.1.1 | MIT | 1 |
| strsim | 0.11.1 | MIT | 0 |
| svgtypes | 0.16.2 | Apache-2.0 OR MIT | 15 |
| syn | 1.0.109 | MIT OR Apache-2.0 | 3 |
| syn | 2.0.119 | MIT OR Apache-2.0 | 3 |
| syn | 3.0.10 | MIT OR Apache-2.0 | 3 |
| synstructure | 0.14.0 | MIT | 4 |
| textwrap | 0.16.4 | MIT | 33 |
| thiserror-impl | 2.0.24 | MIT OR Apache-2.0 | 4 |
| thiserror | 2.0.24 | MIT OR Apache-2.0 | 5 |
| tiny-skia-path | 0.12.0 | BSD-3-Clause | 9 |
| tinystr | 0.8.5 | Unicode-3.0 | 16 |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | 6 |
| toml_edit | 0.25.22+spec-1.1.0 | MIT OR Apache-2.0 | 16 |
| toml_parser | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 | 2 |
| typenum | 1.20.1 | MIT OR Apache-2.0 | 0 |
| unicode-id-start | 1.5.0 | (MIT OR Apache-2.0) AND Unicode-3.0 | 0 |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | 0 |
| unicode-width | 0.2.3 | MIT OR Apache-2.0 | 0 |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT | 1 |
| utf8parse | 0.2.2 | Apache-2.0 OR MIT | 0 |
| utf_types | 1.0.0 | Apache-2.0 OR MIT | 0 |
| vello_common | 0.5.0 | Apache-2.0 OR MIT | 37 |
| version_check | 0.9.5 | MIT/Apache-2.0 | 0 |
| vsimd | 0.8.0 | MIT | 0 |
| walkdir | 2.5.1 | Unlicense/MIT | 4 |
| wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 0 |
| wasip2 | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 1 |
| wasm-bindgen-macro-support | 0.2.130 | MIT OR Apache-2.0 | 6 |
| wasm-bindgen-macro | 0.2.130 | MIT OR Apache-2.0 | 7 |
| wasm-bindgen-shared | 0.2.130 | MIT OR Apache-2.0 | 1 |
| wasm-bindgen | 0.2.130 | MIT OR Apache-2.0 | 10 |
| winapi-util | 0.1.11 | Unlicense OR MIT | 2 |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 | 10 |
| windows-core | 0.62.2 | MIT OR Apache-2.0 | 9 |
| windows-future | 0.3.2 | MIT OR Apache-2.0 | 11 |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 | 4 |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 | 4 |
| windows-link | 0.100.0 | MIT OR Apache-2.0 | 0 |
| windows-link | 0.101.0 | MIT OR Apache-2.0 | 0 |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | 0 |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 | 10 |
| windows-result | 0.4.1 | MIT OR Apache-2.0 | 1 |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 | 1 |
| windows-sys | 0.101.0 | MIT OR Apache-2.0 | 1 |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | 1 |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 | 1 |
| windows | 0.62.2 | MIT OR Apache-2.0 | 14 |
| winnow | 1.0.5 | MIT | 1 |
| wit-bindgen | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 0 |
| writeable | 0.6.4 | Unicode-3.0 | 0 |
| xxhash-rust | 0.8.21 | BSL-1.0 | 0 |
| yeslogic-fontconfig-sys | 6.0.2 | MIT | 6 |
| yoke-derive | 0.8.4 | Unicode-3.0 | 5 |
| yoke | 0.8.4 | Unicode-3.0 | 9 |
| zerocopy-derive | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | 4 |
| zerocopy | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | 5 |
| zerofrom-derive | 0.1.8 | Unicode-3.0 | 5 |
| zerofrom | 0.1.8 | Unicode-3.0 | 6 |
| zerotrie | 0.2.5 | Unicode-3.0 | 16 |
| zerovec-derive | 0.11.7 | Unicode-3.0 | 4 |
| zerovec | 0.11.9 | Unicode-3.0 | 14 |
| zlib-rs | 0.6.10 | Zlib | 0 |
| zmij | 1.0.23 | MIT | 0 |

## TypeScript SDK

| 名前 | 版 | ライセンス | 区分 |
|---|---|---|---|
| @types/node | 22.20.8 | MIT | 開発用直接 |
| typescript | 5.9.3 | Apache-2.0 | 開発用直接 |
| undici-types | 6.21.0 | MIT | 開発用間接 |
