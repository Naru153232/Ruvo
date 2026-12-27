# View

子を並べる箱です。画面はこの部品を入れ子にして作ります。何も指定しなければ、子を上から下へ並べます。

```tsx
import { Text, View } from "ruvo";

export default function App() {
	return (
		<View
			gap={8}
			padding={16}
			style={{ flexDirection: "row", backgroundColor: "#eff6ff" }}
			onLayout={(event) => console.log(event.width, event.height)}
		>
			<View style={{ width: 40, height: 40, backgroundColor: "#2563eb" }} />
			<Text>こんにちは</Text>
		</View>
	);
}
```

このページの props は、`Text`、`Button`、`Input`、`ScrollView` など、ほかの部品でも使えます。React Native の名前はそのまま使えます。

押せる箱は [Pressable](pressable.md)、指で動かす操作は [PanResponder](pan-responder.md) を使うと短く書けます。

部品の中の部分 (つまみ、帯、見出しなど) は、[部品の中の見た目を変える](parts.md) を参照してください。

## Props

### `center`

子を縦横の中央に置きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `children`

中に置く要素です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `ReactNode` | なし | すべて |

### `className`

CSS のクラス名です。`class` とも書けます。[スタイル](styles.md) を参照してください。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `delayLongPress`

長押しと判断するまでの時間(ミリ秒)です。中の要素にも効きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `500` | すべて |

### `disabled`

操作を止めます。中の要素も操作できなくなります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `focusable`

キーボードでフォーカスを移せるかを指定します。`true` にした箱は、Enter と空白キーで押せます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | ボタンや入力欄など、操作できる要素だけ `true` | すべて |

### `gap`

子と子の間の幅です。数値は px です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number \| string` | なし | すべて |

### `hitSlop`

触れられる範囲を、見た目の外側へ広げる幅(px)です。数を一つ書くと四辺に使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number \| { top?: number; right?: number; bottom?: number; left?: number }` | `0` | すべて |

### `id`

要素を見分ける名前です。`aria-labelledby`、`accessibilityOrder`、`nextFocusDown` などから指します。`testID` がなければ、自動テスト用の名前にもなります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `nativeID`

`id` と同じです。両方を書くと `id` を使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `nextFocusDown`

下の矢印キーで次に移る要素の `id` です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `nextFocusForward`

Tab キーで次に移る要素の `id` です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `nextFocusLeft`

左の矢印キーで次に移る要素の `id` です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `nextFocusRight`

右の矢印キーで次に移る要素の `id` です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `nextFocusUp`

上の矢印キーで次に移る要素の `id` です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `padding`

内側の余白です。数値は px です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number \| string` | なし | すべて |

### `pointerEvents`

触れる操作の届き方です。

- `auto`: 自分も中の要素も受け取ります。
- `none`: 自分も中の要素も受け取らず、後ろの要素へ通します。
- `box-none`: 自分は受け取らず、中の要素は受け取ります。
- `box-only`: 自分だけが受け取ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"auto" \| "none" \| "box-none" \| "box-only"` | `"auto"` | すべて |

### `pressRetentionOffset`

押したまま指が要素の外へずれても、離したときに押したとみなす外側の幅(px)です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number \| { top?: number; right?: number; bottom?: number; left?: number }` | `0` | すべて |

### `ref`

表示中の要素を操作します。[ref の操作](#ref-の操作) を参照してください。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Ref<ElementHandle>` | なし | すべて |

### `size`

文字の大きさです。数値は px です。中の文字にも効きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number \| string` | なし | すべて |

### `style`

この要素だけに当てるスタイルです。CSS ファイルより優先します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string \| Record<string, string \| number>` | なし | すべて |

### `tabIndex`

`0` は `focusable`、`-1` は `focusable={false}` と同じです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `0 \| -1` | なし | すべて |

### `testID`

