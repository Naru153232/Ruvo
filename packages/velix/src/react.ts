// npm の部品が `react` から読む名前を、Velix の機能で用意する。React の実装は含まない。
// 対象はアイコンのように SVG とフックだけで作られた部品で、DOM とクラスの部品は動かない。
import { createElement as createNode, Fragment, jsx, Suspense } from "velix/jsx-runtime";
import type { Child, Component, ElementProps, Key, Style, VNode } from "velix/jsx-runtime";
import * as hooks from "velix/state";
import { lazy } from "velix/suspense";
import type { Context as VelixContext } from "velix/state";

export { Fragment, jsx, jsxs, Suspense } from "velix/jsx-runtime";
export { lazy };
export type { Key } from "velix/jsx-runtime";
export {
	useCallback,
	useContext,
	useEffect,
	useEffect as useLayoutEffect,
	useMemo,
	useReducer,
	useRef,
	useState,
} from "velix/state";

// 部品の型定義が参照する名前。DOM の要素を指す型引数は使わない。
export type ReactNode = Child;
export type ReactElement = VNode;
export type ComponentType<P = {}> = Component<P>;
export type FunctionComponent<P = {}> = Component<P>;
export type FC<P = {}> = Component<P>;
export type ForwardRefExoticComponent<P> = Component<P> & { displayName?: string };
export type ElementType<P = any> = string | Component<P>;
export type Ref<T> = { current: T | null } | ((value: T | null) => void) | null;
export type ForwardedRef<T> = Ref<T>;
export type RefObject<T> = { current: T };
export type RefAttributes<T> = { key?: Key; ref?: Ref<T> };
export type PropsWithChildren<P = {}> = P & { children?: Child };
export type PropsWithoutRef<P> = Omit<P, "ref">;
export type CSSProperties = Exclude<Style, string>;
export type SVGAttributes<T> = ElementProps["svg"] & { ref?: Ref<T> };
export type SVGProps<T> = SVGAttributes<T>;
export type HTMLAttributes<T> = ElementProps["view"] & { ref?: Ref<T> };
export type ComponentProps<T> = T extends Component<infer P> ? P
	: T extends keyof ElementProps ? ElementProps[T] : any;
export type ComponentPropsWithoutRef<T> = ComponentProps<T>;

/** `Consumer` は、読んだ値を子の関数に渡す。 */
export type Context<T> = VelixContext<T> & {
	Consumer: Component<{ children: (value: T) => Child }>;
	displayName?: string;
};

/** 要素を作る。`ref` が指す DOM の要素はないので、`svg` などの組み込み要素には渡さない。 */
export function createElement(
	type: ElementType,
	props?: Record<string, any> | null,
	...children: unknown[]
): VNode {
	const node = createNode(type, props ?? null, ...(children as Child[]));

	// npm の SVG の部品が渡す `ref` は、DOM の要素を前提にするので渡さない。
	if (type === "svg") {
		delete node.props.ref;
	}

	return node;
}

/** `createElement` の短い名前。Preact 向けの部品が使う。 */
export const h: typeof createElement = createElement;

/** 開発用の変換が呼ぶ `jsx`。位置の情報は使わない。 */
export function jsxDEV(type: VNode["type"], props: Record<string, any>, key?: Key): VNode {
	return jsx(type, props, key);
}

/** `ref` を 2 番目の引数で受け取る部品を作る。 */
export function forwardRef<T, P = {}>(
	render: (props: P, ref: Ref<T>) => Child,
): ForwardRefExoticComponent<P & RefAttributes<T>> {
	return (props: P & RefAttributes<T>) => {
		const { ref = null, ...rest } = props as unknown as { ref?: Ref<T> };

		return render(rest as unknown as P, ref);
	};
}

/** Velix は変わった範囲だけを評価するので、部品をそのまま返す。 */
export function memo<P>(component: Component<P>): Component<P> {
	return component;
}

/** 部品の間で値を届ける入れ物を作る。 */
export function createContext<T>(defaultValue: T): Context<T> {
	const context = hooks.createContext(defaultValue) as Context<T>;

	context.Consumer = (props) => props.children(hooks.useContext(context));

	return context;
}

/** 次に `useId` へ渡す番号。 */
let nextId = 0;

/** 描画をまたいで変わらない、重ならない名前を返す。 */
export function useId(): string {
	return hooks.useState(() => `velix-${nextId++}`)[0];
}

/** 要素かを調べる。 */
export function isValidElement(value: unknown): value is VNode {
	return typeof value === "object" && value !== null && "type" in value && "props" in value;
}

/** 属性と子を差し替えた要素を作る。 */
export function cloneElement(
	node: VNode,
	props?: Record<string, any> | null,
	...children: unknown[]
): VNode {
	return createElement(node.type, { key: node.key, ...node.props, ...props }, ...children);
}

/** 子を、空のものを除いた一列の配列にする。 */
export function toChildArray(children: Child): Child[] {
	if (Array.isArray(children)) {
		return children.flatMap((child) => toChildArray(child));
	}

	return children === null || children === undefined || typeof children === "boolean"
		? []
		: [children];
}

/** 子の一覧を扱う関数。 */
export const Children = {
	toArray: toChildArray,
	count: (children: Child): number => toChildArray(children).length,
	forEach: (children: Child, visit: (child: Child, index: number) => void): void =>
		toChildArray(children).forEach(visit),
	map: <T>(children: Child, convert: (child: Child, index: number) => T): T[] =>
		toChildArray(children).map(convert),
	only: (children: Child): Child => {
		if (!isValidElement(children)) {
			throw new Error("velix: Children.only には要素を一つだけ渡してください");
		}

		return children;
	},
};

/** `import React from "react"` で受け取る値。 */
const React = {
	Children,
	Fragment,
	Suspense,
	cloneElement,
	createContext,
	createElement,
	forwardRef,
	isValidElement,
	lazy,
	memo,
	useCallback: hooks.useCallback,
	useContext: hooks.useContext,
	useEffect: hooks.useEffect,
	useId,
	useLayoutEffect: hooks.useEffect,
	useMemo: hooks.useMemo,
	useReducer: hooks.useReducer,
	useRef: hooks.useRef,
	useState: hooks.useState,
};

export default React;
