// iOS の標準の画面に TSX を載せ、内側と外側、表示の切り替えを調べる。
import { BottomSheet, BottomTab, Button, Dialog, Drawer, Modal, Sheet, Text, View, useState } from "ruvo";
import type { JSXElement } from "ruvo";

/** どの画面でも同じ子を操作する。閉じる間は親から渡す子を空にする。 */
export default function App(): JSXElement {
	const [open, setOpen] = useState("");
	const [count, setCount] = useState(0);
	const [result, setResult] = useState("開始");
	const [tabs, setTabs] = useState(false);
	const [again, setAgain] = useState(false);

	/** 最後に閉じた方法を、背景の画面に残す。 */
	function close(where: string): void {
		setResult(where);
		setOpen("");
	}

	/** 退場の途中で同じ面を開き直す。 */
	function reopen(): void {
		setOpen("");
		setTimeout(() => {
			setAgain(true);
			setOpen("確認");
		}, 80);
	}

	/** 兄弟同士で中身を共有しないよう、開いている面にだけ子を渡す。 */
	function body(name: string): JSXElement | null {
		return open === name ? (
			<View style={{ gap: 8 }}>
				<Text>{name + "の中身"}</Text>
				<Button onPress={() => setCount((value) => value + 1)}>加算</Button>
				<Text>{`合計${count}`}</Text>
				<Button onPress={() => close("内側で閉じた")}>中から閉じる</Button>
				{name === "確認" && !again ? <Button onPress={reopen}>もう一度表示</Button> : null}
				{name === "確認" && again ? <Text>再表示済み</Text> : null}
				{name === "確認" && again ? <Button onPress={() => setOpen("右")}>右へ切替</Button> : null}
			</View>
		) : null;
	}

	/** 表示する種類ごとに、閉じる要求を受け取る。 */
	function shown(name: string): { visible: boolean; onClose: () => void } {
		return { visible: open === name, onClose: () => close("外側で閉じた") };
	}

	if (tabs) {
		return (
			<View style={{ flex: 1 }}>
				<BottomTab.View options={{ appearance: "glass" }}>
					<BottomTab.Item title="一覧">
						<View style={{ padding: 80 }}>
							<Button onPress={() => setOpen("自動")}>詳細を開く</Button>
							<Text>{result}</Text>
						</View>
					</BottomTab.Item>
					<BottomTab.Item title="設定"><Text>設定の内容</Text></BottomTab.Item>
				</BottomTab.View>
				<BottomSheet {...shown("自動")} detents={["auto", "full"]}>{body("自動")}</BottomSheet>
			</View>
		);
	}

	return (
		<View style={{ padding: "72px 20px", gap: 6 }}>
			{["全画面", "確認", "固定", "左", "右", "下", "高さ", "手動"].map((name) => (
				<Button key={name} onPress={() => setOpen(name)}>{name + "を開く"}</Button>
			))}
			<Button onPress={() => setTabs(true)}>タブを表示</Button>
			<Text>{result}</Text>
			<Modal {...shown("全画面")}>{body("全画面")}</Modal>
			<Dialog {...shown("確認")}>{body("確認")}</Dialog>
			<Dialog {...shown("固定")} closeOnBackdrop={false}>{body("固定")}</Dialog>
			<Drawer {...shown("左")}>{body("左")}</Drawer>
			<Drawer {...shown("右")} side="right">{body("右")}</Drawer>
			<Sheet {...shown("下")}>{body("下")}</Sheet>
			<BottomSheet {...shown("高さ")} detents={["half", "full"]}>{body("高さ")}</BottomSheet>
			<Dialog {...shown("手動")} native={false}>{body("手動")}</Dialog>
		</View>
	);
}
