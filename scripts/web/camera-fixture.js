/**
 * 「旅の一枚」の検査用コピーで、ファイル選択だけを合成画像に置き換える。
 * 配布物には組み込まない。ブラウザのデコード、縮小、URL と描画はそのまま使用する。
 */
if (location.hostname !== "127.0.0.1") {
	throw Error("ローカルの検査用です");
}

let calls = 0;

/** 左右または上下で色が異なる PNG と JPEG を Canvas から作る。 */
async function createSample(portrait) {
	const canvas = document.createElement("canvas");
	const width = canvas.width = portrait ? 400 : 800;
	const height = canvas.height = portrait ? 800 : 400;
	const ctx = canvas.getContext("2d");

	ctx.fillStyle = "#9335e2";
	ctx.fillRect(0, 0, width, height);
	ctx.fillStyle = "#14e457";
	ctx.fillRect(portrait ? 0 : 400, portrait ? 400 : 0, 400, 400);

	const type = portrait ? "image/jpeg" : "image/png";
	const data = await new Promise((resolve) => canvas.toBlob(resolve, type));

	if (!data) {
		throw Error("テスト画像の生成に失敗しました");
	}

	return new File([data], "sample." + (portrait ? "jpg" : "png"), { type });
}

/** 実際のファイル選択、カメラや他のアプリを呼び出さない。 */
function sendSample() {
	if (
		this.type !== "file" || this.accept !== "image/jpeg,image/png"
		|| this.getAttribute("capture") !== "environment"
	) {
		throw Error("画像選択の種類を確認してください");
	}

	const sample = answers[calls++ % answers.length];

	if (sample) {
		const data = new DataTransfer();

		data.items.add(sample);
		this.files = data.files;
		this.dispatchEvent(new Event("change"));
	} else {
		this.dispatchEvent(new Event("cancel"));
	}
}

const answers = [
	await createSample(false),
	null,
	new File(["not a jpeg"], "bad.jpg", { type: "image/jpeg" }),
	await createSample(true),
];

Object.defineProperty(HTMLInputElement.prototype, "showPicker", { value: sendSample });
document.title = "合成画像テスト ｜ 旅の一枚";
await import("./main.js");
