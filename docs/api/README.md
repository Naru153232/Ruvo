# TypeScript API

アプリのエントリは既定で `src/App.tsx` です。関数を default export するとコンパイラが起動処理を追加します。`ruvo init` で生成した tsconfig と、`ruvo init` がインストールする `node_modules/ruvo` がエディターの型補完に使われます。

```tsx
/** 画面を押すと、値とその 2 倍を同時に更新する。 */
import { Button, Text, View, computed, state, type JSXElement } from "ruvo";

/** 最初に表示する画面。 */
export default function App(): JSXElement {
	const count = state(0);
	const doubled = computed(() => count.value * 2);

	/** 表示中の値を増やす。 */
	function increment(): void {
		count.value++;
	}

	return (
		<View>
			<Text>{count.value} の 2 倍は {doubled.value}</Text>
			<Button onPress={increment}>増やす</Button>
		</View>
	);
}
```

## 型

型は `ruvo` から直接読み込みます。

```tsx
import { View, type FC, type JSXElement, type PropsWithChildren, type CSSProperties } from "ruvo";

const box: CSSProperties = { padding: 12 };

const Card: FC<PropsWithChildren> = ({ children }) => <View style={box}>{children}</View>;
```

| 用途 | 型 |
|---|---|
| 部品の戻り値と子 | `JSXElement`、`ReactNode` |
| 部品 | `FC<P>`、`ComponentType<P>`、`PropsWithChildren<P>`、`ComponentProps<T>` |
| 属性 | `ViewProps`、`TextProps`、`ButtonProps`、`InputProps`、`TextAreaProps`、`ImageProps`、`ScrollViewProps`、`SvgProps` など |
| イベント | `ClickEvent`、`InputEvent`、`PointerEvent`、`KeyEvent`、`FocusEvent`、`ScrollEvent`、`GestureEvent` |
| スタイルと参照 | `CSSProperties`、`Style`、`Ref<T>`、`RefObject<T>`、`ElementHandle`、`ElementRef` |

## UI 要素

