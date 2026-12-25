//! CLI の表示言語を決める。
//!
//! 主な機能
//! - `RUVO_LANG`、保存した選択、端末の言語の順に調べる。対応していない言語は英語にする
//! - 初回は、端末の言語に合わせるかを尋ねる
//! - `ruvo language` で、矢印キーを使って選び直せる

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};

use anyhow::{Context, Result};
use console::{Key, Term};

use crate::{cache, i18n, install};

/// 表示できる言語。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
	English,
	Japanese,
}

/// 利用者の選択。
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Choice {
	Auto,
	En,
	Ja,
}

impl Choice {
	/// 選択肢の表示順。
	const ALL: [Choice; 3] = [Choice::Auto, Choice::En, Choice::Ja];

	/// 保存するときの名前。
	fn code(self) -> &'static str {
		match self {
			Choice::Auto => "auto",
			Choice::En => "en",
			Choice::Ja => "ja",
		}
	}

	/// 画面に出す名前。言語の名前は、その言語で書く。
	fn label(self) -> String {
		match self {
			Choice::Auto => format!("{} ({})", i18n::tr("Device language"), name(device())),
			Choice::En => name(Language::English).to_owned(),
			Choice::Ja => name(Language::Japanese).to_owned(),
		}
	}
}

/// 言語の名前。
fn name(language: Language) -> &'static str {
	match language {
		Language::English => "English",
		Language::Japanese => "日本語",
	}
}

/// 調べた言語。0 はまだ調べていない。
static CURRENT: AtomicU8 = AtomicU8::new(0);

/// このプロセスで表示する言語。
pub fn current() -> Language {
	match CURRENT.load(Ordering::Relaxed) {
		1 => Language::English,
		2 => Language::Japanese,
		_ => {
			let language = resolve();

			remember(language);
			language
		}
	}
}

/// 表示する言語を切り替える。
fn remember(language: Language) {
	let value = match language {
		Language::English => 1,
		Language::Japanese => 2,
	};

	CURRENT.store(value, Ordering::Relaxed);
}

/// 指定、保存した選択、端末の言語の順に決める。
fn resolve() -> Language {
	if let Some(value) = variable("RUVO_LANG") {
		return parse(&value);
	}

	match saved() {
		Some(Choice::En) => Language::English,
		Some(Choice::Ja) => Language::Japanese,
		Some(Choice::Auto) | None => device(),
	}
}

/// 空でない環境変数。
fn variable(name: &str) -> Option<String> {
	std::env::var(name).ok().filter(|value| !value.is_empty())
}

/// `ja_JP.UTF-8` や `ja-JP` の形から言語を読む。
fn parse(value: &str) -> Language {
	let code = value.split(['_', '-', '.', '@']).next().unwrap_or_default();

	if code.eq_ignore_ascii_case("ja") {
		Language::Japanese
	} else {
		Language::English
	}
}

/// 端末の言語。`LC_ALL` と `LC_MESSAGES` の指定を、OS の設定より優先する。
fn device() -> Language {
	["LC_ALL", "LC_MESSAGES"]
		.into_iter()
		.find_map(variable)
		.or_else(system)
		.or_else(|| variable("LANG"))
		.map_or(Language::English, |value| parse(&value))
}

/// macOS の「言語と地域」で先頭にある言語。端末の `LANG` とは違うことがある。
#[cfg(target_os = "macos")]
fn system() -> Option<String> {
	let output = std::process::Command::new("defaults")
		.args(["read", "-g", "AppleLanguages"])
		.output()
		.ok()?;
	let text = String::from_utf8(output.stdout).ok()?;

	text.lines()
		.map(|line| line.trim().trim_matches([',', '"']))
		.find(|line| line.starts_with(|first: char| first.is_ascii_alphabetic()))
		.map(str::to_owned)
}

/// Windows の表示言語。
#[cfg(windows)]
fn system() -> Option<String> {
	#[link(name = "kernel32")]
	unsafe extern "system" {
		/// 利用者の表示言語の識別子を返す。
		fn GetUserDefaultUILanguage() -> u16;
	}

	/// 言語の識別子の下位 10 ビットで、日本語を表す値。
	const JAPANESE: u16 = 0x11;

	// SAFETY: 引数もポインターも受け取らない Win32 の関数で、どのスレッドからでも呼べる。
	let id = unsafe { GetUserDefaultUILanguage() };

	Some(if id & 0x3ff == JAPANESE { "ja" } else { "en" }.to_owned())
}

