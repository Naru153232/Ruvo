# 部品の中の見た目を変える

部品の中のつまみ、帯、見出し、アイコンなどは、`classNames` か `styles` に部分の名前を書いて変えます。指定は部品が決めた見た目より優先します。

```tsx
import { Slider, Spinner, Switch } from "ruvo";
import styles from "./App.module.css";

<Slider
	value={40}
	classNames={{ thumb: styles.thumb }}
	styles={{ track: { height: 10, borderRadius: 5 }, fill: { background: "#16a34a" } }}
/>;

<Switch checked={true} styles={{ mark: { width: 60 }, knob: { borderRadius: 6 } }} />;

<Spinner styles={{ ring: { opacity: 0.6 } }} />;
```

全部の場所で同じ見た目にするときは、かっこ内のクラス名を CSS に書きます。

```css
.ruvo-slider-thumb {
	width: 28px;
	height: 28px;
}
```

- `classNames` や `styles` を指定した部分は Ruvo が描きます。OS の部品の中には指定が届かないためです。CSS のクラス名だけで変えるときは、部品に `native={false}` を指定します。
- 部品の外側は、これまでどおり `className` と `style` で変えます。
- `Spinner` の弧、円の `Progress`、`Rating` の星のように線で描く部分の色は、部品の `color` か CSS の `color` で変えます。輪の下地の色は、CSS の変数 `--ruvo-track-color` で変えます。
- `Alert` や `showToast` のように関数で出すものは、`classNames` を指定できません。CSS に `.ruvo-toast`、`.ruvo-dialog-panel`、`.ruvo-action` などを書きます。Ruvo で背景を描くには、警告や操作の一覧は `native: false`、[短い通知](feedback.md)は `glass: false` を指定します。
- `Spinner`、`Rating`、円の `Progress` の大きさは、`size` などの部品の指定で変えます。CSS で広げても、描く線の大きさは変わりません。
- 入力欄の案内の文字と選んだ範囲は `::placeholder` と `::selection`、スクロールバーの色は `scrollbar-color` で変えます。[スタイル](styles.md) を見てください。
- `TimePicker`、`DatePicker`、`DateTimePicker` の指定は、Ruvo が描く暦、回す一覧、候補の一覧にも届きます。iOS で `display` を省略し、`trigger` や `band` だけを指定した場合、欄を Ruvo が描き、選択画面は iOS 標準のものを開きます。手動の一覧を開くには `native={false}` を指定します。
- `WheelPicker` の行の高さ (`.ruvo-wheel-item`) と全体の高さ (`.ruvo-wheel`) を変えると、中央の帯と止まる位置も合わせます。
- 指定はその部品の中だけに効きます。同じ部品を入れ子にしても、外側の指定は内側に届きません。

## 部分の一覧