| 名前 | 主な使い方 |
|---|---|
| `View` | 子をまとめる。Flexbox、余白、スクロールなどを CSS で指定する。共通の props の一覧も[使い方](../use/view.md)にある |
| `Text` | 文字列や数値を表示する |
| `Button` | `onPress` が押下を受ける。`disabled` で操作を停止する。[使い方](../use/button.md) |
| `Pressable` | 押している間などの状態で見た目を変えられる、押せる箱。[使い方](../use/pressable.md) |
| `TouchableOpacity` / `TouchableHighlight` | 押している間の透明度 (`activeOpacity`) や背景色 (`underlayColor`) を変える。[使い方](../use/touchable.md) |
| `PanResponder` | 指の動いた量と速さを数える。[使い方](../use/pan-responder.md) |
| `Input` | `value` と `onChange`（以前の名前は `onInput`）で入力を管理する。`event.value` が編集後の値。`type`、`placeholder`、`disabled` を指定できる |
| `TextArea` | 複数行の入力欄。[使い方](../use/text-area.md)。自動入力や確定キーは[入力欄の補助](../use/input-hints.md) |
| `Image` | import した画像を `src` に渡す。内容を伝える `alt` を付ける。対応形式はホストにより異なる。[SVG](../use/svg.md) はすべてのホストで使える |
| `Row` / `Column` | 子を横、縦に並べる |
| `ScrollView` | 収まらない中身をスクロールする。`horizontal` で横向き。大きさは親か CSS で決める |
| `VirtualList` | 長い一覧の見えている行だけを作る。[使い方](../use/virtual-list.md) |
| `SafeAreaView` | 切り欠き、システムバー、キーボードを自動で避ける。[使い方](../use/safe-area-view.md) |
| `Container` | 中身の幅を 960px までにして中央に置く。`max-width` で変えられる |
| `Spacer` | 並びの残りの空間を埋める |
| `Divider` | 区切りの線。`Row` の直下では縦線になる |
| `Checkbox` / `Radio` / `Switch` | `checked` を表示し、押されると `onChange(次の値)` を呼ぶ。子は印の右に置く。[使い方](../use/toggles.md) |
| `Progress` | `value` を `max`(省略時は 1)に対する割合の棒で示す。[使い方](../use/progress.md) |
| `Spinner` | 終わりの分からない処理中を示す。`aria-label` で内容を伝える |
| `ContextMenu` / `MenuButton` | 右クリックか長押し、またはボタンでメニューを開く。[使い方](../use/context-menu.md) |
| `Alert` / `ActionSheet` | OS の警告と操作の一覧。[使い方](../use/feedback.md) |
| `Animated` | 出る、消える、繰り返しの動きを付ける。[使い方](../use/animation.md) |
| `BottomSheet` | 下から出る、指で引ける面。[使い方](../use/bottom-sheet.md) |
| `SwipeActions` | 行を横へ引くと出る操作。[使い方](../use/swipe-actions.md) |
| `Popover` / `Tooltip` | 要素のそばに出す面と説明。[使い方](../use/popover.md) |
| `Pager` | 横に払ってめくるページ。[使い方](../use/pager.md) |
| `Label` / `Link` / `ShareLink` (`ruvo/share-link`) | 絵柄と文字、URL を開く文字、共有するボタン。[使い方](../use/label.md) |
| `FormSection` / `LabeledContent` / `GroupBox` | 設定画面の形。[使い方](../use/form-section.md) |
| `Toolbar` / `ControlGroup` / `EmptyState` | 操作の並びと、中身がないときの表示。[使い方](../use/toolbar.md) |
| `TreeView` | 階層の一覧。[使い方](../use/tree-view.md) |
| `DataTable` | 列と行の表。[使い方](../use/data-table.md) |
| `SplitView` | 欄を並べる画面。[使い方](../use/split-view.md) |
| `ViewThatFits` / `TimelineView` | 入る子を選ぶ、間隔ごとに描き直す。[使い方](../use/view-that-fits.md) |
| `ReorderableList` | 並べ替えと削除。[使い方](../use/reorderable-list.md) |
| `Chart` | グラフ。[使い方](../use/chart.md) |
| `SegmentedControl` / `Stepper` / `PageControl` | 短い候補、数の増減、今のページ。[使い方](../use/segmented-control.md) |
| `Avatar` / `Badge` / `Chip` / `Card` / `Accordion` / `FloatingButton` / `SearchBar` | 小さな表示と操作の部品。[使い方](../use/display.md) |
| `onGestureStart` など | 拡大と回転、ペンの筆圧と傾き。[使い方](../use/gestures.md) |
| `Modal` / `Dialog` / `Sheet` / `Drawer` | 画面に重ねて表示する。[使い方](../use/overlays.md) |
| `Tabs` | 非推奨。[Tab](../use/tab.md) を使う。[使い方](../use/tabs.md) |
| `BottomTab.View` / `BottomTab.Item` | 画面下のタブ。[使い方](../use/bottom-tab.md) |
| `SymbolView` | SF Symbols の絵柄。[使い方](../use/symbol-view.md) |
| `WebView` (`ruvo/web-view`) | Web のページ。[使い方](../use/web-view.md) |
| `MapView` (`ruvo/map`) | 地図 (MapKit、OpenStreetMap、Google など)。[使い方](../use/map.md) |
| `PdfView` (`ruvo/pdf-view`) | PDF。[使い方](../use/pdf-view.md) |
| `previewFile` (`ruvo/preview`) | iOS のファイルのプレビュー。[使い方](../use/preview.md) |
| `AppleSignInButton` (`ruvo/apple-sign-in`) | Apple でサインインのボタン。[使い方](../use/apple-sign-in.md) |
| `Tab.View` / `Tab.Item` | 上部にも置けるタブ。[使い方](../use/tab.md) |
| `BottomTabs` (`ruvo/bottom-tabs`) | 画面下のタブ。[使い方](../use/bottom-tabs.md) |
| `NativeBottomTabs` (`ruvo/native-tabs`) | 非推奨。`BottomTabs` に `appearance="glass"` を指定する。[使い方](../use/bottom-tabs.md) |
| `GlassContainer` | 近い `GlassView` をつなげる。[使い方](../use/glass-container.md) |
| `GlassView` | 後ろをぼかす面。[使い方](../use/glass-view.md) |
| `GlassPanel` | 非推奨。次の版で削除します。[使い方](../use/glass-panel.md) |
| `KeyboardAvoidingView` | キーボードを避ける枠。[使い方](../use/keyboard-avoiding-view.md) |
| `MacOS` (`ruvo/mac-os`) | macOS だけの機能。[使い方](../use/mac-os.md) |
| `Windows` (`ruvo/windows`) | Windows だけの機能。[使い方](../use/windows.md) |
| `Select` / `DatePicker` / `TimePicker` / `MonthPicker` | 候補から選ぶ。[使い方](../use/select.md) |
| `DateTimePicker` / `MultiDatePicker` | 日付と時刻、複数の日。[使い方](../use/date-time-picker.md) |
| `WheelPicker` | 回して選ぶ。[使い方](../use/wheel-picker.md) |
| `ColorPicker` | 色を選ぶ。[使い方](../use/color-picker.md) |
| `Gauge` | 量を示す計器。[使い方](../use/gauge.md) |
| `Rating` | 星の評価。[使い方](../use/rating.md) |
| `ComboBox` | 入力と候補の選択。[使い方](../use/combo-box.md) |
| `SystemButton` / `PasteButton` | OS の標準のボタンと貼り付け。[使い方](../use/system-button.md) |
| `Icon` | 決まった大きさの画像。[使い方](../use/icon.md)。npm のアイコン集は[部品をそのまま置く](../use/icon-libraries.md) |
| `Canvas` | 図形、文字、画像を座標で置く。[使い方](../use/canvas.md) |
| `Slider` | 範囲の中の値を選ぶ。[使い方](../use/slider.md) |
| `Grid` | 子を格子に並べる。`columns` に列の数か `grid-template-columns` の値を渡す。[使い方](../use/layout.md) |
| `List` | `items` を `renderItem` で1行ずつ並べる。件数が多いときは `VirtualList` を使う |
| `Stack` | 子を同じ場所に重ねる。[使い方](../use/layout.md) |
| `Fragment` | 追加のレイアウト要素なしで複数の子を返す。`<>…</>` も使用可能 |

