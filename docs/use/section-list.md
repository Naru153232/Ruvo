# SectionList

見出しで区切った長い一覧です。[VirtualList](virtual-list.md) の props を使えます(`data`、`numColumns`、`stickyHeaderIndices`、`onViewableItemsChanged` を除く)。

```tsx
import { SectionList, Text } from "ruvo";

<SectionList
	sections={[{ title: "果物", data: ["りんご", "みかん"] }]}
	renderSectionHeader={(section) => <Text>{section.title}</Text>}
	renderItem={(item) => <Text>{item}</Text>}
/>;
```

## 高さと行の大きさを CSS で決める

[VirtualList](virtual-list.md#高さと行の大きさを-css-で決める) と同じです。`height` と `itemSize` を省いても、CSS の class や親で決まった高さを実測して仮想化します。見出しと行の大きさは、それぞれの中身の CSS で決まります。

## Props

### `ItemSeparatorComponent`

同じ区画の行と行の間に置きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `ListPart` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `SectionSeparatorComponent`

区画と区画の間に置きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `ListPart` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `keyExtractor`

区画の中の行を見分ける値です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(item: T, index: number) => Key` | 位置 | iOS、Android、macOS、Windows、Linux、Web |

### `renderItem`

1 行分を作ります。区画の `renderItem` が勝ちます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(item: T, index: number, section) => Child` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `renderSectionFooter`

区画の末尾を作ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(section) => Child` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `renderSectionHeader`

区画の見出しを作ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(section) => Child` | なし | iOS、Android、macOS、Windows、Linux、Web |

### `sections`

区画の一覧です。区画は `data`、`key`、`title`、`renderItem` を持ちます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Section<T>[]` | 必須 | iOS、Android、macOS、Windows、Linux、Web |

### `stickySectionHeadersEnabled`

見出しを端に残します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | iOS、Android、macOS、Windows、Linux、Web |

## ref の操作

### `scrollToLocation({ sectionIndex, itemIndex, animated, viewPosition, viewOffset })`

区画の中の行へ移ります。`itemIndex` を省くと見出しへ移ります。

## React Native との違い

- `renderItem` は `(item, index, section)`、`renderSectionHeader` と `renderSectionFooter` は `(section)` を受け取ります。
- `stickySectionHeadersEnabled` は全 OS で既定が `true` です。次の見出しは前の見出しを押し出さず、上に重なります。
