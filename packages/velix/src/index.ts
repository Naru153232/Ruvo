// velix の公開窓口。通常の画面だけを使う場合は compiler が core を直接参照する。
export * from "velix/core";
export { OS, Platform } from "velix/environment";
export type { PlatformChoices, PlatformName } from "velix/environment";
export { animate, spring } from "velix/animation";
export type { AnimationHandle, AnimationOptions, Easing, SpringOptions } from "velix/animation";
export {
	Column,
	Container,
	Divider,
	Grid,
	List,
	Row,
	SafeAreaView,
	ScrollView,
	Spacer,
	Stack,
} from "velix/layout";
export type { GridProps, ListProps } from "velix/layout";
export type { Edge, SafeAreaViewProps } from "velix/layout";
export { Canvas } from "velix/canvas";
export type {
	CanvasCircle,
	CanvasCommand,
	CanvasImage,
	CanvasLine,
	CanvasLinearGradient,
	CanvasPaint,
	CanvasPath,
	CanvasPolygon,
	CanvasProps,
	CanvasRadialGradient,
	CanvasRect,
	CanvasStop,
	CanvasText,
} from "velix/canvas";
export { Checkbox, Icon, Progress, Radio, Skeleton, Slider, Spinner, Switch } from "velix/controls";
export type { IconProps, ProgressProps, SkeletonProps, SliderProps, ToggleProps } from "velix/controls";
export { ContextMenu } from "velix/context-menu";
export type { ContextMenuItem, ContextMenuProps } from "velix/context-menu";
export { Dialog, Drawer, Modal, Sheet } from "velix/overlay";
export type { DrawerProps, ModalProps } from "velix/overlay";
export { DatePicker, Select, Tabs, TimePicker } from "velix/picker";
export type {
	DatePickerProps,
	Option,
	SelectProps,
	TabsProps,
	TimePickerProps,
} from "velix/picker";
export { VirtualList } from "velix/list";
export type { VirtualListProps } from "velix/list";
export { createForm } from "velix/form";
export type { Form, FormErrors, FormOptions } from "velix/form";
export { createI18n, systemLocale } from "velix/i18n";
export { localeDirection } from "velix/locale";
export type { I18n, I18nOptions, Messages, Plural } from "velix/i18n";
export { createTheme } from "velix/theme";
export type { Theme, ThemeMode } from "velix/theme";
export { useResource } from "velix/resource";
export type { LoadSignal, Resource } from "velix/resource";
export { createResource, lazy } from "velix/suspense";
export type { LazyComponent, ResourceCache } from "velix/suspense";
export { persisted } from "velix/persisted";
export type { Persisted } from "velix/persisted";
export { alertDialog, confirmDialog, FeedbackHost, showToast } from "velix/feedback";
export type { AlertOptions, ConfirmOptions, ToastOptions } from "velix/feedback";
export { Linking } from "velix/linking";
export { openDatabase } from "velix/database";
export type { Database, Query, Row as DatabaseRow, Table } from "velix/database";
export { RefreshView } from "velix/refresh";
export type { RefreshViewProps } from "velix/refresh";
