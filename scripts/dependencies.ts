/**
 * Rust と SDK のロックファイルからバージョンとライセンスの一覧を作る。
 * OS 固有の依存と開発用の依存を含める。プロジェクト外の絶対パスは書き出さない。
 */
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { join } from "node:path";

/** cargo metadata のうち、一覧の作成に使う項目。 */
type CargoPackage = { id: string; name: string; version: string; license: string | null };
/** 解決済みの依存グラフと、ワークスペースの構成。 */
type CargoMetadata = {
	resolve: { nodes: { id: string; deps: { pkg: string }[] }[] };
	workspace_members: string[];
	packages: CargoPackage[];
};
/** npm のロックファイルに記録されたパッケージ。 */
type NpmPackage = {
	version?: string;
	license?: string;
	dev?: boolean;
	devDependencies?: Record<string, string>;
	dependencies?: Record<string, string>;
};

const root = fileURLToPath(new URL("../", import.meta.url));
const destination = join(root, "docs/dependencies.md");
const cargo: CargoMetadata = JSON.parse(execFileSync("cargo", [
	"metadata", "--locked", "--all-features", "--format-version", "1",
], { cwd: root, encoding: "utf8", maxBuffer: 32 * 1024 * 1024 }));
const graph = new Map(cargo.resolve.nodes.map(({ id, deps }) => [id, deps.map(dep => dep.pkg)]));
const local = new Set(cargo.workspace_members);
const direct = new Set(cargo.workspace_members.flatMap(id => graph.get(id)!));
const external = cargo.packages.filter(pkg => !local.has(pkg.id));
const npmLock = readFileSync(join(root, "packages/velix/package-lock.json"), "utf8");
const npm: { packages: Record<string, NpmPackage> } = JSON.parse(npmLock);
const sdk = npm.packages[""];
const modules = Object.entries(npm.packages).filter(([path]) => path !== "");

/** 同じパッケージと版は何経路で到達しても一つとする。 */
function countChildren(id: string): number {
	const visited = new Set([id]);

	for (const from of visited) {
		for (const to of graph.get(from)!) {
			if (!local.has(to)) {
				visited.add(to);
			}
		}
	}

	return visited.size - 1;
}

/** 実行環境のロケールに依存しない順序に固定する。 */
function compare(a: CargoPackage, b: CargoPackage): number {
	const left = a.name + "@" + a.version;
	const right = b.name + "@" + b.version;

	return left === right ? 0 : left < right ? -1 : 1;
}

/** ライセンスのない新しい依存は自動で見落とさず、調査を促す。 */
function license(pkg: { license?: string | null; name?: string }): string {
	if (!pkg.license) {
		throw new Error("ライセンス欄の確認が必要です " + pkg.name);
	}

	return pkg.license.replaceAll("|", "\\|");
}

const rows = [
	"# 依存パッケージ一覧",
	"",
	"[採用理由とコスト](../DEPENDENCIES.md) ・ [生成スクリプト](../scripts/dependencies.ts)",
	"",
	"Cargo の全機能、開発・テスト用、別の OS 用を含む一覧です。個々の成果物に含むものは異なります。",
	"「下位」はそのパッケージから直接または間接的に参照する外部パッケージの数です。",
	"同一の名前と版を重複して数えず、別の版は別々に扱います。ライセンスは各パッケージの宣言です。",
	"",
];

for (const kind of [true, false]) {
	const group = external.filter(pkg => direct.has(pkg.id) === kind).sort(compare);

	rows.push(
		"## Rust の" + (kind ? "直接" : "間接") + "依存 " + group.length + " 件",
		"",
		"| 名前 | 版 | ライセンス | 下位 |",
		"|---|---|---|---:|",
	);

	for (const pkg of group) {
		const row = ["", pkg.name, pkg.version, license(pkg), countChildren(pkg.id), ""];

		rows.push(row.join(" | ").trim());
	}

	rows.push("");
}

rows.push("## TypeScript SDK", "", "| 名前 | 版 | ライセンス | 区分 |", "|---|---|---|---|");

for (const [path, pkg] of modules) {
	const name = path.slice("node_modules/".length);
	const kind = sdk.devDependencies?.[name] || sdk.dependencies?.[name] ? "直接" : "間接";

	const scope = (pkg.dev ? "開発用" : "実行時") + kind;
	const row = ["", name, pkg.version, license(pkg), scope, ""];

	rows.push(row.join(" | ").trim());
}

const contents = rows.join("\n") + "\n";

if (process.argv.includes("--check")) {
	if (contents !== readFileSync(destination, "utf8")) {
		throw new Error(
			"依存パッケージ一覧を node --experimental-strip-types scripts/dependencies.ts で更新してください",
		);
	}
} else {
	writeFileSync(destination, contents);
}

console.log("依存パッケージを照合しました。Cargo " + external.length + " 件、npm " + modules.length + " 件");