/// ほかの OS は、環境変数だけで決まる。
#[cfg(not(any(target_os = "macos", windows)))]
fn system() -> Option<String> {
	None
}

/// 選択を保存するファイル。
fn file(home: &Path) -> PathBuf {
	home.join("language")
}

/// 保存した選択。
fn saved() -> Option<Choice> {
	let text = std::fs::read_to_string(file(&cache::ruvo_home().ok()?)).ok()?;

	Choice::ALL
		.into_iter()
		.find(|choice| choice.code() == text.trim())
}

/// 選択を保存して、このプロセスの表示にも使う。
fn save(choice: Choice) -> Result<()> {
	let home = cache::ruvo_home()?;

	std::fs::create_dir_all(&home)
		.and_then(|()| std::fs::write(file(&home), choice.code()))
		.context("Cannot save the language setting")?;
	remember(match choice {
		Choice::Auto => device(),
		Choice::En => Language::English,
		Choice::Ja => Language::Japanese,
	});

	Ok(())
}

/// まだ選んでいない利用者に、端末の言語に合わせるかを尋ねる。
/// 対話できない端末、指定がある場合、確認を省く場合は何もしない。
pub fn ask_first() {
	if variable("RUVO_LANG").is_some() || saved().is_some() || !install::interactive() {
		return;
	}

	let language = device();
	let title = format!(
		"{} ({})",
		i18n::tr("Use your device's language for Ruvo?"),
		name(language)
	);
	let items = [i18n::tr("Yes"), i18n::tr("No, choose a language")];
	let result = match select(&title, &items, 0) {
		Ok(Some(0)) => save(Choice::Auto),
		Ok(Some(_)) => choose(),
		// 取り消した場合は保存せず、次回もう一度尋ねる。
		Ok(None) => Ok(()),
		Err(error) => Err(error),
	};

	if let Err(error) = result {
		eprintln!("Error: {error:#}");
	}
}

/// 矢印キーで言語を選んで保存する。
fn choose() -> Result<()> {
	let items = Choice::ALL.map(Choice::label);
	let selected = saved()
		.and_then(|saved| Choice::ALL.iter().position(|&choice| choice == saved))
		.unwrap_or(0);

	match select(&i18n::tr("Choose the display language"), &items, selected)? {
		Some(index) => set(Choice::ALL[index]),
		None => Ok(()),
	}
}

/// 保存して、結果をその言語で知らせる。
fn set(choice: Choice) -> Result<()> {
	save(choice)?;
	println!("Display language: {}", choice.label());

	Ok(())
}

/// `ruvo language` を実行する。
pub fn run(choice: Option<Choice>) -> Result<()> {
	match choice {
		Some(choice) => set(choice),
		None if install::interactive() => choose(),
		None => {
			println!("Display language: {}", name(current()));
			println!("Run ruvo language <auto|en|ja> to change it");

			Ok(())
		}
	}
}

/// 上下の矢印キー(または j、k)で 1 つ選ぶ。Esc、q、Ctrl+C は `None`。
fn select(title: &str, items: &[String], mut selected: usize) -> Result<Option<usize>> {
	let term = Term::stderr();

	term.write_line(title)?;
	term.hide_cursor()?;

	let result = loop {
		for (index, item) in items.iter().enumerate() {
			let mark = if index == selected { ">" } else { " " };

			term.write_line(&format!("{mark} {item}"))?;
		}

		// Ctrl+C をキーとして受け取り、カーソルを戻してから終わる。
		match term.read_key_raw() {
			Ok(Key::ArrowUp | Key::Char('k')) => {
				selected = (selected + items.len() - 1) % items.len();
			}
			Ok(Key::ArrowDown | Key::Char('j') | Key::Tab) => {
				selected = (selected + 1) % items.len();
			}
			Ok(Key::Enter) => break Ok(Some(selected)),
			Ok(Key::Escape | Key::Char('q') | Key::CtrlC) => break Ok(None),
			Ok(_) => {}
			Err(error) => break Err(error),
		}

		term.clear_last_lines(items.len())?;
	};

	term.show_cursor()?;

	Ok(result?)
}

#[cfg(test)]
mod tests {
	use super::*;

	/// 地域や文字コードの付いた指定も読み、対応していない言語は英語にする。
	#[test]
	fn parse_locale() {
		assert_eq!(parse("ja_JP.UTF-8"), Language::Japanese);
		assert_eq!(parse("ja-JP"), Language::Japanese);
		assert_eq!(parse("fr_FR.UTF-8"), Language::English);
		assert_eq!(parse("C"), Language::English);
	}
}