自動テストが要素を探すときの名前です。読み上げの対象になる要素(ボタン、文字、`accessible` の箱など)にだけ付きます。Web では `data-testid` になります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | `id` の値 | すべて |

### `weight`

文字の太さです。中の文字にも効きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"normal" \| "medium" \| "semibold" \| "bold" \| number` | なし | すべて |

## イベント

### `onBlur`

フォーカスが外れたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: FocusEvent) => void` | なし | すべて |

### `onClick`

`onPress` と同じです。両方を書かないでください。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: ClickEvent) => void` | なし | すべて |

### `onContextMenu`

右クリック、指の長押し、メニューのキーで呼びます。独自のメニューを出すときは `preventDefault()` を呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: ClickEvent) => void` | なし | すべて |

### `onFocus`

フォーカスが入ったときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: FocusEvent) => void` | なし | すべて |

### `onGestureChange`

拡大か回転の量が変わったときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: GestureEvent) => void` | なし | iOS、Android、macOS、Web |

### `onGestureEnd`

拡大か回転を終えたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: GestureEvent) => void` | なし | iOS、Android、macOS、Web |

### `onGestureStart`

拡大か回転を始めたときに呼びます。[拡大と回転](gestures.md) を参照してください。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: GestureEvent) => void` | なし | iOS、Android、macOS、Web |

### `onHoverIn`

`onPointerEnter` と同じです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onHoverOut`

`onPointerLeave` と同じです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onKeyDown`

フォーカスがある間に、キーを押したときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: KeyEvent) => void` | なし | すべて |

### `onKeyUp`

フォーカスがある間に、キーを離したときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: KeyEvent) => void` | なし | すべて |

### `onLayout`

配置した位置か大きさが変わるたびに呼びます。最初の配置でも呼びます。`x` と `y` は親の左上からの位置です。`event.width` のほか、`event.nativeEvent.layout.width` でも読めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: LayoutEvent) => void` | なし | すべて |

### `onLongPress`

長押しで呼びます。続くクリックは止めます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: ClickEvent) => void` | なし | すべて |

### `onPointerCancel`

OS が操作を取り消したときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onPointerDown`

マウス、指、ペンで押したときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onPointerEnter`

マウスが要素の上に入ったときに呼びます。中の要素へ移っても呼びません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onPointerLeave`

マウスが要素の外へ出たときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onPointerMove`

マウス、指、ペンが動いたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onPointerUp`

マウス、指、ペンを離したときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onPress`

クリックかタップをしたときに呼びます。`onClick` と同じです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: ClickEvent) => void` | なし | すべて |

### `onPressIn`

押し始めたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onPressOut`

離したか、スクロールなどで押す操作が取り消されたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onTouchCancel`

OS が指かペンの操作を取り消したときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onTouchEnd`

指かペンが離れたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onTouchMove`

指かペンが動いたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onTouchStart`

指かペンで触れたときに呼びます。マウスでは呼びません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

## アクセシビリティ

### `accessibilityActions`

支援技術から選べる操作です。`name` を `onAccessibilityAction` が受け取り、`label` を利用者に見せます。

`activate`、`increment`、`decrement`、`escape`、`magicTap` は標準の操作で、書くと既定の動作の代わりに `onAccessibilityAction` を呼びます。標準の `activate`、`increment`、`decrement` はすべての OS で届きます。`increment` と `decrement` は、Web ではスライダーだけで届きます。それ以外の名前の操作は、右の OS で選べます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `{ name: string; label?: string }[]` | なし | iOS、Android、macOS |

### `accessibilityElementsHidden`

`aria-hidden` と同じです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `accessibilityHint`

`aria-description` と同じです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `accessibilityLabel`

`aria-label` と同じです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `accessibilityLabelledBy`

`aria-labelledby` と同じです。配列でも書けます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string \| string[]` | なし | すべて |

### `accessibilityLanguage`

`lang` と同じです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | iOS、Android、Windows、Linux、Web |

### `accessibilityLiveRegion`

`aria-live` と同じです。`none` は `off` にあたります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"none" \| "polite" \| "assertive"` | `"none"` | すべて |

