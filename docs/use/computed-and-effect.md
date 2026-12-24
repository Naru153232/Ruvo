# computed、effect、batch

`state` から派生する値と、値の変化に反応する処理を書くための道具です。

## computed（計算された値）

```tsx
import { state, computed } from "velix";

const count = state(3);
const doubled = computed(() => count.value * 2);
```

- `doubled.value` で読みます。読み取り専用です。
- 元の `state` が変わると、自動で計算し直します。

## effect（副作用）

```tsx
import { state, effect } from "velix";

const count = state(0);
const stop = effect(() => {
	console.log("現在の値", count.value);
});
```

- 読んでいる `state` が変わると、もう一度実行します。
- 戻り値の関数を呼ぶと、購読を止めます。
- 関数の中で返す関数は、再実行の前と停止のときに呼ばれます。

コンポーネントの中では、`useEffect` を使います。依存配列は不要です。

```tsx
function Profile(props: { id: number }) {
	const count = state(0);

	useEffect(() => {
		console.log(props.id, count.value);
	});

	return <Text>{count.value}</Text>;
}
```

- 関数の中で読んだ `state` と `computed` を自動で追跡し、値が変わると再実行します。
- 関数が参照する属性やローカル変数(`useState` の値を含む)は、コンパイラが一覧にします。再描画でどれかが変わると再実行します。
- 描画のたびに作り直すオブジェクトや関数を参照すると、描画のたびに再実行します。後の行で宣言する値を参照する場合も同じです。
- 依存配列を渡すと、その値が変わったときだけ再実行し、中の読み取りは追跡しません。`[]` は最初の 1 回だけです。
- `useEffect` は `velix` から名前で取り込んでください(別名も使えます)。

## batch（まとめて更新）

```tsx
import { batch, state } from "velix";

const x = state(0);
const y = state(0);

batch(() => {
	x.value = 10;
	y.value = 20;
});
```

- 複数の変更を一度にまとめて、画面の更新を 1 回にします。

## 関連

- 基本の `state` は [state](state.md) を参照してください。

## 対応状況

対応する環境は [プラットフォーム対応表](../platform-support.md) を参照してください。
