//! ブラウザの計測結果を使って段落を配置する。
//!
//! 主な機能
//! - [`TextSystem`](velix_platform::TextSystem) の実装
//! - 行の分割、揃え、省略
//! - キャレットと選択範囲の計算
//!
//! 字形の選択と文字の並び替えは行わない。左から右へ書く文字を前提とし、
//! 右から左へ書く文字はブラウザが描くものの、キャレットの位置は正しくならない。

mod font_collection;
mod font_file;
mod lines;
mod measure;
mod query;
mod system;

pub use font_collection::split_collection;
pub use font_file::{FontFile, css_string};
pub use measure::{FontKey, FontMetrics, Measure};
pub use system::BrowserText;