### `accessibilityOrder`

中の要素を読む順です。`id` を並べます。書かなかった要素は読みません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string[]` | 表示の順 | すべて |

### `accessibilityRole`

`role` と同じです。React Native の `adjustable`、`header`、`image`、`imagebutton`、`keyboardkey`、`tabbar`、`togglebutton` も使えます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `AccessibilityRole` | なし | すべて |

### `accessibilityState`

`aria-disabled`、`aria-selected`、`aria-checked`、`aria-busy`、`aria-expanded` をまとめて書きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `{ disabled?: boolean; selected?: boolean; checked?: boolean \| "mixed"; busy?: boolean; expanded?: boolean }` | なし | すべて |

### `accessibilityValue`

`aria-valuemin`、`aria-valuemax`、`aria-valuenow`、`aria-valuetext` をまとめて書きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `{ min?: number; max?: number; now?: number; text?: string }` | なし | すべて |

### `accessibilityViewIsModal`

`aria-modal` と同じです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `accessible`

`true` は、中の文字をまとめて一つの要素として読ませます。`false` は、この要素だけを読み上げから外します。中の要素は読みます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | ボタンや文字など、役割のある要素だけ読む | すべて |

### `aria-busy`

内容を更新している途中かを伝えます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | iOS、Android、Windows、Linux、Web |

### `aria-checked`

チェックの状態です。`mixed` は一部だけを表します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean \| "mixed"` | なし | すべて |

### `aria-description`

名前の後に読む補足です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `aria-disabled`

操作できないことだけを伝えます。操作も止めるときは `disabled` を使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `disabled` の値 | すべて |

### `aria-expanded`

開いているかを伝えます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | なし | すべて |

### `aria-hidden`

この要素と中の要素を、読み上げから外します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `aria-label`

読み上げる名前です。アイコンだけのボタンには必ず付けます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | 中の文字 | すべて |

### `aria-labelledby`

読み上げる名前にする要素の `id` です。空白で区切って複数を書けます。`aria-label` があれば `aria-label` を使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `aria-level`

見出しの深さです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `2` | すべて |

### `aria-live`

内容が変わったときの読み上げ方です。`polite` は今の読み上げの後、`assertive` はすぐに読みます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"off" \| "polite" \| "assertive"` | `"off"` | すべて |

### `aria-modal`

兄弟の要素を読み上げから外し、この中だけを読ませます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

### `aria-pressed`

押し込んだままになるボタンの状態です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | なし | すべて |

### `aria-selected`

選んでいるかを伝えます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | なし | すべて |

### `aria-valuemax`

値の上限です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `100` | すべて |

### `aria-valuemin`

値の下限です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | `0` | すべて |

### `aria-valuenow`

今の値です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `aria-valuetext`

今の値を読む言葉です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `importantForAccessibility`

`yes` は `accessible`、`no` は `accessible={false}`、`no-hide-descendants` は `aria-hidden` と同じです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"auto" \| "yes" \| "no" \| "no-hide-descendants"` | `"auto"` | すべて |

### `lang`

読み上げる言語です(`ja-JP` など)。中の要素にも効きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | 端末の言語 | iOS、Android、Windows、Linux、Web |

### `onAccessibilityAction`

`accessibilityActions` の操作が選ばれたときに呼びます。`event.nativeEvent.actionName` に名前が入ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: AccessibilityActionEvent) => void` | なし | iOS、Android、macOS |

### `onAccessibilityEscape`

VoiceOver の「閉じる」の操作(2本の指で Z を書く)で呼びます。中の要素での操作も受け取ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | iOS |

### `onAccessibilityTap`

支援技術で押したときに呼びます。書くと、代わりに `onPress` を呼びません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `onMagicTap`

VoiceOver の、2本の指のダブルタップで呼びます。中の要素での操作も受け取ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | iOS |

### `role`

支援技術に伝える役割です。`list` のような入れ物の役割は、`aria-label` か `aria-labelledby` があるときだけ伝えます。

使える値: button、link、checkbox、radio、switch、tab、slider、heading、img、progressbar、dialog、alertdialog、tablist、radiogroup、alert、status、combobox、grid、group、list、listitem、menu、menubar、menuitem、search、spinbutton、summary、table、timer、toolbar、tree、treeitem、none

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Role` | 部品の役割 | すべて |

