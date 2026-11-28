//! `suikou review` の実装。
//!
//! ビルド済みの文書を配信しながら `<script>` を挿入し、コメントを受けて
//! 原文の位置へ解決し、`.suikou/review/` の TOML へ残す。
//!
//! 位置の解決は原文とコメントを受け取る純関数であり、サーバーを起動せずに
//! 単体でテストできる。設計は
//! `docs/superpowers/specs/2026-11-28-review-harness-design.md` にある。

// サーバーを組み立てるまでの間、部品はテストからのみ呼ばれる。
// `run` が各部品を使う時点でこの許可を外す。
#![allow(dead_code)]

pub mod http;
pub mod resolve;
pub mod store;
