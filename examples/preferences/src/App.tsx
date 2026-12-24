/** 終了してから開き直しても、選んだ配色を引き継ぐ例。 */
import { Button, Text, View, state, useEffect, useViewport } from "velix";
import { Platform } from "velix/device";
import { DeviceError, Storage, createMemoryStorage } from "velix/storage";
import type { DeviceTask } from "velix/storage";
import "./App.css";

const themes = [
	{ value: "system", label: "端末に合わせる" },
	{ value: "light", label: "ライト" },
	{ value: "dark", label: "ダーク" },
] as const;
type Theme = (typeof themes)[number]["value"];
type Job = DeviceTask<string | null> | DeviceTask<void>;
const temporary = Platform.is("headless");
const settings = temporary ? createMemoryStorage() : Storage;
const hostNames = { ios: "iOS", macos: "macOS", android: "Android", windows: "Windows", linux: "Linux", web: "Web", headless: "テスト", unknown: "端末" };

/** 空と二つの丘で、現在の明るさをプレビューする。 */
function Sky({ dark }: { dark: boolean; }) {
	return (
		<View className="sky">
			<View className="sun" aria-hidden={true} />
			{dark && <View className="shadow" aria-hidden={true} />}
			<View className="ridge far" aria-hidden={true} />
			<View className="ridge near" aria-hidden={true} />
			<Text className="previewLabel">現在の配色</Text>
			<Text className="preview">{dark ? "ダーク表示" : "ライト表示"}</Text>
		</View>
	);
}

/** エラー時は最後に確認できた設定を残し、失敗の理由を表示する。 */
function failure(error: unknown): string {
	return error instanceof DeviceError ? error.message : "設定を更新できませんでした";
}

/** 読み込みや変更の途中はボタンを止め、完了した設定だけを表示する。 */
export default function App() {
	const theme = state<Theme>("system");
	const notice = state("読み込み中…");
	const pending = state<Job | null>(null);
	const viewport = useViewport();
	const dark = (theme.value === "system" ? viewport.colorScheme : theme.value) === "dark";

	useEffect(() => {
		const read = settings.get("theme");

		pending.value = read;
		read.then((value) => {
			if (pending.value !== read) {
				return;
			}

			theme.value = value === "dark" || value === "light" ? value : "system";
			notice.value = value === null ? "配色を選ぶと自動で保存します" : "前回の設定を読み込みました";

			if (temporary) {
				notice.value = "テスト中の変更は終了すると消えます";
			}

			pending.value = null;
		}, (error: unknown) => {
			if (pending.value !== read) {
				return;
			}

			notice.value = failure(error);
			pending.value = null;
		});
		return () => {
			const job = pending.value;

			pending.value = null;
			job?.cancel();
		};
	}, []);

	/** 初期設定に戻すときはキー自体を取り除く。 */
	async function change(next: Theme | null) {
		if (pending.value) {
			return;
		}

		const job = next === null ? settings.remove("theme") : settings.set("theme", next);

		pending.value = job;
		notice.value = "更新中…";

		try {
			await job;

			if (pending.value !== job) {
				return;
			}

			theme.value = next ?? "system";
			notice.value = next === null ? "初期設定に戻しました" :
				temporary ? "テスト中だけ変更しました" : "設定を保存しました";
		} catch (error) {
			if (pending.value === job) {
				notice.value = failure(error);
			}
		} finally {
			if (pending.value === job) {
				pending.value = null;
			}
		}
	}

	return (
		<View className={dark ? "page dark" : "page"}>
			<View className="content">
				<View className="heading">
					<Text className="title">画面の配色</Text>
					<Text className="muted">{hostNames[Platform.name]}</Text>
				</View>
				<Sky dark={dark} />
				<View className="options">
					{themes.map(({ value, label }) => {
						const selected = theme.value === value;

						return (
							<Button key={value} className={selected ? "option selected" : "option"}
								aria-label={selected ? label + "、選択中" : label}
								disabled={!!pending.value || selected} onPress={() => { void change(value); }}>
								<View className={"swatch " + value} aria-hidden={true} />
								<Text className="label">{label}</Text>
								<View className="radio" aria-hidden={true}>{selected && <View className="dot" />}</View>
							</Button>
						);
					})}
				</View>
				<Text className="muted">{notice.value}</Text>
				<Button className="reset" disabled={!!pending.value}
					onPress={() => { void change(null); }}>初期設定に戻す</Button>
			</View>
		</View>
	);
}
