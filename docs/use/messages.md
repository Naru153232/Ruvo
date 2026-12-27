# Ruvo が出すメッセージの言語

アプリの実行中に Ruvo が出すエラーや状態の文は、端末の言語が日本語なら日本語、ほかは英語になる。設定は要らない。
アプリの画面の文言は `ruvo/i18n` で切り替える（`docs/use/i18n.md`）。

## Ruvo に文を足すとき

| 場所 | 書き方 |
|---|---|
| Rust | `crates/ruvo-protocol/src/message.rs` の表に ID、英語、日本語を足し、`msg!("id", 値)` で引く |
| エンジンの共通 JS | 同じ表に `js.` で始まる ID を足し、`__ruvoMessage("js.id", 値)` で引く |
| TS の SDK | `packages/ruvo/src/i18n/messages.ts` の表に足し、`message("id", 値)` で引く |
| Java、Swift、Web の JS | その場で日本語と英語を選ぶ |

CLI の表示は別の仕組みで、英語の原文を `crates/ruvo-cli/locales/` の訳と照合する。
