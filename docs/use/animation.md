# 動きを付ける

`Animated` で子を包むと、出るとき、消えるとき、表示している間の動きを付けられます。動きは Engine が描くときに計算するので、毎フレームの JavaScript はありません。

```tsx
import { Animated, Button, Text, View, state } from "ruvo";

/** ボタンで、お知らせを出し入れする。 */
export default function App() {
	const open = state(false);

	return (
		<View>
			<Button onPress={() => (open.value = !open.value)}>切り替え</Button>
			<Animated visible={open.value} animation="fade_from_bottom">
				<Text>保存しました</Text>
			</Animated>
		</View>
	);
}
```

| 属性 | 内容 |
|---|---|
| `visible` | `false` にすると、消える動きの後に取り除く。既定は `true` |
| `animation` | `fade` (既定)、`fade_from_top` `fade_from_bottom` `fade_from_left` `fade_from_right`、`slide_from_top` `slide_from_bottom` `slide_from_left` `slide_from_right`、`zoom`、`pop`、`flip`、`none` |
| `exit` | 消えるときだけ別の動きにする |
| `effect` | `pulse` `blink` `bounce` `shake` `swing` `spin` |
| `duration` | 1回の時間 (ミリ秒)。指定すると CSS の `animation-duration` より優先する |
| `delay` | 出るまでの時間。順に出すときは `delay={index * 50}`。消える動きの遅れは CSS で指定する |
| `repeat` | `effect` の回数。省略すると繰り返し続ける |
| `onDismiss` | 取り除いた後に呼ぶ |

```tsx
<Animated effect={failed.value ? "shake" : undefined} repeat={1}>
	<Input value={name.value} onChange={(next) => (name.value = next)} />
</Animated>
```

- 位置や色などを値で動かすときは、`animate` と `spring` を使います。
- `effect` を指定している間は、出る動きの代わりになります。両方を続けて見せるときは、`Animated` を重ねます。
- OS の「視差効果を減らす」が有効なときは動きを省き、`visible={false}` で子をすぐに取り除きます。退場中に設定を有効にした場合も、残り時間を待たずに `onDismiss` を呼びます。
- 軽くするため、動かすのは位置、大きさ、回転、透明度だけです。

## 部品の動きを CSS で変える

Ruvo が描く部品の動きは、すべて CSS の `transition` と `animation` です。アプリの CSS は詳細度に関係なく既定の指定より優先するので、部品のクラスを書けば、速さ、緩急 (`animation-timing-function` と `transition-timing-function`)、遅れ、独自の `@keyframes`、無効化 (`animation: none` と `transition: none`) を指定できます。

```css
@keyframes panel-in {
	from { transform: translateY(40px); opacity: 0; }
}

@keyframes panel-out {
	to { transform: translateY(40px); opacity: 0; }
}

/* 出るとき */
.ruvo-animate-fade > .ruvo-dialog-panel { animation: panel-in 0.4s ease-out 0.1s backwards; }
/* 消えるとき */
.ruvo-leaving.ruvo-animate-fade > .ruvo-dialog-panel { animation: panel-out 0.3s ease-in forwards; }

/* 回転を遅くし、棒の伸びはすぐに反映する */
.ruvo-spinner { animation-duration: 2s; }
.ruvo-progress-bar { transition: none; }
```

**消える動きは別に書きます。** 出るときのセレクターだけを書くと、消えるときの既定の指定にも勝つため、消える動きがなくなります。消える間は `ruvo-leaving` が付くので、`animation-fill-mode` を `forwards` にして書きます。

