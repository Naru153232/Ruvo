/**
 * 外部に接続せずに画面を試すための代役。実際のアプリでは Network と SecureStorage に置き換える。
 * 共通の API キーはサーバーだけが持つ値なので、アプリに入るこのファイルには出てこない。
 */
import { createNetworkMock } from "ruvo/network-mock";
import { createSecretMock } from "ruvo/secret-mock";

const tokens = new Set<string>();
let issued = 0;

/** 架空の利用者と確認コード。画面の案内にも同じ値を表示する。 */
export const demoCode = "0000";

export const secrets = createSecretMock();

/** 決まった三つの操作だけに答える。 */
export const network = createNetworkMock(({ url, headers, body }) => {
	const path = url.slice("https://api.example.com".length);
	const token = (headers.authorization ?? "").slice("Bearer ".length);
	const data = JSON.parse(body ?? "{}") as Record<string, string>;

	if (path === "/sessions") {
		if (data.code !== demoCode) {
			return { status: 401 };
		}

		issued++;
		tokens.add("demo-" + issued);
		return { body: JSON.stringify({ token: "demo-" + issued }) };
	}

	if (!tokens.has(token)) {
		return { status: 401 };
	}

	if (path === "/sessions/revoke") {
		tokens.delete(token);
		return { status: 204 };
	}

	return { body: JSON.stringify({ summary: data.text.length + " 文字の文章です" }) };
});
