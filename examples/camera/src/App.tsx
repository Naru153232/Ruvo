/** 旅先の一枚を画面で確認する。写真の読み込みはボタンを押すまで行わない。 */
import { Button, Image, Text, View, state, useEffect } from "velix";
import { Camera, DeviceError, Platform } from "velix/device";
import type { DeviceTask, Photo } from "velix/device";
import "./App.css";

/** 写真のないときは、夕日の差す海と小さな灯台を共通の図形で描く。 */
function Coast() {
	return (
		<View className="coast" aria-hidden={true}>
			<View className="sun" />
			<View className="cloud west" />
			<View className="cloud east" />
			<View className="cape far" />
			<View className="cape near" />
			<View className="tower" />
			<View className="band" />
			<View className="lamp" />
			<View className="roof" />
			<View className="island" />
			<View className="sea">
				<View className="line first" />
				<View className="line second" />
				<View className="line third" />
				<View className="wave left" />
				<View className="wave right" />
			</View>
		</View>
	);
}

/** 中止や不正な画像を区別し、前回の写真を残して再試行できるようにする。 */
function explain(error: unknown): string {
	if (error instanceof DeviceError) {
		switch (error.code) {
			case "cancelled": return "操作を中止しました";
			case "invalid": return "JPEG か PNG を選んでください";
			case "corrupt": return "画像を読み取れませんでした";
			case "too_large": return "画像のサイズが大きすぎます";
			case "denied": return "操作が許可されませんでした";
			case "unavailable": return "この環境では利用できません";
			case "busy": return "前の操作を終えてからお試しください";
		}
	}

	return "もう一度お試しください";
}

/** 撮影と選択の違いを伝え、直近の一枚を縦横比を保ったまま表示する。 */
export default function App() {
	const available = Camera.isAvailable();
	const web = Platform.is("web");
	const photo = state<Photo | null>(null);
	const pending = state<DeviceTask<Photo> | null>(null);
	const message = state("");

	/** 画面の更新時にも、前の画面に届いた遅い結果は使わない。 */
	async function capture() {
		if (!available || pending.value) {
			return;
		}

		const job = Camera.capture();

		pending.value = job;
		message.value = "";

		try {
			const next = await job;

			if (pending.value === job) {
				photo.value = next;
			} else {
				next.release();
			}
		} catch (error) {
			if (pending.value === job) {
				message.value = explain(error);
			}
		} finally {
			if (pending.value === job) {
				pending.value = null;
			}
		}
	}

	/** 表示を消し、画像名も手放す。端末の元の写真には触れない。 */
	function clear() {
		photo.value?.release();
		photo.value = null;
		message.value = "";
	}

	/** 完了待ちの依頼を取り消し、画面が保有している画像を解放する。 */
	function dispose() {
		const job = pending.value;

		pending.value = null;
		job?.cancel();
		clear();
	}
	useEffect(() => dispose, []);

	const item = photo.value;
	const job = pending.value;
	const label = web ? (item ? "選び直す" : "写真を選ぶ") : (item ? "撮り直す" : "写真を撮る");
	const hint = !available ? "この環境では利用できません"
		: job ? "写真を待っています…"
			: web ? "JPEG または PNG を一枚選びます" : "端末の撮影画面を開きます";

	return (
		<View className="page">
			<View className="content">
				<View className="postcard">
					{item ? <Image className="photo" src={item.src} alt="写真のプレビュー" /> : <Coast />}
					<View className="caption">
						<Text className="place">{item ? "プレビュー" : "夕暮れの岬"}</Text>
						<Text className="size">{item ? `${item.width} × ${item.height}` : "ILLUSTRATION"}</Text>
					</View>
				</View>
				<View className="controls">
					<Text className="title">旅の一枚</Text>
					<Text className="body">このアプリは写真を保存・送信しません。</Text>
					<Text className={message.value ? "notice" : "hint"}>{message.value || hint}</Text>
					{available && (
						<Button className="primary" onPress={() => {
							if (job) {
								job.cancel();
							} else {
								void capture();
							}
						}}>
							{job ? "中止する" : label}
						</Button>
					)}
					{item && (
						<Button className="clear" disabled={!!job} onPress={clear}>プレビューを消す</Button>
					)}
				</View>
			</View>
		</View>
	);
}
