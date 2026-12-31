# 依存パッケージ一覧

[採用理由とコスト](../DEPENDENCIES.md) ・ [生成スクリプト](../scripts/dependencies.ts)

Cargo の全機能、開発・テスト用、別の OS 用を含む一覧です。個々の成果物に含むものは異なります。
「下位」はそのパッケージから直接または間接的に参照する外部パッケージの数です。
同一の名前と版を重複して数えず、別の版は別々に扱います。ライセンスは各パッケージの宣言です。

## Rust の直接依存 67 件

| 名前 | 版 | ライセンス | 下位 |
|---|---|---|---:|
| accesskit | 0.25.2 | MIT OR Apache-2.0 | 25 |
| accesskit_windows | 0.35.3 | MIT OR Apache-2.0 | 44 |
| accesskit_winit | 0.34.3 | Apache-2.0 | 250 |
| anyhow | 1.0.105 | MIT OR Apache-2.0 | 0 |
| arboard | 3.7.0 | MIT OR Apache-2.0 | 96 |
| base64 | 0.22.1 | MIT OR Apache-2.0 | 0 |
| block2 | 0.6.2 | MIT | 2 |
| clap | 4.6.10 | MIT OR Apache-2.0 | 20 |
| console | 0.16.8 | MIT | 3 |
| cssparser | 0.38.0 | MPL-2.0 | 11 |
| ctrlc | 3.5.4 | MIT OR Apache-2.0 | 11 |
| dispatch2 | 0.3.1 | Zlib OR Apache-2.0 OR MIT | 5 |
| find-msvc-tools | 0.1.18 | MIT OR Apache-2.0 | 0 |
| getrandom | 0.3.4 | MIT OR Apache-2.0 | 5 |
| getrandom | 0.4.4 | MIT OR Apache-2.0 | 21 |
| glifo | 0.6.0 | Apache-2.0 OR MIT | 52 |
| image | 0.25.10 | MIT OR Apache-2.0 | 29 |
| jni | 0.22.5 | MIT OR Apache-2.0 | 19 |
| libc | 0.2.192 | MIT OR Apache-2.0 | 0 |
| libloading | 0.8.9 | ISC | 2 |
| lightningcss | 1.0.0-alpha.72 | MPL-2.0 | 75 |
| notify-rust | 4.19.1 | MIT OR Apache-2.0 | 88 |
| notify | 9.0.1 | CC0-1.0 | 24 |
| objc2-app-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 17 |
| objc2-av-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 16 |
| objc2-avf-audio | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| objc2-core-foundation | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 6 |
| objc2-core-graphics | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 10 |
| objc2-core-haptics | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| objc2-core-location | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| objc2-core-media | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 14 |
| objc2-foundation | 0.3.2 | MIT | 7 |
| objc2-image-io | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 11 |
| objc2-local-authentication | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| objc2-quartz-core | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 12 |
| objc2-security | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 7 |
| objc2-ui-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 19 |
| objc2-user-notifications | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| objc2 | 0.6.5 | MIT | 1 |
| oxc | 0.155.0 | MIT | 125 |
| oxc_codegen | 0.155.0 | MIT | 92 |
| oxc_sourcemap | 9.0.0 | BSD-3-Clause | 17 |
| parley | 0.14.0 | Apache-2.0 OR MIT | 83 |
| png | 0.18.1 | MIT OR Apache-2.0 | 10 |
| rfd | 0.17.2 | MIT | 74 |
| rquickjs | 0.15.0 | MIT | 66 |
| rustls-native-certs | 0.8.5 | Apache-2.0 OR ISC OR MIT | 10 |
| rustls | 0.23.49 | Apache-2.0 OR ISC OR MIT | 51 |
| serde | 1.0.230 | MIT OR Apache-2.0 | 6 |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | 10 |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | 9 |
| skrifa | 0.50.0 | MIT OR Apache-2.0 | 20 |
| softbuffer | 0.4.8 | MIT OR Apache-2.0 | 99 |
| tempfile | 3.27.0 | MIT OR Apache-2.0 | 32 |
| ttf-parser | 0.25.1 | MIT OR Apache-2.0 | 0 |
| tungstenite | 0.30.0 | MIT OR Apache-2.0 | 71 |
| unicode-bidi | 0.3.18 | MIT OR Apache-2.0 | 0 |
| unicode-linebreak | 0.1.5 | Apache-2.0 | 0 |
| unicode-segmentation | 1.14.0 | MIT OR Apache-2.0 | 0 |
| ureq | 3.6.0 | MIT OR Apache-2.0 | 93 |
| usvg | 0.51.0 | Apache-2.0 OR MIT | 30 |
| vello_cpu | 0.5.0 | Apache-2.0 OR MIT | 62 |
| webpki-roots | 1.0.12 | CDLA-Permissive-2.0 | 2 |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | 1 |
| windows | 0.62.2 | MIT OR Apache-2.0 | 14 |
| winit | 0.30.13 | Apache-2.0 | 183 |
| zbus | 5.19.0 | MIT | 90 |

