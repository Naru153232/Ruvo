//! WebAssembly としてだけビルドする、ブラウザとのつなぎ目。

mod app;
mod exports;
mod ffi;
mod js;
#[cfg(any(feature = "media", not(feature = "packaged")))]
mod media;
mod platform;
mod renderer;
