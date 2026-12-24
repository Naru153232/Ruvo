// 画面を描くための基本 API。SDK は特定の JS エンジン、DOM、Node に依存しない。
import type { Component, ElementProps } from "velix/jsx-runtime";

export { __velixStart, getViewport, onAppEvent, render, useViewport } from "velix/app";
export { createElement, ErrorBoundary, Fragment, memo, Suspense } from "velix/jsx-runtime";
export type {
	Child,
	ClickEvent,
	Component,
	ElementHandle,
	ElementRef,
	ErrorBoundaryProps,
	FocusEvent,
	GestureEvent,
	InputEvent,
	Key,
	KeyEvent,
	PointerEvent,
	Role,
	ScrollEvent,
	Style,
	SuspenseProps,
	VNode,
} from "velix/jsx-runtime";
export type { AppEvent, Fold, Insets, State, Viewport } from "velix/runtime";
export { batch } from "velix/runtime";
export { computed } from "velix/state";
export type { Computed } from "velix/reactive";
export {
	createContext,
	effect,
	state,
	useCallback,
	useContext,
	useEffect,
	useMemo,
	useReducer,
	useRef,
	useState,
} from "velix/state";
export type { Context } from "velix/state";

/** Engine が描く要素。コンポーネントとして使う。 */
/** 子要素を並べる箱。`div` に当たる。 */
export const View = "view" as unknown as Component<ElementProps["view"]>;
/** 文字を表示する。 */
export const Text = "text" as unknown as Component<ElementProps["text"]>;
/** 押せる部品。`onPress` を受け取る。 */
export const Button = "button" as unknown as Component<ElementProps["button"]>;
/** 1行の入力欄。入力は `onChange` の `event.value` で受け取る。 */
export const Input = "input" as unknown as Component<ElementProps["input"]>;
/** 複数行の入力欄。入力は `onChange` の `event.value` で受け取る。 */
export const TextArea = "textarea" as unknown as Component<ElementProps["textarea"]>;
/** 画像。`src` には import した画像を渡し、内容を `alt` で伝える。 */
export const Image = "image" as unknown as Component<ElementProps["image"]>;