| 部品 | 部分 (クラス名) |
|---|---|
| `Accordion` | `header` (`ruvo-accordion-header`)、`title` (`ruvo-accordion-title`)、`mark` (`ruvo-accordion-mark`)、`body` (`ruvo-accordion-body`) |
| `Avatar` | `image` (`ruvo-avatar-image`)、`text` (`ruvo-avatar-text`) |
| `Badge` | `badge` (`ruvo-badge`)、`text` (`ruvo-badge-text`) |
| `BottomSheet` | `overlay` (`ruvo-bottom-sheet-overlay`)、`grip` (`ruvo-bottom-sheet-grip`)、`handle` (`ruvo-bottom-sheet-handle`)、`body` (`ruvo-bottom-sheet-body`)、`content` (`ruvo-bottom-sheet-content`) |
| `BottomTabs`、`BottomTab.View` | `bar`、`tab`、`label`、`icon`、`badge`、`indicator`、`dock`、`accessory`、`search`、`compact`、`sidebar`、`sidebarHeader`、`sidebarFooter`、`section`（`ruvo-bottom-*`、例 `ruvo-bottom-sidebar-header`）、`content`（`ruvo-bottom-tabs-content`）、`customBar`（`ruvo-bottom-custom`） |
| `Chart` | `plot` (`ruvo-chart-plot`)、`legend` (`ruvo-chart-legend`)、`key` (`ruvo-chart-key`)、`swatch` (`ruvo-chart-swatch`)、`readout` (`ruvo-chart-readout`)、`empty` (`ruvo-chart-empty`) |
| `Checkbox` | `mark` (`ruvo-checkbox-mark`)、`knob` (`ruvo-checkbox-knob`) |
| `Chip` | `label` (`ruvo-chip-label`)、`remove` (`ruvo-chip-remove`) |
| `ColorPicker` | `well` (`ruvo-color-well`)、`panel` (`ruvo-color-panel`)、`swatches` (`ruvo-color-swatches`)、`swatch` (`ruvo-color-swatch`)、`slider` (`ruvo-color-slider`)、`track` (`ruvo-color-track`)、`hex` (`ruvo-color-hex`)、`popover` (`ruvo-popover`) |
| `ComboBox` | `field` (`ruvo-combo-field`)、`input` (`ruvo-combo-input`)、`toggle` (`ruvo-combo-toggle`)、`indicator` (`ruvo-combo-indicator`)、`list` (`ruvo-combo-list`)、`option` (`ruvo-combo-option`)、`selectedOption` (`ruvo-combo-selected`)、`activeOption` (`ruvo-combo-active`)、`label` (`ruvo-combo-label`)、`mark` (`ruvo-combo-mark`) |
| `ContextMenu` | `overlay` (`ruvo-menu-overlay`)、`panel` (`ruvo-menu-panel`)、`title` (`ruvo-menu-title`)、`item` (`ruvo-menu-item`)、`preview` (`ruvo-menu-preview`) |
| `DataTable` | `head` (`ruvo-table-head`)、`row` (`ruvo-table-row`)、`cell` (`ruvo-table-cell`)、`mark` (`ruvo-table-mark`)、`select` (`ruvo-table-select`) |
| `DateDisplay` | `head` (`ruvo-calendar-head`)、`title` (`ruvo-calendar-title`)、`turn` (`ruvo-calendar-turn`)、`weekday` (`ruvo-calendar-weekday`)、`week` (`ruvo-calendar-week`)、`day` (`ruvo-calendar-day`)、`trigger` (`ruvo-select-trigger`)、`overlay` (`ruvo-menu-overlay`)、`panel` (`ruvo-popover`)、`wheels` (`ruvo-wheels`)、`wheel` (`ruvo-wheel`)、`band` (`ruvo-wheel-band`)、`wheelList` (`ruvo-wheel-list`)、`item` (`ruvo-wheel-item`)、`list` (`ruvo-select-list`)、`option` (`ruvo-select-option`) |
| `DatePicker` | `head` (`ruvo-calendar-head`)、`title` (`ruvo-calendar-title`)、`turn` (`ruvo-calendar-turn`)、`weekday` (`ruvo-calendar-weekday`)、`week` (`ruvo-calendar-week`)、`day` (`ruvo-calendar-day`)、`trigger` (`ruvo-select-trigger`)、`overlay` (`ruvo-menu-overlay`)、`panel` (`ruvo-popover`)、`wheels` (`ruvo-wheels`)、`wheel` (`ruvo-wheel`)、`band` (`ruvo-wheel-band`)、`wheelList` (`ruvo-wheel-list`)、`item` (`ruvo-wheel-item`)、`list` (`ruvo-select-list`)、`option` (`ruvo-select-option`) |
| `DateTimePicker` | `head` (`ruvo-calendar-head`)、`title` (`ruvo-calendar-title`)、`turn` (`ruvo-calendar-turn`)、`weekday` (`ruvo-calendar-weekday`)、`week` (`ruvo-calendar-week`)、`day` (`ruvo-calendar-day`)、`trigger` (`ruvo-select-trigger`)、`overlay` (`ruvo-menu-overlay`)、`panel` (`ruvo-popover`)、`wheels` (`ruvo-wheels`)、`wheel` (`ruvo-wheel`)、`band` (`ruvo-wheel-band`)、`wheelList` (`ruvo-wheel-list`)、`item` (`ruvo-wheel-item`)、`list` (`ruvo-select-list`)、`option` (`ruvo-select-option`) |
| `Dialog` | `overlay` (`ruvo-dialog-overlay`)、`panel` (`ruvo-dialog-panel`) |
| `Drawer` | `overlay` (`ruvo-drawer-overlay`)、`panel` (`ruvo-drawer-panel`) |
| `EmptyState` | `icon` (`ruvo-empty-icon`)、`title` (`ruvo-empty-title`)、`description` (`ruvo-empty-description`)、`actions` (`ruvo-empty-actions`) |
| `FloatingButton` | `label` (`ruvo-fab-label`) |
| `FormSection` | `title` (`ruvo-section-title`)、`surface` (`ruvo-section-surface`)、`row` (`ruvo-section-row`)、`footer` (`ruvo-section-footer`) |
| `Gauge` | `dial` (`ruvo-gauge-dial`)、`fill` (`ruvo-gauge-fill`)、`value` (`ruvo-gauge-value`)、`label` (`ruvo-gauge-label`) |
| `GlassPanel` | `title` (`ruvo-glass-panel-title`)、`subtitle` (`ruvo-glass-panel-subtitle`) |
| `GroupBox` | `title` (`ruvo-group-box-title`) |
| `Label` | `icon` (`ruvo-label-icon`)、`title` (`ruvo-label-title`) |
| `LabeledContent` | `label` (`ruvo-labeled-label`)、`value` (`ruvo-labeled-value`) |
| `MenuButton` | `overlay` (`ruvo-menu-overlay`)、`panel` (`ruvo-menu-panel`)、`title` (`ruvo-menu-title`)、`item` (`ruvo-menu-item`) |
| `Markdown` | `heading`、`paragraph`、`link`、`code`、`pre`、`preHead`、`lang`、`copy`、`quote`、`list`、`item`、`marker`、`check`、`table`、`row`、`cell`、`rule`、`image` (クラス名は `ruvo-md-*`。`paragraph` は `ruvo-md-p`、`preHead` は `ruvo-md-pre-head`、`rule` は `ruvo-md-hr`) |
| `Modal` | `overlay` (`ruvo-modal-overlay`)、`panel` (`ruvo-modal-panel`) |
| `MultiDatePicker` | `head` (`ruvo-calendar-head`)、`title` (`ruvo-calendar-title`)、`turn` (`ruvo-calendar-turn`)、`weekday` (`ruvo-calendar-weekday`)、`week` (`ruvo-calendar-week`)、`day` (`ruvo-calendar-day`) |
| `Navigator` (`createNativeStackNavigator`) | `header` (`ruvo-native-stack-header`)、`title` (`ruvo-native-stack-title`)、`back` (`ruvo-native-stack-back`)、`chevron` (`ruvo-native-stack-chevron`)、`content` (`ruvo-native-stack-content`) |
| `PageControl` | `dot` (`ruvo-page-dot`) |
| `Popover` | `overlay` (`ruvo-menu-overlay`)、`panel` (`ruvo-popover`)、`arrow` (`ruvo-popover-arrow`) |
| `Pager` | `pages` (`ruvo-pager-pages`)、`page` (`ruvo-page`) |
| `Progress` | `bar` (`ruvo-progress-bar`)、`ring` (`ruvo-ring-canvas`) |
| `Radio` | `mark` (`ruvo-radio-mark`)、`knob` (`ruvo-radio-knob`) |
| `Rating` | `star` (`ruvo-rating-star`) |
| `RefreshView` | `indicator` (`ruvo-refresh-indicator`)、`content` (`ruvo-refresh-content`) |
| `ReorderableList` | `row` (`ruvo-reorder-row`)、`content` (`ruvo-reorder-content`)、`grip` (`ruvo-reorder-grip`)、`line` (`ruvo-reorder-line`) |
| `SearchBar` | `box` (`ruvo-search-box`)、`lens` (`ruvo-search-lens`)、`input` (`ruvo-search-input`)、`clear` (`ruvo-chip-remove`)、`cancel` (`ruvo-search-cancel`) |
| `SegmentedControl` | `segment` (`ruvo-segment`)、`label` (`ruvo-segment-label`)、`thumb` (`ruvo-segments-thumb`) |
| `Select` | `trigger` (`ruvo-select-trigger`)、`overlay` (`ruvo-menu-overlay`)、`list` (`ruvo-select-list`)、`option` (`ruvo-select-option`) |
| `Sheet` | `overlay` (`ruvo-sheet-overlay`)、`panel` (`ruvo-sheet-panel`) |
| `Slider` | `track` (`ruvo-slider-track`)、`fill` (`ruvo-slider-fill`)、`thumb` (`ruvo-slider-thumb`) |
| `Spinner` | `ring` (`ruvo-spinner-ring`) |
| `SplashView` | `icon` (`ruvo-splash-icon`)、`name` (`ruvo-splash-name`) |
| `SplitView` | `pane` (`ruvo-split-pane`)、`handle` (`ruvo-split-handle`)、`line` (`ruvo-split-line`)、`bar` (`ruvo-split-bar`)、`back` (`ruvo-split-back`) |
| `Stepper` | `button` (`ruvo-stepper-button`)、`line` (`ruvo-stepper-line`) |
| `SwipeActions` | `side` (`ruvo-swipe-side`)、`action` (`ruvo-swipe-action`)、`label` (`ruvo-swipe-label`)、`content` (`ruvo-swipe-content`) |
| `Switch` | `mark` (`ruvo-switch-mark`)、`knob` (`ruvo-switch-knob`) |
| `Tabs` (非推奨) | `list` (`ruvo-tab-list`)、`tab` (`ruvo-tab`)、`panel` (`ruvo-tab-panel`) |
| `Tab.View` | `bar` (`ruvo-top-bar`)、`tab` (`ruvo-top-tab`)、`icon` (`ruvo-top-icon`)、`badge` (`ruvo-top-badge`)、`content` (`ruvo-top-content`) |
| `TimePicker` | `trigger` (`ruvo-select-trigger`)、`overlay` (`ruvo-menu-overlay`)、`panel` (`ruvo-popover`)、`wheels` (`ruvo-wheels`)、`wheel` (`ruvo-wheel`)、`band` (`ruvo-wheel-band`)、`wheelList` (`ruvo-wheel-list`)、`item` (`ruvo-wheel-item`)、`list` (`ruvo-select-list`)、`option` (`ruvo-select-option`) |
| `Toolbar` | `top` (`ruvo-toolbar-top`)、`heading` (`ruvo-toolbar-heading`)、`content` (`ruvo-toolbar-content`)、`bottom` (`ruvo-toolbar-bottom`) |
| `Tooltip` | `bubble` (`ruvo-tooltip`) |
| `TreeView` | `row` (`ruvo-tree-row`)、`toggle` (`ruvo-tree-toggle`)、`mark` (`ruvo-tree-mark`)、`icon` (`ruvo-tree-icon`)、`label` (`ruvo-tree-label`) |
| `WheelPicker` | `band` (`ruvo-wheel-band`)、`list` (`ruvo-wheel-list`)、`item` (`ruvo-wheel-item`) |
