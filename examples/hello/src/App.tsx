import { useState, useViewport } from "velix";

export function App() {
  const [count, setCount] = useState(0);
  const { width, height, safeArea } = useViewport();

  return (
    <view class="screen" style={{ paddingTop: safeArea.top, paddingBottom: safeArea.bottom }}>
      <text class="title">Hello, Velix</text>
      <text class="size">{width} × {height}</text>
      <button class="counter" onClick={() => setCount((n) => n + 1)}>
        Count: {count}
      </button>
    </view>
  );
}