| 部品 | 出る・動くとき | 消えるとき |
|---|---|---|
| `Modal` `Dialog` (`fade`) | `.ruvo-animate-fade`、`.ruvo-animate-fade > .ruvo-dialog-panel` | 先頭に `.ruvo-leaving` を足す |
| `Sheet` `Drawer` (`slide`) | `.ruvo-animate-slide` (背景)、`.ruvo-animate-slide > .ruvo-panel`、`> .ruvo-drawer-panel`、`> .ruvo-drawer-right-panel` | 先頭に `.ruvo-leaving` を足す |
| `BottomSheet` | `.ruvo-bottom-sheet-overlay` (背景)、`.ruvo-bottom-sheet` (`animation` と、高さと位置の `transition`) | `.ruvo-bottom-sheet-overlay.ruvo-leaving`、`.ruvo-leaving > .ruvo-bottom-sheet` |
| 通知 (`showToast`) | `.ruvo-toast`、`.ruvo-toast-top`、`.ruvo-toast-center` | `.ruvo-toast.ruvo-leaving` など |
| `Popover` と、それで開く日付や色の面 | `.ruvo-popover`、`.ruvo-popover-arrow` | `.ruvo-leaving > .ruvo-popover`、`.ruvo-leaving > .ruvo-popover-arrow` |
| `Tooltip` | `.ruvo-tooltip` | `.ruvo-tooltip.ruvo-leaving` |
| `ContextMenu` `MenuButton` `Select` のメニュー | `.ruvo-menu-panel`、`.ruvo-menu-preview` | `.ruvo-leaving > .ruvo-menu-panel`、`.ruvo-leaving > .ruvo-menu-preview`、`.ruvo-leaving > .ruvo-menu-stack` |
| `ComboBox` の候補 | `.ruvo-combo-list` | `.ruvo-combo-list.ruvo-leaving` (既定の動きはなく、すぐに消える) |
| `Accordion` | `.ruvo-accordion-body`、`.ruvo-accordion-mark` | `.ruvo-accordion-body.ruvo-leaving` |
| `Animated` | `.ruvo-enter` `.ruvo-enter-名前`、`.ruvo-effect-名前` | `.ruvo-exit` `.ruvo-exit-名前` |
| `SplashView` | `.ruvo-enter-名前` | `.ruvo-splash.ruvo-leaving`、`.ruvo-exit-名前` |
| `Router` の画面 | [画面の動き](screen-animation.md) のクラス。指で戻した後は下の変数 | `.ruvo-screen-名前.ruvo-leaving` |
| [タブの内容](tab.md#前の内容の退場) | 項目の `animation` を指定すると `.ruvo-tab-shift-next`、`.ruvo-tab-shift-previous`、`.ruvo-screen-名前` | `.ruvo-tab-pane.ruvo-tab-leaving` (Router と併用しても同じ。`display` も指定する) |
| `Tab.View` `BottomTab` の項目 | `.ruvo-top-tab`、`.ruvo-bottom-tab` | |
| `Progress` `Gauge` `Spinner` と輪 | `.ruvo-progress-bar`、`.ruvo-progress-indeterminate`、`.ruvo-gauge-fill`、`.ruvo-spinner`、`.ruvo-ring-indeterminate` | |
| `Skeleton` | `.ruvo-skeleton` | |
| `Switch` `Checkbox` `Radio` | `.ruvo-switch-mark`、`.ruvo-switch-space`、`.ruvo-checkbox-knob`、`.ruvo-radio-mark`、`.ruvo-radio-knob` | |
| 区切り、増減、ページの点、`Chip` | `.ruvo-segments-thumb`、`.ruvo-stepper-button`、`.ruvo-page-dot`、`.ruvo-chip` | |
| [TreeView](tree-view.md#閉じるときの動き) | `.ruvo-tree > .ruvo-tree-enter`、`.ruvo-tree-appear > .ruvo-virtual-list`、`.ruvo-tree-mark` | `.ruvo-tree-row.ruvo-leaving` (100 行を超えても使用可能。省略するとすぐに消える) |
| `ReorderableList` | `.ruvo-reorder-row` | |
| `SwipeActions` | `.ruvo-swipe-moving` (指を離した後) | |
| `TouchableOpacity` と反応するガラス | `.ruvo-touchable-opacity`、`.ruvo-glass-interactive` | |
| `Select` の一覧の行 | `.ruvo-select-option` | |
| バッジと `FloatingButton` | `.ruvo-badge`、`.ruvo-bottom-badge`、`.ruvo-top-badge`、`.ruvo-fab` | |

### CSS の動きではない時間

Ruvo が描くスクロールバーとキャレットは、変数で速さを変えます。変数は子孫に引き継がれるので、画面の根にまとめて書けます。

| 変数 | 既定値 | 内容 |
|---|---|---|
| `--ruvo-scrollbar-fade-delay` | `800ms` | スクロールが止まってから、消え始めるまで |
| `--ruvo-scrollbar-fade-duration` | `250ms` | 消え始めてから、見えなくなるまで。`0` は薄くせずに消す |
| `--ruvo-caret-blink-duration` | `530ms` | キャレットが点いている時間と、消えている時間。`0` は点けたままにする |

```css
.app {
	--ruvo-scrollbar-fade-duration: 0ms;
	--ruvo-caret-blink-duration: 0;
}
```

- 時間は `ms` か `s` で書きます。読めない値と負の値は既定値になります。50 ms より短い点滅は 50 ms になります。
- Web でブラウザに任せたスクロールのバーは、ブラウザの設定に従います。

### 指で戻した画面

指で戻した画面の残りの動きは、変数で指定します。

```css
.ruvo-router {
	--ruvo-screen-settle-duration: 350ms;
	--ruvo-screen-settle-easing: cubic-bezier(0.32, 0.72, 0, 1);
	--ruvo-screen-settle-delay: 0ms;
}
```

### 動きを変えるときの注意

- OS が描く部品と OS が動かす表示には、CSS の動きが効きません。`native={false}` で Ruvo の描画にします。iOS の `Modal` `Dialog` `Drawer` `Sheet` は、`animationType` を既定と違う値にしても Ruvo が描きます。iOS の画面の移り変わりは、`animationDuration` か独自のクラス名を指定すると Ruvo が動かします。
- 持ち上げた行 (`.ruvo-reorder-lifted`)、OS が回す Spinner (`.ruvo-spinner-still`)、OS のシートに載せた面 (`.ruvo-bottom-sheet-system`)、背景を暗くしないシート (`.ruvo-bottom-sheet-clear`) では、動きを必ず止めます。`.ruvo-reorder-row` や `.ruvo-spinner` の動きを変えても、停止は変わりません。`:not()` で状態を除く必要はありません。停止した状態も動かすときだけ、その状態のクラスに `!important` を付けて指定します。
- `duration` や `animationDuration` の属性を指定すると、その時間は CSS より優先します。
- OS の「視差効果を減らす」が有効なときは、CSS の動きを省きます。

### 閉じる動きが終わるまで残す

部品は、CSS で変えた長さや遅れも含めて、閉じる動きが終わるまで残ってから `onDismiss` を呼びます。面の中の長い動きも待ちます。繰り返し続ける動きと一時停止した動きは待ちません。終了の通知が来ない場合は、既定の長さに 10 秒 (画面の移り変わりは 3 秒) を足した時間で打ち切ります。終了を通知できない古いホストでは、既定の長さだけを待ちます。

自分の部品でも、`onAnimationEnd` `onAnimationCancel` `onTransitionEnd` `onTransitionCancel` で要素自身の動きの終わりを受け取れます。子孫を含めたすべての動きを待つには、`data-ruvo-motion-end` に依頼のたびに新しい正の整数を付け、`onMotionEnd` で受け取ります。古いホストには通知がないので、時間で打ち切る代わりの処理も書きます。

## React Native 互換の `Animated`

`ruvo/rn-animated` の `Animated.timing` や `Animated.spring` は、`animate` と同じフレーム予約を使います。

- 値を見せていた部品がすべて消えると、その値の動きは止まり、`start` の callback に `finished: false` が届きます。`addListener` だけで受け取る値や、部品を作る前に動かし始めた値は止めません。
- OS の「視差効果を減らす」が有効なときは、`timing` と `spring` はすぐに終点になります。`loop` は 1 回で終わります。
- 画面が背面にある間は進みません。
- `spring` の `stiffness`、`damping`、`mass` が 0 以下なら例外になります。計算が数値でなくなった場合は終点で終わります。
