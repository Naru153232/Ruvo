//! 開発用の静的ファイル配信。127.0.0.1 だけで待ち受ける。

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};

/// 要求の行とヘッダーの上限。
const MAX_REQUEST: u64 = 8 * 1024;

/// `root` の配信を別スレッドで始める。
pub fn serve(root: PathBuf, port: u16) -> Result<SocketAddr> {
	let listener = TcpListener::bind(("127.0.0.1", port))
		.with_context(|| format!("ポート {port} を開けません"))?;
	let address = listener.local_addr()?;
	thread::spawn(move || {
		for stream in listener.incoming().flatten() {
			let root = root.clone();
			thread::spawn(move || respond(stream, &root, address.port()));
		}
	});
	Ok(address)
}

/// 1つの要求に答えて閉じる。
fn respond(stream: TcpStream, root: &Path, port: u16) -> Option<()> {
	stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
	let mut reader = BufReader::new(&stream).take(MAX_REQUEST);
	let mut request = String::new();
	reader.read_line(&mut request).ok()?;
	let mut host_ok = false;
	loop {
		let mut line = String::new();
		if reader.read_line(&mut line).ok()? == 0 || line.trim().is_empty() {
			break;
		}
		if let Some((name, value)) = line.split_once(':')
			&& name.eq_ignore_ascii_case("host")
		{
			// 別の名前を 127.0.0.1 に向ける攻撃（DNS rebinding）を断る。
			let value = value.trim();
			host_ok = value == format!("127.0.0.1:{port}") || value == format!("localhost:{port}");
		}
	}
	let mut parts = request.split_whitespace();
	let (method, target) = (parts.next()?, parts.next()?);
	let file = (host_ok && matches!(method, "GET" | "HEAD"))
		.then(|| resolve(root, target))
		.flatten();
	let body = file.as_ref().and_then(|path| fs::read(path).ok());
	let (status, kind, body) = match (&file, body) {
		(Some(path), Some(body)) => ("200 OK", content_type(path), body),
		_ => ("404 Not Found", "text/plain", b"not found".to_vec()),
	};
	let mut out = &stream;
	write!(
		out,
		"HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n",
		body.len()
	)
	.ok()?;
	if method != "HEAD" {
		out.write_all(&body).ok()?;
	}
	Some(())
}

/// 要求のパスを `root` の中のファイルにする。外に出るパスは None。
fn resolve(root: &Path, target: &str) -> Option<PathBuf> {
	let path = target.split(['?', '#']).next()?.strip_prefix('/')?;
	let path = Path::new(if path.is_empty() { "index.html" } else { path });
	path.components()
		.all(|c| matches!(c, Component::Normal(_)))
		.then(|| root.join(path))
}

/// 拡張子から決める。wasm はこの値でないとブラウザが読み込めない。
fn content_type(path: &Path) -> &'static str {
	match path.extension().and_then(|e| e.to_str()) {
		Some("html") => "text/html; charset=utf-8",
		Some("js" | "mjs") => "text/javascript; charset=utf-8",
		Some("css") => "text/css; charset=utf-8",
		Some("wasm") => "application/wasm",
		Some("json") => "application/json",
		_ => "application/octet-stream",
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// ディレクトリの外は読めない。
	#[test]
	fn rejects_paths_outside_root() {
		let root = Path::new("/r");
		assert_eq!(resolve(root, "/"), Some(root.join("index.html")));
		assert_eq!(resolve(root, "/a/b.js?v=1"), Some(root.join("a/b.js")));
		for bad in ["/../secret", "//etc/passwd", "a.js"] {
			assert_eq!(resolve(root, bad), None, "{bad}");
		}
	}
}