`className` または `class`、`style`、`key`、`aria-label`、`aria-hidden` は共通です。`style` には CSS の文字列かプロパティのオブジェクトを指定できます。`center`、`gap`、`padding`、`size`、`weight` は[簡略化した指定](../runtime-sdk.md#簡略化した指定)です。

レイアウトの部品は `View` に `ruvo-row` のようなクラスを付けたものです。既定の見た目はアプリの CSS で上書きできます。リストの `key` は兄弟間で一意にし、並べ替えても同じ項目に同じ値を付けます。重複は実行時のエラーです。

## 状態と購読

| API | 動作 |
|---|---|
| `state(initial)` | `.value` を読み書きする。コンポーネント内またはモジュール直下で宣言する |
| `computed(read)` | 読み取った依存先を追跡し、必要になったとき派生値を評価する。`.value` は読み取り専用 |
| `batch(work)` | 複数の変更をまとめる。イベントハンドラー内では自動でまとめる |
| `effect(work)` | 依存値に応じて処理を実行し、購読を止める関数を返す。work の戻り値で後処理を指定できる。`computed` だけを読む場合、計算の結果が同じ（`Object.is`）なら再実行しない |
| `useState(initial)` | コンポーネント内で値と更新関数を返す。更新関数には次の値か、直前の値から計算する関数を渡す |
| `useEffect(work, deps)` | 描画後に実行する。依存の変更時や破棄時の後処理は work から返す |
| `getViewport()` / `useViewport()` | 幅・高さ・倍率・向き・安全領域・キーボードの高さ・文字サイズの倍率 `fontScale`・高コントラスト `highContrast`・[折り目 `fold`](../use/fold.md) を参照する。後者は変化を購読する |
| `onAppEvent(type, listener)` | アプリのイベントを購読し、解除する関数を返す |
| `render(child)` | ルートを直接表示する低水準の入口。通常は default export だけでよい |

状態を変えると、その値を読んだコンポーネントだけが再評価されます。親が再評価されても、同じ文字や数だけを受け取る子は再評価されません。画面に出す値を状態ではない変数に置くと、変更しても表示に反映されない場合があります。

オブジェクトの一部分だけを直接書き換えても通知されません。新しい値を `.value` に代入してください。フックは各描画で同じ順序になるように呼びます。再評価や画面破棄に備え、購読は `useEffect` の後処理で解除します。

## フォーム

`createForm` で値、変更の有無、検証エラー、送信中の状態をまとめて管理します。[使い方](../use/forms.md)

## 数値を動かす

幅や不透明度などを数値の状態から決めておき、ボタンの処理などで目標値を渡します。[動きを比べる例](../../examples/motion/src/App.tsx) では、一つのボタンで二つの棒を同時に動かします。

```ts
/** 数値を 0 から 100 に動かす。 */
import { animate, spring, state } from "ruvo";

const progress = state(0);
const position = state(0);

/** ボタンを押したときに実行する。 */
function play(): void {
	animate(progress, 100, { duration: 800, easing: "easeOut" });
	spring(position, 100, { stiffness: 120, damping: 10 });
}
```

- `animate(value, to, options)` は既定で 300 ms の `linear` です。イージングには `easeIn`、`easeOut`、`easeInOut` も指定できます。時間を 0 にすると即座に値が変わります。
- `spring(value, to, options)` は強さ `stiffness`、減衰 `damping`、質量 `mass` を使います。既定値は順に 120、14、1 です。それぞれ正の有限の値を指定します。目標を通り過ぎることがあるため、値に上限を設ける場合は表示側で調整します。
- 戻り値の `pause()` と `resume()` で停止と再開、`finish()` で目標値への移動、`cancel()` で現在位置のまま終了できます。同じ状態で次の動作を始めると前の動作は終了します。
- 背景への移動が通知されると経過時間の加算を止めます。ホストから動きを減らす設定が届いているときは補間を省きます。

## 画面遷移

[Ruvo Router](router.md) で画面を登録し、履歴、タブ、全画面モーダルや Web の URL を扱えます。`import { Router, Screen, router } from "ruvo/router"` で利用します。

## 設定と端末情報

[アプリ内のテキストファイル](files.md) に `FileSystem` で下書きを保存して読み返す例があります。

[設定の保存と端末情報](storage.md) に `ruvo/storage` の `Storage`、テスト用の `createMemoryStorage` と、`ruvo/device` の `Platform`、`SystemTheme`、`Keyboard` の使い方があります。

`ruvo/device` の [コピーと触覚](device.md) に、ボタンを押したときに `Clipboard.writeText` と `Haptics.impact` を使う例と権限が拒否されたときの扱いがあります。

`ruvo/device` の [Window](../use/window.md) と [MenuBar](../use/menu-bar.md) で、macOS のウィンドウの題名、大きさ、全画面と、メニューバーのメニューを変えられます。

`ruvo/device` の [Screen](../use/screen.md) で、ステータスバーの表示、画面の向き、自動消灯を、部品を表示している間だけ変えられます。

[おおよその位置](location.md) では `ruvo/device` の `Location.current()` と、実際の位置や許可に触れない `createLocationMock` を説明します。

[外部のサーバーとの通信](../use/network.md) では `Network.request()` と、接続せずに試せる `createNetworkMock` を説明します。共通の API キーをアプリに入れずに使う形は [API キーと利用者の認証情報を分ける](../use/credentials.md) にあります。

[音声の再生](../use/audio.md) では `Audio.load()` で、同梱した音声と https の音声を再生します。[動画の再生](../use/video.md) では `ruvo/video` の `Video` 部品で、動画を要素の位置に表示します。

[ウィジェット](../use/widgets.md) に `registerWidget`、`WidgetElement`、`Widgets`、[機密情報の保存](../use/secure-storage.md) に `SecureStorage`、[生体認証](../use/biometrics.md) に `Biometrics`、[共有](../use/share.md) に `Share` の使い方と、OS に触れない代役があります。

[撮影とプレビュー](camera.md) では `ruvo/device` の `Camera.capture()` から、Android か iOS の撮影画面、または Web の画像選択を開けます。[旅の一枚](../../examples/camera/src/App.tsx) で中止、再試行、画像の解放を試せます。

[ローカル通知](notifications.md) は `ruvo/notifications` で使えます。許可を確認する操作と一件の投稿を分け、`ruvo/testing` で設定を変えずに試せます。

## イベント

- 押下に `onPress` または `onClick` を使います。長押しは `onLongPress` です。`onLongPress` か `onContextMenu` が動いた操作では、離しても `onPress` は届きません。どちらもなければ、長く押しても届きます。
- ポインターの開始・移動・終了・中断、フォーカス、キー、スクロールを受け取れます。コールバックの型は [jsx-runtime.ts](../../packages/ruvo/src/jsx-runtime.ts) にあります。
- 同時に触れた指は `pointerId` で区別します。開始時に番号を記録し、`onPointerUp` と `onPointerCancel` の両方でその番号を外します。スクロールへの切り替え、ウィンドウのフォーカス喪失やアプリの中断で取り消しが届きます。指を離すと同じ番号が再利用される場合があります。
- イベントは対象から親に伝わります。`stopPropagation()` で親への伝播を止め、`preventDefault()` でエンジンの既定の動作を抑制します。
- 表示した文字は選択してコピーできます。止め方は[文字の選択](../use/text-selection.md)にあります。
- キーイベントは、画面内で伝播が止まらず既定の動作も抑制されなかったときに、アプリの購読先に届きます。処理する購読先は `preventDefault()` でキーを消費できます。
- アプリのイベント名は `pause`、`resume`、`viewport`、`memorywarning`、`keydown`、`keyup` です。どの通知が届くかはホストと OS に依存します。

[公開シンボル](../../packages/ruvo/src/index.ts) ・ [状態管理の実装](../runtime-sdk.md) ・ [設定ファイル](configuration.md) ・ [CSS](../css-compatibility.md)
