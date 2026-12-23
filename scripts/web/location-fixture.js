/**
 * 検査用の一時コピーにだけ配置する。実際の位置と権限に触れずに失敗と復旧を確認する。
 */
if (location.hostname !== "127.0.0.1") {
	throw Error("ローカルの検査用です");
}

let calls = 0;
const waiting = new Map();

/** テスト用の座標、拒否、手動中止待ち、時間切れ、別の座標を順番に返す。 */
function watchPosition(success, error, options) {
	if (
		options.maximumAge !== 0 || options.enableHighAccuracy !== false
		|| options.timeout !== 15000
	) {
		throw Error("位置情報の指定が変わっています");
	}

	if (waiting.size) {
		throw Error("前の測位が残っています");
	}

	const id = calls++;
	const step = id % 5;
	const timer = setTimeout(() => {
		if (step === 1 || step === 3) {
			return error({ code: step });
		}

		const coords = step === 0
			? { latitude: 12.346, longitude: -45.676, accuracy: 20 }
			: { latitude: -23.451, longitude: 67.894, accuracy: 190 };

		success({ coords, timestamp: 1234567 });
	}, step === 2 ? 20000 : 10);

	waiting.set(id, timer);
	return id;
}

/** 解除回数をタイトルで観察する。 */
function clearWatch(id) {
	if (!waiting.has(id)) {
		throw Error("監視番号が不正です");
	}

	clearTimeout(waiting.get(id));
	waiting.delete(id);
	document.title = "架空の座標テスト ｜ 解除 " + calls;
}

const fake = Object.freeze({ watchPosition, clearWatch });

Object.defineProperty(navigator, "geolocation", { value: fake });
Object.defineProperty(navigator, "permissions", {
	value: {
		/** 利用者の設定は調べない。 */
		async query() {
			return { state: "prompt" };
		},
	},
});

if (navigator.geolocation !== fake) {
	throw Error("位置情報の代役を使用できません");
}

document.title = "架空の座標テスト ｜ いまの座標";
await import("./main.js");
