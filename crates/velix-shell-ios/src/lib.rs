//! iOS / iPadOS 用ホストのうち、UIKit に依存しない部分。
//!
//! 主な機能
//! - 開発サーバーの接続情報の検証と、WebSocket 接続
//! - 指と pointerId の対応、キーボードに隠れる高さの計算
//!
//! ここに置いたものは、iOS 以外の環境でもビルドとテストができる。

pub mod config;
pub mod dev_link;
pub mod keys;
pub mod pointers;
pub mod viewport;
