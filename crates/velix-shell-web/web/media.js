/**
 * 音声の再生。Engine の指示をブラウザの音声要素に渡し、変化を知らせる。
 *
 * 番号の意味は velix-platform の media.rs と一致させること。
 */

/** @typedef {import("./wasm-host.js").WasmHost} WasmHost */
/** @typedef {import("./wasm-host.js").ImportTable} ImportTable */

const READY = 0;
const PLAYING = 1;
const PAUSED = 2;
const TIME = 3;
const ENDED = 4;
const BLOCKED = 5;
const FAILED = 6;

/** 失敗の種類。 */
const UNREADABLE = 0;
const CORRUPT = 1;

/**
 * 拡張子に対応する種類。ブラウザは中身からも見分けるが、要素によっては種類がないと断る。
 *
 * @type {Record<string, string>}
 */
const TYPES = {
	aac: "audio/aac",
	m4a: "audio/mp4",
	mp3: "audio/mpeg",
	mp4: "video/mp4",
	wav: "audio/wav",
};

/**
 * @typedef {object} Item 開いている再生
 * @property {HTMLMediaElement} element ブラウザの要素
 * @property {string} blob 一時的な URL。https の URL を直接読むなら空文字列
 */

/** Engine が付けた番号で再生を持つ。 */
class Media {
	/**
	 * 通知先を決める。
	 *
	 * @param {(id: number, kind: number, value?: number) => void} send 変化の通知
	 */
	constructor(send) {
		this.send = send;
		/** @type {Map<number, Item>} */
		this.items = new Map();
	}

	/**
	 * 読み込みを始める。
	 *
	 * @param {number} id 番号
	 * @param {string} url 読み込む場所
	 * @param {string} [blob] 閉じるときに無効にする URL
	 */
	open(id, url, blob = "") {
		const element = new Audio();
		/** @type {(name: string, handler: () => void) => void} */
		const listen = (name, handler) => {
			element.addEventListener(name, () => {
				// 閉じた後に届いたイベントは捨てる。
				if (this.items.get(id)?.element === element) {
					handler();
				}
			});
		};
		const sendReady = () => this.send(id, READY, element.duration);

		listen("loadedmetadata", sendReady);
		listen("playing", () => this.send(id, PLAYING));
		listen("timeupdate", () => {
			if (!element.paused) {
				this.send(id, TIME, element.currentTime);
			}
		});
		listen("pause", () => {
			// 最後まで再生したときも届くので、終了の通知だけにする。
			if (!element.ended) {
				this.send(id, PAUSED);
			}
		});
		listen("ended", () => this.send(id, ENDED));
		listen("error", () => {
			const isNetwork = element.error?.code === MediaError.MEDIA_ERR_NETWORK;

			this.send(id, FAILED, blob && !isNetwork ? CORRUPT : UNREADABLE);
		});
		this.items.set(id, { element, blob });
		element.preload = "auto";
		element.src = url;
	}

	/**
	 * アプリに含まれるファイルを開く。
	 *
	 * @param {number} id 番号
	 * @param {string} extension 小文字の拡張子
	 * @param {Uint8Array<ArrayBuffer>} bytes ファイルの中身
	 */
	openData(id, extension, bytes) {
		const url = URL.createObjectURL(new Blob([bytes], { type: TYPES[extension] ?? "" }));

		this.open(id, url, url);
	}

	/**
	 * 再生を始める。利用者がまだ操作していないページでは、ブラウザが断ることがある。
	 *
	 * @param {number} id 番号
	 * @param {HTMLMediaElement} element ブラウザの要素
	 */
	async play(id, element) {
		try {
			await element.play();
		} catch (error) {
			const isBlocked = error instanceof DOMException && error.name === "NotAllowedError";

			// 中断は停止の指示で、読み込みの失敗は error イベントで知らせる。
			if (isBlocked && this.items.get(id)?.element === element) {
				this.send(id, BLOCKED);
			}
		}
	}

	/**
	 * 開いた再生に指示する。
	 *
	 * @param {number} id 番号
	 * @param {number} command 指示の番号
	 * @param {number} value 指示の値
	 */
	control(id, command, value) {
		const item = this.items.get(id);

		if (!item) {
			return;
		}

		const { element } = item;

		switch (command) {
			case 0:
				this.play(id, element);
				break;
			case 1:
				element.pause();
				break;
			case 2:
				// 読み込み前なら、ブラウザが最初の位置として覚える。
				element.currentTime = value;
				break;
			case 3:
				element.volume = value;
				break;
			case 4:
				element.loop = value !== 0;
				break;
			case 5:
				element.muted = value !== 0;
				break;
			case 6:
				this.close(id, item);
				break;
		}
	}

	/**
	 * 止めて、読み込みと一時的な URL を手放す。
	 *
	 * @param {number} id 番号
	 * @param {Item} item 開いている再生
	 */
	close(id, { element, blob }) {
		this.items.delete(id);
		element.pause();
		element.removeAttribute("src");
		element.load();

		if (blob) {
			URL.revokeObjectURL(blob);
		}
	}
}

/**
 * 再生を使う wasm に渡す関数を作る。
 *
 * @param {WasmHost} host 動作中の Engine
 * @returns {ImportTable} 関数の一覧
 */
export function createMediaImports(host) {
	const media = new Media((id, kind, value = 0) => {
		host.run("velix_media_event", id, kind, value, 0, 0);
	});

	return {
		media_open(id, url, length) {
			media.open(id, host.memory.readString(url, length));
		},
		media_open_data(id, extension, extensionLength, data, length) {
			const bytes = host.memory.copyBytes(data, length);

			media.openData(id, host.memory.readString(extension, extensionLength), bytes);
		},
		media_control: (id, command, value) => media.control(id, command, value),
	};
}
