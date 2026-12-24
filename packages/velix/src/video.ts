// 動画の部品。再生は音声と同じ仕組みを使い、画面には OS の表示を要素の位置に重ねる。
import { jsx } from "velix/jsx-runtime";
import type { Component, ElementProps } from "velix/jsx-runtime";
import { openMedia, supportsMedia } from "velix/media";
import type { MediaChange, MediaPlayer, OpenedMedia } from "velix/media";
import type { DeviceError } from "velix/operation";
import { styleText } from "velix/props";
import { useEffect, useState } from "velix/state";

export type { MediaPlayer, MediaStatus } from "velix/media";

export type VideoProps = Omit<ElementProps["view"], "children"> & {
	/** import した動画ファイル（mp4）か、https の URL。変えると開き直す。 */
	src: string;
	/** 準備ができたら再生する。音を出す動画は、ブラウザが利用者の操作まで断ることがある。 */
	autoPlay?: boolean;
	loop?: boolean;
	muted?: boolean;
	/** OS の再生操作を重ねる。今は Web だけが対応する。 */
	controls?: boolean;
	/** 枠と縦横比が違うときの合わせ方。省略すると `"contain"`。 */
	fit?: "contain" | "cover" | "fill";
	/** 再生の操作に使う。開き直すたびに新しいものが届く。 */
	onReady?: (player: MediaPlayer) => void;
	onPlay?: () => void;
	onPause?: () => void;
	onEnded?: () => void;
	onError?: (error: DeviceError) => void;
};

/** 変化に応じて呼ぶ属性。 */
type Handlers = Pick<VideoProps, "onPlay" | "onPause" | "onEnded" | "onError">;

/** 開いた動画に変化を伝える。 */
function notify(opened: OpenedMedia, handlers: Handlers, change: MediaChange): void {
	const error = opened.player.error;

	switch (change) {
		case "playing":
			handlers.onPlay?.();
			break;
		case "paused":
			handlers.onPause?.();
			break;
		case "ended":
			handlers.onEnded?.();
			break;
		case "blocked":
		case "failed":
			if (error) {
				handlers.onError?.(error);
			}

			break;
	}
}

/** この環境で動画を再生できるか。 */
export function isVideoAvailable(): boolean {
	return supportsMedia("video");
}

/**
 * 動画を再生する。大きさは CSS で決め、省略すると幅いっぱいで、縦横比は動画に合わせる。
 * OS の表示を描画面の上に重ねるので、手前の固定の要素（Modal など）と重なる間は隠れる。
 */
export const Video: Component<VideoProps> = (props) => {
	const {
		src,
		autoPlay,
		loop,
		muted,
		controls,
		fit,
		onReady,
		onPlay,
		onPause,
		onEnded,
		onError,
		style,
		...rest
	} = props;
	const [box] = useState(() => ({ opened: null as OpenedMedia | null, handlers: {} as Handlers }));
	const [, redraw] = useState(0);

	box.handlers = { onPlay, onPause, onEnded, onError };
	useEffect(() => {
		const opened = openMedia("video", src, { loop, muted });
		const stop = opened.listen((change) => notify(opened, box.handlers, change));

		box.opened = opened;
		redraw((count) => count + 1);

		if (opened.player.error) {
			box.handlers.onError?.(opened.player.error);
		} else if (autoPlay) {
			opened.player.play();
		}

		onReady?.(opened.player);
		return () => {
			stop();
			opened.player.dispose();
			box.opened = null;
		};
	}, [src]);
	useEffect(() => {
		const player = box.opened?.player;

		if (player && player.loop !== (loop === true)) {
			player.loop = loop === true;
		}

		if (player && player.muted !== (muted === true)) {
			player.muted = muted === true;
		}
	}, [loop, muted]);

	// 描画の後に開くので、最初の描画では番号がない。開いたら描き直し、以後は状態の変化で描き直す。
	const opened = box.opened;
	const size = opened?.size() ?? { width: 0, height: 0 };
	const ratio = size.width > 0 && size.height > 0 ? `aspect-ratio: ${size.width} / ${size.height}` : "";
	const merged = [ratio, styleText(style)].filter(Boolean).join("; ");

	if (opened) {
		// 状態を読み、準備と再生の変化で描き直す。
		void opened.player.status;
	}

	return jsx("video", {
		role: rest["aria-label"] === undefined ? undefined : "img",
		...rest,
		style: merged || undefined,
		player: opened?.id ?? 0,
		fit: fit ?? "contain",
		controls: controls === true,
	});
};