## 指の操作の受け持ち

### `onMoveShouldSetResponder`

指が動くたびに、この要素が受け持つかを返します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => boolean` | `false` | すべて |

### `onMoveShouldSetResponderCapture`

`onMoveShouldSetResponder` と同じ問いを、外側の要素から先に尋ねます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => boolean` | `false` | すべて |

### `onResponderEnd`

受け持つ間に、指が1本離れたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onResponderGrant`

受け持ち始めたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onResponderMove`

受け持つ間に、指が動いたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onResponderReject`

ほかの要素が譲らず、受け持てなかったときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onResponderRelease`

すべての指が離れたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onResponderStart`

受け持つ間に、指が触れたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onResponderTerminate`

ほかの要素か OS に操作を取られたときに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => void` | なし | すべて |

### `onResponderTerminationRequest`

ほかの要素が受け持とうとしたときに、譲るかを返します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => boolean` | `true` | すべて |

### `onStartShouldSetResponder`

触れたときに、この要素が操作を受け持つかを返します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => boolean` | `false` | すべて |

### `onStartShouldSetResponderCapture`

`onStartShouldSetResponder` と同じ問いを、外側の要素から先に尋ねます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: PointerEvent) => boolean` | `false` | すべて |

## 指の操作の受け持ちの流れ

1. 指が触れるか動くと、`...Capture` を外側の要素から、次に `Capture` の付かない関数を内側の要素から順に呼びます。
2. 最初に `true` を返した要素が受け持ち、`onResponderGrant` を呼びます。
3. 受け持つ間、その指ではスクロールしません。`onResponderMove` などで動きを受け取ります。
4. 外側の要素が後から `true` を返すと、`onResponderTerminationRequest` で譲るかを尋ねます。

イベントの `nativeEvent` には、React Native と同じ名前の `locationX`、`locationY`、`pageX`、`pageY`、`touches`、`changedTouches`、`identifier`、`timestamp` があります。

## ref の操作

| 操作 | 内容 |
|---|---|
| `focus()` | フォーカスを移します。`focusable` か、操作できる要素だけが受け取ります |
| `blur()` | フォーカスを外します |
| `measure((x, y, width, height, pageX, pageY) => {})` | 親からの位置、大きさ、画面の左上からの位置を調べます |
| `measureInWindow((x, y, width, height) => {})` | 画面の左上からの位置と大きさを調べます |
| `measureLayout(relativeTo, (x, y, width, height) => {})` | ほかの要素からの位置と大きさを調べます |

使い方は [ref](ref.md) を参照してください。

## React Native との違い

- 次の属性はありません。どれも、React Native が OS の部品を1つずつ作るために必要な調整です。Ruvo は1つの面にまとめて描くので、指定しても変わるものがありません。`collapsable`、`collapsableChildren`、`needsOffscreenAlphaCompositing`、`removeClippedSubviews`、`renderToHardwareTextureAndroid`、`shouldRasterizeIOS`
- `accessibilityIgnoresInvertColors`、`accessibilityLargeContentTitle`、`accessibilityShowsLargeContentViewer`、`accessibilityRespondsToUserInteraction` はまだありません。
- `accessibilityOrder` に書かなかった要素は読みません。
- `role` の `scrollbar`、`tabpanel` などここにない値は、役割がないものとして扱います。
- 支援技術での確認は、まだ行っていません。
