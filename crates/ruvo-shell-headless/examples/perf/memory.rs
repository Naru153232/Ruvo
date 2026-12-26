//! ヘッドレスアプリの更新中と、作り直した直後の常駐量を調べる。

use super::{CHURN, Result, compile, mount, press};
use std::time::Instant;

/// macOS の ps は現在の常駐量を KiB で返す。取得できなければ JSON の null とする。
#[cfg(target_os = "macos")]
fn rss_kib() -> Option<u64> {
	let output = std::process::Command::new("/bin/ps")
		.args(["-o", "rss=", "-p", &std::process::id().to_string()])
		.output()
		.ok()?;

	if !output.status.success() {
		return None;
	}

	std::str::from_utf8(&output.stdout)
		.ok()?
		.trim()
		.parse()
		.ok()
}

/// procfs がない環境や、常駐量が記録されていない環境では欠測とする。
#[cfg(not(target_os = "macos"))]
fn rss_kib() -> Option<u64> {
	let status = std::fs::read_to_string("/proc/self/status").ok()?;
	let line = status.lines().find(|line| line.starts_with("VmRSS:"))?;

	line.split_whitespace().nth(1)?.parse().ok()
}

/// 比較する一覧。同じ一万行を通常の View と VirtualList で表示する。
fn list(mode: &str) -> Result<String> {
	let body = match mode {
		"plain" => {
			r#"<View className="list">{items.map((s,i)=>
			<Text className="row" key={i}>{s}</Text>)}</View>"#
		}
		"virtual" => {
			r#"<VirtualList data={items} height={800} itemSize={40}
			overscan={4} renderItem={(s)=><Text className="row">{s}</Text>}/>"#
		}
		_ => return Err("一覧の指定は plain か virtual です".into()),
	};

	Ok(format!(
		r#"
		import {{View, Text, VirtualList}} from "ruvo";
		import "./App.css";
		export default function App(){{
			const items = Array.from({{length:10000}}, (_,i) => "項目 "+i);
			return {body};
		}}
	"#
	))
}

/// 最初の描画まで進め、破棄が終わってから次を作る前に同じプロセスの RSS を読む。
pub(super) fn remount(mode: &str, total: usize) -> Result<()> {
	let css = ".list{height:800px;overflow:auto}.row{height:40px;flex-shrink:0}";
	let update = compile(&list(mode)?, css)?;
	let every = (total / 10).max(1);

	for index in 1..=total {
		let mut app = mount(&update)?;

		if index == 1 {
			super::find(&mut app, "項目 0")?;
		}

		drop(app);

		if index == 1 || index % every == 0 || index == total {
			println!(
				"{}",
				serde_json::json!({
					"at": index, "list": mode, "afterDropKiB": rss_kib()
				})
			);
		}
	}

	Ok(())
}

/// 文字が変わる画面を `total` 回描き、10分の1ごとの常駐量を出す。
/// メモリ不足の通知は送らない。通常の利用でキャッシュが際限なく増えないかを見るため。
pub(super) fn soak(total: usize) -> Result<()> {
	let mut app = mount(&compile(CHURN, ".page{padding:8px;gap:4px}")?)?;
	let every = (total / 10).max(1);
	let start = Instant::now();

	println!("{}", serde_json::json!({"at": 0, "rssKiB": rss_kib()}));

	for index in 1..=total {
		press(&mut app, "増やす")?;

		if index % every == 0 || index == total {
			println!(
				"{}",
				serde_json::json!({
					"at": index, "rssKiB": rss_kib(), "seconds": start.elapsed().as_secs_f64(),
				})
			);
		}
	}

	Ok(())
}

#[cfg(test)]
mod tests {
	use super::*;

	/// 両方の画面で最初の行が見え、取得できた常駐量は正の値になる。
	#[test]
	fn remounts_both_lists() {
		assert!(rss_kib().is_none_or(|size| size > 0));
		assert!(list("unknown").is_err());
		remount("plain", 1).unwrap();
		remount("virtual", 1).unwrap();
	}
}
