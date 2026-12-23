// Sent to the engine as the module `velix/jsx-runtime`. It must not import
// anything at run time, and must not depend on a particular JS engine.

export type Key = string | number;
export type Child = VNode | string | number | boolean | null | undefined | Child[];
export type Component<P = any> = (props: P) => Child;

export type VNode = {
  type: string | Component;
  props: Record<string, any>;
  key: Key | null;
};

/** Typed as a component so that `<>…</>` type-checks; it is only a marker. */
export const Fragment: Component<{ children?: Child }> = Symbol.for("velix.fragment") as never;

export function jsx(type: VNode["type"], props: Record<string, any>, key?: Key): VNode {
  return { type, props, key: key ?? null };
}

export const jsxs: typeof jsx = jsx;

export type PointerEvent = {
  type: string;
  pointerId: number;
  x: number;
  y: number;
  pointerType: "mouse" | "touch" | "pen";
  button: number;
  stopPropagation(): void;
};

export type ClickEvent = { type: string; x: number; y: number; stopPropagation(): void };
export type FocusEvent = { type: string; stopPropagation(): void };
export type KeyEvent = {
  type: string;
  key: string;
  code: string;
  repeat: boolean;
  shiftKey: boolean;
  ctrlKey: boolean;
  altKey: boolean;
  metaKey: boolean;
  stopPropagation(): void;
};
export type ScrollEvent = { type: string; left: number; top: number; stopPropagation(): void };
export type InputEvent = { type: string; value: string; stopPropagation(): void };

export type Style = string | Record<string, string | number | null | undefined>;

type BaseProps = {
  key?: Key;
  class?: string;
  className?: string;
  style?: Style;
  children?: Child;
  /** A click or a tap. */
  onPress?: (event: ClickEvent) => void;
  onClick?: (event: ClickEvent) => void;
  onLongPress?: (event: ClickEvent) => void;
  onPointerDown?: (event: PointerEvent) => void;
  onPointerMove?: (event: PointerEvent) => void;
  onPointerUp?: (event: PointerEvent) => void;
  onPointerCancel?: (event: PointerEvent) => void;
  onFocus?: (event: FocusEvent) => void;
  onBlur?: (event: FocusEvent) => void;
  onKeyDown?: (event: KeyEvent) => void;
  onKeyUp?: (event: KeyEvent) => void;
  onScroll?: (event: ScrollEvent) => void;
};

export type ElementProps = {
  view: BaseProps;
  text: BaseProps;
  button: BaseProps & { disabled?: boolean };
  input: BaseProps & {
    value?: string;
    placeholder?: string;
    disabled?: boolean;
    onInput?: (event: InputEvent) => void;
  };
  image: BaseProps & { src: string; alt?: string };
};

export declare namespace JSX {
  type Element = VNode;
  type ElementType = string | Component;
  interface ElementChildrenAttribute {
    children: {};
  }
  interface IntrinsicAttributes {
    key?: Key;
  }
  interface IntrinsicElements extends ElementProps {}
}
