// 画面を描くための基本 API。SDK は特定の JS エンジン、DOM、Node に依存しない。
import type { Component, ElementProps } from "velix/jsx-runtime";

export { __velixStart, getViewport, onAppEvent, render, useViewport } from "velix/app";
export { createElement, ErrorBoundary, Fragment } from "velix/jsx-runtime";
export type {
	Child,
	ClickEvent,
	Component,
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
	VNode,
} from "velix/jsx-runtime";
export type { AppEvent, Fold, Insets, State, Viewport } from "velix/runtime";
export { batch } from "velix/runtime";
export { computed } from "velix/state";
export type { Computed } from "velix/reactive";
export { effect, state, useEffect, useState } from "velix/state";

/** Engine が描く要素。コンポーネントとして使う。 */
export const View = "view" as unknown as Component<ElementProps["view"]>;
export const Text = "text" as unknown as Component<ElementProps["text"]>;
export const Button = "button" as unknown as Component<ElementProps["button"]>;
export const Input = "input" as unknown as Component<ElementProps["input"]>;
export const TextArea = "textarea" as unknown as Component<ElementProps["textarea"]>;
export const Image = "image" as unknown as Component<ElementProps["image"]>;
