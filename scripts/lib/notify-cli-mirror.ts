/** npm の公開後、公開リポジトリに再確認を依頼する。パッケージや版は送信しない。 */
import { spawnSync } from "node:child_process";

const workflow = "repos/Naru153232/Ruvo-cli/actions/workflows/sync-npm.yml";

/** ローカルの GitHub CLI の認証を使う。npm の環境変数や設定は引き継がない。 */
function request(method: string, path: string, ...args: string[]): string | undefined {
	const { HOME, PATH, GH_CONFIG_DIR } = process.env;
	const result = spawnSync(
		"gh",
		["api", "--hostname", "github.com", "--method", method, path, ...args],
		{
			encoding: "utf8",
			env: { HOME, PATH, GH_CONFIG_DIR, GH_PROMPT_DISABLED: "1" },
			timeout: 15_000,
			stdio: ["ignore", "pipe", "ignore"],
		},
	);

	return result.status === 0 ? result.stdout.trim() : undefined;
}

/** 長期間の更新がなく自動停止した場合だけ再開する。手動で停止した場合は尊重する。 */
export function notifyCliMirror(dryRun: boolean, api = request): boolean {
	if (dryRun) {
		return true;
	}

	const state = api("GET", workflow, "--jq", ".state");

	if (state === "disabled_inactivity") {
		if (api("PUT", `${workflow}/enable`) === undefined) {
			return false;
		}
	} else if (state !== "active") {
		return false;
	}

	return api("POST", `${workflow}/dispatches`, "--raw-field", "ref=main") !== undefined;
}
