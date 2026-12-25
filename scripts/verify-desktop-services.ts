// Windows と Linux の通信、ファイル選択、通知を確かめる。画面の操作は手で行う。

import { execFileSync } from "node:child_process";

for (const feature of ["network", "picker", "notifications"]) {
	execFileSync("cargo", ["build", "-p", "ruvo-desktop", "--features", feature], {
		stdio: "inherit",
	});
}

const host = process.platform === "win32" ? "ruvo-shell-windows" : "ruvo-shell-linux";

execFileSync("cargo", ["build", "-p", host], { stdio: "inherit" });
console.log("desktop services: ok");