## Rust の間接依存 523 件

| 名前 | 版 | ライセンス | 下位 |
|---|---|---|---:|
| ab_glyph | 0.2.33 | Apache-2.0 | 3 |
| ab_glyph_rasterizer | 0.1.10 | Apache-2.0 | 0 |
| accesskit_atspi_common | 0.21.2 | MIT OR Apache-2.0 | 103 |
| accesskit_consumer | 0.39.3 | MIT OR Apache-2.0 | 30 |
| accesskit_ios | 0.3.0 | MIT OR Apache-2.0 | 51 |
| accesskit_macos | 0.27.3 | MIT OR Apache-2.0 | 43 |
| accesskit_unix | 0.24.2 | MIT OR Apache-2.0 | 106 |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | 0 |
| ahash | 0.8.17 | MIT OR Apache-2.0 | 30 |
| aho-corasick | 1.1.5 | Unlicense OR MIT | 1 |
| allocator-api2 | 0.2.21 | MIT OR Apache-2.0 | 0 |
| android-activity | 0.6.2 | MIT OR Apache-2.0 | 64 |
| android_system_properties | 0.1.7 | MIT OR Apache-2.0 | 1 |
| anstream | 1.0.1 | MIT OR Apache-2.0 | 10 |
| anstyle-parse | 1.0.1 | MIT OR Apache-2.0 | 1 |
| anstyle-query | 1.1.6 | MIT OR Apache-2.0 | 2 |
| anstyle-wincon | 3.0.12 | MIT OR Apache-2.0 | 4 |
| anstyle | 1.0.15 | MIT OR Apache-2.0 | 0 |
| arrayref | 0.3.9 | BSD-2-Clause | 0 |
| arrayvec | 0.7.9 | MIT OR Apache-2.0 | 0 |
| as-raw-xcb-connection | 1.0.1 | MIT OR Apache-2.0 | 0 |
| async-broadcast | 0.7.2 | MIT OR Apache-2.0 | 5 |
| async-channel | 2.5.0 | Apache-2.0 OR MIT | 7 |
| async-executor | 1.14.1 | Apache-2.0 OR MIT | 10 |
| async-io | 2.7.0 | Apache-2.0 OR MIT | 22 |
| async-lock | 3.5.0 | Apache-2.0 OR MIT | 4 |
| async-process | 2.6.0 | Apache-2.0 OR MIT | 33 |
| async-recursion | 1.2.0 | MIT OR Apache-2.0 | 4 |
| async-signal | 0.2.15 | Apache-2.0 OR MIT | 28 |
| async-task | 4.8.0 | Apache-2.0 OR MIT | 0 |
| async-trait | 0.1.92 | MIT OR Apache-2.0 | 4 |
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT | 0 |
| atspi-common | 0.13.0 | Apache-2.0 OR MIT | 95 |
| atspi-proxies | 0.13.0 | Apache-2.0 OR MIT | 96 |
| atspi | 0.29.0 | Apache-2.0 OR MIT | 97 |
| autocfg | 1.5.2 | Apache-2.0 OR MIT | 0 |
| aws-lc-rs | 1.20.0 | ISC AND (Apache-2.0 OR ISC) | 31 |
| aws-lc-sys | 0.48.0 | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) | 29 |
| base64-simd | 0.8.0 | MIT | 2 |
| base64 | 0.23.1 | MIT OR Apache-2.0 | 0 |
| bindgen | 0.72.1 | BSD-3-Clause | 25 |
| bitflags | 1.3.2 | MIT/Apache-2.0 | 0 |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | 0 |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | 3 |
| block-buffer | 0.12.3 | MIT OR Apache-2.0 | 2 |
| block2 | 0.5.1 | MIT | 3 |
| blocking | 1.7.0 | Apache-2.0 OR MIT | 14 |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 | 0 |
| bytecount | 0.6.9 | Apache-2.0/MIT | 0 |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | 5 |
| bytemuck_derive | 1.12.1 | Zlib OR Apache-2.0 OR MIT | 4 |
| byteorder-lite | 0.1.0 | Unlicense OR MIT | 0 |
| bytes | 1.12.2 | MIT | 0 |
| calloop-wayland-source | 0.3.0 | MIT | 71 |
| calloop | 0.13.0 | MIT | 35 |
| castaway | 0.2.4 | MIT | 1 |
| cc | 1.15.0 | MIT OR Apache-2.0 | 25 |
| cexpr | 0.6.0 | Apache-2.0/MIT | 3 |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | 0 |
| cfg_aliases | 0.2.2 | MIT | 0 |
| chacha20 | 0.10.2 | MIT OR Apache-2.0 | 4 |
| clang-sys | 1.9.1 | Apache-2.0 | 5 |
| clap_builder | 4.6.10 | MIT OR Apache-2.0 | 13 |
| clap_derive | 4.6.9 | MIT OR Apache-2.0 | 5 |
| clap_lex | 1.1.2 | MIT OR Apache-2.0 | 0 |
| clipboard-win | 5.5.0 | BSL-1.0 | 1 |
| cmake | 0.1.58 | MIT OR Apache-2.0 | 26 |
| cobs | 0.3.0 | MIT OR Apache-2.0 | 6 |
| color | 0.3.3 | Apache-2.0 OR MIT | 6 |
| color_quant | 1.1.0 | MIT | 0 |
| colorchoice | 1.0.6 | MIT OR Apache-2.0 | 0 |
| compact_str | 0.10.0 | MIT | 6 |
| concurrent-queue | 2.5.0 | Apache-2.0 OR MIT | 1 |
| const-oid | 0.10.3 | Apache-2.0 OR MIT | 0 |
| const-str | 1.1.0 | MIT | 0 |
| convert_case | 0.12.0 | MIT | 1 |
| convert_case | 0.6.0 | MIT | 1 |
| core-foundation-sys | 0.8.7 | MIT OR Apache-2.0 | 0 |
| core-foundation | 0.10.1 | MIT OR Apache-2.0 | 2 |
| core-foundation | 0.9.4 | MIT OR Apache-2.0 | 2 |
| core-graphics-types | 0.1.3 | MIT OR Apache-2.0 | 4 |
| core-graphics | 0.23.2 | MIT OR Apache-2.0 | 12 |
| cow-utils | 0.1.3 | MIT | 0 |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | 1 |
| cpufeatures | 0.3.2 | MIT OR Apache-2.0 | 1 |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | 1 |
| crossbeam-channel | 0.5.17 | MIT OR Apache-2.0 | 1 |
| crossbeam-deque | 0.8.8 | MIT OR Apache-2.0 | 2 |
| crossbeam-epoch | 0.9.21 | MIT OR Apache-2.0 | 1 |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 | 0 |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | 3 |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 | 2 |
| cssparser-color | 0.5.0 | MPL-2.0 | 20 |
| cssparser-macros | 0.7.1 | MPL-2.0 | 4 |
| cssparser | 0.37.0 | MPL-2.0 | 19 |
| ctor | 0.10.1 | Apache-2.0 OR MIT | 1 |
| cursor-icon | 1.2.0 | MIT OR Apache-2.0 OR Zlib | 0 |
| data-encoding | 2.11.1 | MIT | 0 |
| data-url | 0.3.2 | MIT OR Apache-2.0 | 0 |
| deranged | 0.5.9 | MIT OR Apache-2.0 | 0 |
| digest | 0.10.7 | MIT OR Apache-2.0 | 5 |
| digest | 0.11.3 | MIT OR Apache-2.0 | 5 |
| dispatch | 0.2.0 | MIT | 0 |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | 4 |
| dlib | 0.5.3 | MIT | 3 |
| downcast-rs | 1.2.1 | MIT/Apache-2.0 | 0 |
| dpi | 0.1.2 | Apache-2.0 AND MIT | 0 |
| dragonbox_ecma | 0.1.12 | Apache-2.0 WITH LLVM-exception OR BSL-1.0 | 0 |
| dtoa-short | 0.3.5 | MPL-2.0 | 1 |
| dtoa | 1.0.11 | MIT OR Apache-2.0 | 0 |
| dtor | 0.8.1 | Apache-2.0 OR MIT | 0 |
| dunce | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 | 0 |
| either | 1.19.0 | MIT OR Apache-2.0 | 0 |
| embedded-io | 0.4.0 | MIT OR Apache-2.0 | 0 |
| embedded-io | 0.6.1 | MIT OR Apache-2.0 | 0 |
| encode_unicode | 1.0.0 | Apache-2.0 OR MIT | 0 |
| endi | 1.1.1 | MIT | 0 |
| enumflags2 | 0.7.12 | MIT OR Apache-2.0 | 9 |
| enumflags2_derive | 0.7.12 | MIT OR Apache-2.0 | 4 |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | 0 |
| errno | 0.3.15 | MIT OR Apache-2.0 | 3 |
| error-code | 3.4.0 | BSL-1.0 | 0 |
| escape-simd | 0.1.1 | MIT AND Apache-2.0 | 0 |
| etagere | 0.3.1 | MIT OR Apache-2.0 | 3 |
| euclid | 0.22.14 | MIT OR Apache-2.0 | 2 |
| event-listener-strategy | 0.5.4 | Apache-2.0 OR MIT | 3 |
| event-listener | 5.4.2 | Apache-2.0 OR MIT | 2 |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | 0 |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | 1 |
| fearless_simd | 1.4.0 | Apache-2.0 OR MIT | 0 |
| fearless_simd_macros | 0.1.0 | Apache-2.0 OR MIT | 4 |
| filtra_types | 0.1.1 | Apache-2.0 OR MIT | 0 |
| fixedbitset | 0.5.9 | MIT OR Apache-2.0 | 0 |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | 6 |
| float-cmp | 0.9.0 | MIT | 0 |
| foldhash | 0.1.5 | Zlib | 0 |
| foldhash | 0.2.0 | Zlib | 0 |
| font-types | 0.12.7 | MIT OR Apache-2.0 | 6 |
| fontique | 0.14.0 | Apache-2.0 OR MIT | 57 |
| foreign-types-macros | 0.2.4 | MIT/Apache-2.0 | 4 |
| foreign-types-shared | 0.3.1 | MIT/Apache-2.0 | 0 |
| foreign-types | 0.5.0 | MIT/Apache-2.0 | 6 |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | 0 |
| futures-io | 0.3.34 | MIT OR Apache-2.0 | 0 |
| futures-lite | 2.7.0 | Apache-2.0 OR MIT | 5 |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 | 4 |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | 0 |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | 9 |
| generic-array | 0.14.7 | MIT | 2 |
| gethostname | 1.1.0 | Apache-2.0 | 9 |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | 3 |
| gif | 0.14.2 | MIT OR Apache-2.0 | 2 |
| glob | 0.3.4 | MIT OR Apache-2.0 | 0 |
| guillotiere | 0.7.0 | MIT/Apache-2.0 | 3 |
| harfrust | 0.16.2 | MIT | 21 |
| hashbrown | 0.15.5 | MIT OR Apache-2.0 | 1 |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | 3 |
| heck | 0.5.0 | MIT OR Apache-2.0 | 0 |
| hermit-abi | 0.5.3 | MIT OR Apache-2.0 | 0 |
| hex | 0.4.3 | MIT OR Apache-2.0 | 0 |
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
| image-webp | 0.2.5 | MIT OR Apache-2.0 | 2 |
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
| jni-sys | 0.3.1 | MIT OR Apache-2.0 | 6 |
| jni-sys | 0.4.1 | MIT OR Apache-2.0 | 5 |
| jobserver | 0.1.36 | MIT OR Apache-2.0 | 22 |
| js-sys | 0.3.107 | MIT OR Apache-2.0 | 17 |
| json-escape-simd | 3.1.3 | MIT | 1 |
| kqueue-sys | 1.1.2 | MIT | 2 |
| kqueue | 1.2.1 | MIT | 3 |
| kurbo | 0.13.2 | Apache-2.0 OR MIT | 13 |
| lazy_static | 1.5.1 | MIT OR Apache-2.0 | 0 |
| libredox | 0.1.25 | MIT | 4 |
| lightningcss-derive | 1.0.0-alpha.43 | MPL-2.0 | 6 |
| linebender_resource_handle | 0.1.1 | Apache-2.0 OR MIT | 0 |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 0 |
| linux-raw-sys | 0.4.15 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 0 |
| litemap | 0.8.3 | Unicode-3.0 | 0 |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | 1 |
| log | 0.4.35 | MIT OR Apache-2.0 | 0 |
| mac-notification-sys | 0.6.16 | MIT/Apache-2.0 | 42 |
| memchr | 2.8.4 | Unlicense OR MIT | 0 |
| memmap2 | 0.9.12 | MIT OR Apache-2.0 | 1 |
| memoffset | 0.9.1 | MIT | 1 |
| minimal-lexical | 0.2.1 | MIT/Apache-2.0 | 0 |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | 2 |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | 2 |
| mio | 1.2.6 | MIT | 5 |
| moxcms | 0.8.2 | BSD-3-Clause OR Apache-2.0 | 3 |
| ndk-context | 0.1.1 | MIT OR Apache-2.0 | 0 |
| ndk-sys | 0.6.0+11769913 | MIT OR Apache-2.0 | 7 |
| ndk | 0.9.0 | MIT OR Apache-2.0 | 31 |
| nix | 0.32.0 | MIT | 4 |
| nom | 7.1.3 | MIT | 2 |
| nom | 8.0.0 | MIT | 1 |
| nonmax | 0.5.5 | MIT OR Apache-2.0 | 0 |
| notify-types | 2.3.1 | MIT OR Apache-2.0 | 1 |
| num-bigint | 0.5.1 | MIT OR Apache-2.0 | 3 |
| num-conv | 0.2.2 | MIT OR Apache-2.0 | 0 |
| num-integer | 0.1.47 | MIT OR Apache-2.0 | 2 |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | 1 |
| num_enum | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | 21 |
| num_enum_derive | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | 19 |
| objc-sys | 0.3.5 | MIT | 0 |
| objc2-app-kit | 0.2.2 | MIT | 12 |
| objc2-cloud-kit | 0.2.2 | MIT | 10 |
| objc2-cloud-kit | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| objc2-contacts | 0.2.2 | MIT | 8 |
| objc2-core-audio-types | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 3 |
| objc2-core-audio | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| objc2-core-data | 0.2.2 | MIT | 8 |
| objc2-core-data | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| objc2-core-image | 0.2.2 | MIT | 9 |
| objc2-core-image | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| objc2-core-location | 0.2.2 | MIT | 9 |
| objc2-core-services | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 7 |
| objc2-core-text | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 11 |
| objc2-core-video | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 11 |
| objc2-encode | 4.1.0 | MIT | 0 |
| objc2-foundation | 0.2.2 | MIT | 7 |
| objc2-io-surface | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 7 |
| objc2-link-presentation | 0.2.2 | MIT | 13 |
| objc2-metal | 0.2.2 | MIT | 8 |
| objc2-metal | 0.3.2 | Zlib OR Apache-2.0 OR MIT | 8 |
| objc2-quartz-core | 0.2.2 | MIT | 9 |
| objc2-symbols | 0.2.2 | MIT | 8 |
| objc2-ui-kit | 0.2.2 | MIT | 20 |
| objc2-uniform-type-identifiers | 0.2.2 | MIT | 8 |
| objc2-user-notifications | 0.2.2 | MIT | 10 |
| objc2 | 0.5.3 | MIT | 2 |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | 0 |
| once_cell_polyfill | 1.70.2 | MIT OR Apache-2.0 | 0 |
| openssl-probe | 0.2.2 | MIT OR Apache-2.0 | 0 |
| orbclient | 0.3.55 | MIT | 5 |
| ordered-channel | 1.2.0 | MIT OR Apache-2.0 | 2 |
| ordered-stream | 0.2.1 | MIT OR Apache-2.0 | 2 |
| os_pipe | 1.2.4 | MIT | 3 |
| outref | 0.5.2 | MIT | 0 |
| owned_ttf_parser | 0.25.3 | Apache-2.0 | 1 |
| oxc-browserslist | 5.0.2 | MIT | 32 |
| oxc_allocator | 0.155.0 | MIT | 16 |
| oxc_ast | 0.155.0 | MIT | 74 |
| oxc_ast_macros | 0.155.0 | MIT | 14 |
| oxc_ast_visit | 0.155.0 | MIT | 75 |
| oxc_compat | 0.155.0 | MIT | 66 |
| oxc_data_structures | 0.155.0 | MIT | 10 |
| oxc_diagnostics | 0.155.0 | MIT | 66 |
| oxc_ecmascript | 0.155.0 | MIT | 79 |
| oxc_estree | 0.155.0 | MIT | 0 |
| oxc_index | 5.0.1 | MIT | 8 |
| oxc_parser | 0.155.0 | MIT | 81 |
| oxc_regular_expression | 0.155.0 | MIT | 69 |
| oxc_semantic | 0.155.0 | MIT | 84 |
| oxc_span | 0.155.0 | MIT | 35 |
| oxc_str | 0.155.0 | MIT | 26 |
| oxc_syntax | 0.155.0 | MIT | 42 |
| oxc_transformer | 0.155.0 | MIT | 114 |
| oxc_transformer_plugins | 0.155.0 | MIT | 117 |
| oxc_traverse | 0.155.0 | MIT | 85 |
| parcel_selectors | 0.28.3 | MPL-2.0 | 30 |
| parking | 2.2.1 | Apache-2.0 OR MIT | 0 |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | 16 |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | 13 |
| parlance | 0.1.2 | Apache-2.0 OR MIT | 0 |
| parley_data | 0.14.0 | Apache-2.0 OR MIT | 28 |
| parley_emoji | 0.14.0 | MIT | 0 |
| parley_engine | 0.14.0 | Apache-2.0 OR MIT | 47 |
| pastey | 0.1.1 | MIT OR Apache-2.0 | 0 |
| pathdiff | 0.2.3 | MIT/Apache-2.0 | 0 |
| peniko | 0.6.1 | Apache-2.0 OR MIT | 18 |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | 0 |
| petgraph | 0.8.3 | MIT OR Apache-2.0 | 15 |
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
| pin-project-internal | 1.2.0 | Apache-2.0 OR MIT | 4 |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | 0 |
| pin-project | 1.2.0 | Apache-2.0 OR MIT | 5 |
| piper | 0.2.5 | MIT OR Apache-2.0 | 3 |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | 0 |
| plain | 0.2.3 | MIT/Apache-2.0 | 0 |
| polling | 3.12.0 | Apache-2.0 OR MIT | 14 |
| pollster | 0.4.0 | Apache-2.0/MIT | 0 |
| polycool | 0.4.0 | MIT OR Apache-2.0 | 1 |
| postcard | 1.2.0 | MIT OR Apache-2.0 | 12 |
| potential_utf | 0.1.6 | Unicode-3.0 | 16 |
| powerfmt | 0.2.1 | MIT OR Apache-2.0 | 0 |
| precomputed-hash | 0.1.1 | MIT | 0 |
| prettyplease | 0.2.37 | MIT OR Apache-2.0 | 4 |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | 17 |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | 1 |
| pxfm | 0.2.3 | BSD-3-Clause OR Apache-2.0 | 0 |
| quick-error | 2.0.1 | MIT/Apache-2.0 | 0 |
| quick-xml | 0.41.0 | MIT | 1 |
| quote | 1.0.47 | MIT OR Apache-2.0 | 2 |
| r-efi | 5.3.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | 0 |
| r-efi | 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | 0 |
| rand | 0.10.5 | MIT OR Apache-2.0 | 24 |
| rand | 0.8.8 | MIT OR Apache-2.0 | 1 |
| rand_core | 0.10.1 | MIT OR Apache-2.0 | 0 |
| rand_core | 0.6.4 | MIT OR Apache-2.0 | 0 |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib | 0 |
| rayon-core | 1.13.0 | MIT OR Apache-2.0 | 3 |
| rayon | 1.12.0 | MIT OR Apache-2.0 | 5 |
| read-fonts | 0.47.0 | MIT OR Apache-2.0 | 19 |
| redox_syscall | 0.4.1 | MIT | 1 |
| redox_syscall | 0.5.18 | MIT | 1 |
| redox_syscall | 0.9.5 | MIT | 1 |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | 3 |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | 0 |
| regex | 1.13.2 | MIT OR Apache-2.0 | 4 |
| relative-path | 2.1.0 | MIT OR Apache-2.0 | 6 |
| ring | 0.17.14 | Apache-2.0 AND ISC | 39 |
| ropey | 1.6.1 | MIT | 9 |
| roxmltree | 0.21.3 | MIT OR Apache-2.0 | 1 |
| rquickjs-core | 0.15.0 | MIT | 55 |
| rquickjs-macro | 0.15.0 | MIT | 65 |
| rquickjs-sys | 0.15.0 | MIT | 47 |
| rustc-hash | 2.1.5 | Apache-2.0 OR MIT | 0 |
| rustc_version | 0.4.1 | MIT OR Apache-2.0 | 1 |
| rustix | 0.38.44 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 16 |
| rustix | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 8 |
| rustls-pki-types | 1.16.0 | MIT OR Apache-2.0 | 1 |
| rustls-platform-verifier-android | 0.2.0 | MIT OR Apache-2.0 | 0 |
| rustls-platform-verifier | 0.7.1 | MIT OR Apache-2.0 | 77 |
| rustls-webpki | 0.103.17 | ISC | 47 |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | 0 |
| same-file | 1.0.6 | Unlicense/MIT | 3 |
| schannel | 0.1.31 | MIT | 0 |
| scoped-tls | 1.0.1 | MIT/Apache-2.0 | 0 |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | 0 |
| sctk-adwaita | 0.10.1 | MIT | 93 |
| security-framework-sys | 2.17.0 | MIT OR Apache-2.0 | 2 |
| security-framework | 3.7.0 | MIT OR Apache-2.0 | 5 |
| self_cell | 1.3.0 | Apache-2.0 OR GPL-2.0-only | 0 |
| semver | 1.0.28 | MIT OR Apache-2.0 | 0 |
| seq-macro | 0.3.6 | MIT OR Apache-2.0 | 0 |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | 5 |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | 4 |
| serde_repr | 0.1.21 | MIT OR Apache-2.0 | 4 |
| sha1 | 0.11.0 | MIT OR Apache-2.0 | 9 |
| shlex | 1.3.0 | MIT OR Apache-2.0 | 0 |
| shlex | 2.0.1 | MIT OR Apache-2.0 | 0 |
| signal-hook-registry | 1.4.9 | MIT OR Apache-2.0 | 4 |
| simd-adler32 | 0.3.10 | MIT | 0 |
| simd_cesu8 | 1.2.1 | Apache-2.0 OR MIT | 1 |
| simdutf8 | 0.1.5 | MIT OR Apache-2.0 | 0 |
| simplecss | 0.2.2 | Apache-2.0 OR MIT | 1 |
| siphasher | 1.0.5 | MIT OR Apache-2.0 | 0 |
| slab | 0.4.12 | MIT | 0 |
| smallvec | 1.16.7 | MIT OR Apache-2.0 | 7 |
| smawk | 0.3.3 | MIT | 0 |
| smithay-client-toolkit | 0.19.2 | MIT | 80 |
| smol_str | 0.2.2 | MIT OR Apache-2.0 | 7 |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | 0 |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | 0 |
| str_indices | 0.4.4 | MIT OR Apache-2.0 | 0 |
| strict-num | 0.1.1 | MIT | 1 |
| strsim | 0.11.1 | MIT | 0 |
| subtle | 2.6.1 | BSD-3-Clause | 0 |
| svgtypes | 0.16.2 | Apache-2.0 OR MIT | 15 |
| syn | 1.0.109 | MIT OR Apache-2.0 | 3 |
| syn | 2.0.119 | MIT OR Apache-2.0 | 3 |
| syn | 3.0.10 | MIT OR Apache-2.0 | 3 |
| synstructure | 0.14.0 | MIT | 4 |
| tauri-winrt-notification | 0.8.1 | MIT OR Apache-2.0 | 19 |
| textwrap | 0.16.4 | MIT | 33 |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 | 4 |
| thiserror-impl | 2.0.24 | MIT OR Apache-2.0 | 4 |
| thiserror | 1.0.69 | MIT OR Apache-2.0 | 5 |
| thiserror | 2.0.24 | MIT OR Apache-2.0 | 5 |
| thread_local | 1.1.10 | MIT OR Apache-2.0 | 1 |
| time-core | 0.1.9 | MIT OR Apache-2.0 | 0 |
| time | 0.3.55 | MIT OR Apache-2.0 | 10 |
| tiny-skia-path | 0.11.4 | BSD-3-Clause | 9 |
| tiny-skia-path | 0.12.0 | BSD-3-Clause | 9 |
| tiny-skia | 0.11.4 | BSD-3-Clause | 13 |
| tiny-xlib | 0.2.5 | MIT OR Apache-2.0 OR Zlib | 15 |
| tinystr | 0.8.5 | Unicode-3.0 | 16 |
| tokio | 1.55.0 | MIT | 1 |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | 6 |
| toml_edit | 0.25.22+spec-1.1.0 | MIT OR Apache-2.0 | 16 |
| toml_parser | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 | 2 |
| tracing-attributes | 0.1.32 | MIT | 4 |
| tracing-core | 0.1.37 | MIT | 0 |
| tracing | 0.1.45 | MIT | 7 |
| tree_magic_mini | 3.2.2 | MIT | 18 |
| typenum | 1.20.1 | MIT OR Apache-2.0 | 0 |
| uds_windows | 1.2.1 | MIT | 35 |
| unicode-id-start | 1.5.0 | (MIT OR Apache-2.0) AND Unicode-3.0 | 0 |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | 0 |
| unicode-width | 0.2.3 | MIT OR Apache-2.0 | 0 |
| untrusted | 0.9.0 | ISC | 0 |
| ureq-proto | 0.7.2 | MIT OR Apache-2.0 | 6 |
| utf8-zero | 0.8.1 | MIT OR Apache-2.0 | 0 |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT | 1 |
| utf8parse | 0.2.2 | Apache-2.0 OR MIT | 0 |
| utf_types | 1.0.0 | Apache-2.0 OR MIT | 0 |
| uuid | 1.30.0 | Apache-2.0 OR MIT | 24 |
| vello_common | 0.5.0 | Apache-2.0 OR MIT | 37 |
| version_check | 0.9.5 | MIT/Apache-2.0 | 0 |
| vsimd | 0.8.0 | MIT | 0 |
| walkdir | 2.5.1 | Unlicense/MIT | 4 |
| wasi | 0.11.1+wasi-snapshot-preview1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 0 |
| wasip2 | 1.0.4+wasi-0.2.12 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 1 |
| wasm-bindgen-futures | 0.4.80 | MIT OR Apache-2.0 | 19 |
| wasm-bindgen-macro-support | 0.2.130 | MIT OR Apache-2.0 | 6 |
| wasm-bindgen-macro | 0.2.130 | MIT OR Apache-2.0 | 7 |
| wasm-bindgen-shared | 0.2.130 | MIT OR Apache-2.0 | 1 |
| wasm-bindgen | 0.2.130 | MIT OR Apache-2.0 | 10 |
| wayland-backend | 0.3.17 | MIT | 46 |
| wayland-client | 0.31.15 | MIT | 50 |
| wayland-csd-frame | 0.3.0 | MIT | 48 |
| wayland-cursor | 0.31.14 | MIT | 52 |
| wayland-protocols-plasma | 0.3.12 | MIT | 52 |
| wayland-protocols-wlr | 0.3.12 | MIT | 52 |
| wayland-protocols | 0.32.13 | MIT | 51 |
| wayland-scanner | 0.31.11 | MIT | 5 |
| wayland-sys | 0.31.11 | MIT | 7 |
| web-sys | 0.3.107 | MIT OR Apache-2.0 | 18 |
| web-time | 1.1.0 | MIT OR Apache-2.0 | 18 |
| webpki-root-certs | 1.0.12 | CDLA-Permissive-2.0 | 2 |
| webpki-roots | 0.26.11 | CDLA-Permissive-2.0 | 3 |
| weezl | 0.1.12 | MIT OR Apache-2.0 | 0 |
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
| windows-sys | 0.52.0 | MIT OR Apache-2.0 | 9 |
| windows-sys | 0.59.0 | MIT OR Apache-2.0 | 9 |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | 8 |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 | 1 |
| windows-version | 0.1.7 | MIT OR Apache-2.0 | 1 |
| windows_aarch64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | 0 |
| windows_aarch64_msvc | 0.52.6 | MIT OR Apache-2.0 | 0 |
| windows_i686_gnu | 0.52.6 | MIT OR Apache-2.0 | 0 |
| windows_i686_gnullvm | 0.52.6 | MIT OR Apache-2.0 | 0 |
| windows_i686_msvc | 0.52.6 | MIT OR Apache-2.0 | 0 |
| windows_x86_64_gnu | 0.52.6 | MIT OR Apache-2.0 | 0 |
| windows_x86_64_gnullvm | 0.52.6 | MIT OR Apache-2.0 | 0 |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | 0 |
| winnow | 1.0.5 | MIT | 1 |
| wit-bindgen | 0.57.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | 0 |
| wl-clipboard-rs | 0.9.5 | MIT OR Apache-2.0 | 67 |
| writeable | 0.6.4 | Unicode-3.0 | 0 |
| x11-dl | 2.21.0 | MIT | 3 |
| x11rb-protocol | 0.13.2 | MIT OR Apache-2.0 | 0 |
| x11rb | 0.13.2 | MIT OR Apache-2.0 | 15 |
| xcursor | 0.3.12 | MIT | 0 |
| xkbcommon-dl | 0.4.2 | MIT | 8 |
| xkeysym | 0.2.1 | MIT OR Apache-2.0 OR Zlib | 0 |
| xxhash-rust | 0.8.21 | BSL-1.0 | 0 |
| yeslogic-fontconfig-sys | 6.0.2 | MIT | 6 |
| yoke-derive | 0.8.4 | Unicode-3.0 | 5 |
| yoke | 0.8.4 | Unicode-3.0 | 9 |
| zbus-lockstep-macros | 0.5.2 | MIT | 29 |
| zbus-lockstep | 0.5.2 | MIT | 28 |
| zbus | 6.8.0 | MIT | 53 |
| zbus_macros | 5.19.0 | MIT | 27 |
| zbus_macros | 6.8.0 | MIT | 10 |
| zbus_names | 4.3.5 | MIT | 26 |
| zbus_utils | 6.2.0 | MIT | 9 |
| zbus_xml | 5.2.1 | MIT | 27 |
| zcheapstr | 1.4.0 | MIT | 7 |
| zerocopy-derive | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | 4 |
| zerocopy | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | 5 |
| zerofrom-derive | 0.1.8 | Unicode-3.0 | 5 |
| zerofrom | 0.1.8 | Unicode-3.0 | 6 |
| zeroize | 1.9.2 | Apache-2.0 OR MIT | 0 |
| zerotrie | 0.2.5 | Unicode-3.0 | 16 |
| zerovec-derive | 0.11.7 | Unicode-3.0 | 4 |
| zerovec | 0.11.9 | Unicode-3.0 | 14 |
| zlib-rs | 0.6.10 | Zlib | 0 |
| zmij | 1.0.23 | MIT | 0 |
| zocket | 0.2.1 | MIT | 3 |
| zruntime | 0.2.5 | MIT | 6 |
| zune-core | 0.5.6 | MIT OR Apache-2.0 OR Zlib | 0 |
| zune-jpeg | 0.5.19 | MIT OR Apache-2.0 OR Zlib | 1 |
| zvariant | 5.15.1 | MIT | 25 |
| zvariant_derive | 5.15.1 | MIT | 19 |
| zvariant_utils | 4.2.0 | MIT | 9 |

## TypeScript SDK

| 名前 | 版 | ライセンス | 区分 |
|---|---|---|---|
| @types/node | 22.20.8 | MIT | 開発用直接 |
| typescript | 5.9.3 | Apache-2.0 | 開発用直接 |
| undici-types | 6.21.0 | MIT | 開発用間接 |
