//! 耐久試験とヘッドレス計測で使う現在のプロセス常駐量。取得できないときは欠測とする。

/// macOS など procfs を使わない Unix では ps の RSS 列を KiB 単位で読む。
#[cfg(all(unix, not(any(target_os = "linux", target_os = "android"))))]
pub fn rss_kib() -> Option<u64> {
	let output = std::process::Command::new("ps")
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

/// Linux と Android では procfs を読む。対応しない OS では欠測とする。
#[cfg(any(not(unix), target_os = "linux", target_os = "android"))]
pub fn rss_kib() -> Option<u64> {
	let status = std::fs::read_to_string("/proc/self/status").ok()?;
	let line = status.lines().find(|line| line.starts_with("VmRSS:"))?;

	line.split_whitespace().nth(1)?.parse().ok()
}
