/** iOS の吹き出しと通知を、既定の表示とガラスを使わない表示で比べる。 */
import { Button, FeedbackHost, Popover, Text, View, showToast, useRef, useState } from "ruvo";
import type { JSXElement } from "ruvo";

/** 通知の下に操作できる領域を置き、ガラスがタップを遮らないことも調べる。 */
export default function App(): JSXElement {
	const [open, setOpen] = useState("");
	const [result, setResult] = useState("待機中");
	const dismiss = useRef<(() => void) | undefined>(undefined);

	/** 面の中と外のどちらを押したかを画面に残す。 */
	function close(where: string): void {
		setOpen("");
		setResult(where);
	}

	const panel = <Button onPress={() => close("内側を押した")}>面を閉じる</Button>;

	/** 検査が終わる前に自動で消えないように、消すボタンから閉じる。 */
	function notify(plain: boolean): void {
		const options = plain ? { duration: 60000, glass: false } : { duration: 60000 };

		dismiss.current = showToast("保存しました", options);
	}

	return (
		<View style={{ padding: "80px 24px", gap: 8 }}>
			<Popover visible={open === "default"} content={panel}
				onClose={() => close("外側を押した")}>
				<Button onPress={() => setOpen("default")}>面を開く</Button>
			</Popover>
			<Popover visible={open === "plain"} content={panel} glass={false}
				onClose={() => close("外側を押した")}>
				<Button onPress={() => setOpen("plain")}>通常の面を開く</Button>
			</Popover>
			<Button onPress={() => notify(false)}>通知する</Button>
			<Button onPress={() => notify(true)}>通常の通知を出す</Button>
			<Button onPress={() => dismiss.current?.()}>通知を消す</Button>
			<Text>{result}</Text>
			<Button style={{ position: "fixed", bottom: 0, left: 0, right: 0, height: 120 }}
				onPress={() => setResult("背面を押した")}>通知の背面</Button>
			<FeedbackHost />
		</View>
	);
}
