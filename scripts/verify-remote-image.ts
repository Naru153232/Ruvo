// Image の https 画像（取得、キャッシュ、ホストの接続）の Rust と Java の形を確かめる。

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

const read = (path: string): string => readFileSync(path, "utf8");

/** `text` に `part` がなければ失敗する。 */
function expect(path: string, part: string): void {
	if (!read(path).includes(part)) {
		throw new Error(`${path}: ${part} がありません`);
	}
}

expect("crates/velix-engine/src/assets.rs", "load_remote_image");
expect("crates/velix-services-apple/src/network.rs", "ServiceReply::image");
expect("crates/velix-shell-android/services/NetworkRequests.java", "VelixView.Service.IMAGE");
execFileSync("cargo", ["test", "-p", "velix-engine", "-p", "velix-platform"], { stdio: "inherit" });
console.log("remote image: ok");
