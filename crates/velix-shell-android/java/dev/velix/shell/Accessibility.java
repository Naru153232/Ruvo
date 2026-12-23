/**
 * Engine の要素を Android の仮想ビューとして公開する。
 * TalkBack のフォーカスとキーボードのフォーカスを分け、再描画後も同じ要素を追跡する。
 */
package dev.velix.shell;

import android.graphics.Rect;
import android.os.Bundle;
import android.view.MotionEvent;
import android.view.ViewParent;
import android.view.accessibility.AccessibilityEvent;
import android.view.accessibility.AccessibilityManager;
import android.view.accessibility.AccessibilityNodeInfo;
import android.view.accessibility.AccessibilityNodeProvider;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.Map;
import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/** SurfaceView の内側にあるボタン、入力欄、文字、画像を扱う。 */
@SuppressWarnings("deprecation")
final class Accessibility extends AccessibilityNodeProvider {
	private static final int NONE = Integer.MIN_VALUE;
	private final VelixView view;
	private final AccessibilityManager manager;
	private Map<Integer, Item> items = new LinkedHashMap<>();
	private int nextId = 1;
	private int focused = NONE;
	private int hovered = NONE;
	private String previous;
	private boolean dirty = true;

	/** NodeId は 64 ビットなので、プラットフォーム用には別に 32 ビットの番号を割り当てる。 */
	private static final class Item {
		final long node;
		final String role;
		final String label;
		final String value;
		final Rect bounds;
		final boolean disabled;
		final boolean pressable;
		final boolean focused;

		/** Engine の論理ピクセルを、Android の画面上のピクセルに直す。 */
		Item(JSONObject json, float density) throws JSONException {
			node = Long.parseUnsignedLong(json.getString("id"));
			role = json.getString("role");
			label = json.getString("label");
			value = json.isNull("value") ? null : json.getString("value");
			disabled = json.getBoolean("disabled");
			pressable = json.getBoolean("pressable");
			focused = json.getBoolean("focused");
			JSONArray box = json.getJSONArray("bounds");
			float x = (float) box.getDouble(0) * density;
			float y = (float) box.getDouble(1) * density;
			bounds = new Rect(Math.round(x), Math.round(y),
					Math.round(x + (float) box.getDouble(2) * density),
					Math.round(y + (float) box.getDouble(3) * density));
		}

		/** 操作できない要素にクリックを提供しない。 */
		boolean actionable() {
			return !disabled && (pressable || role.equals("textbox"));
		}

		/** 読み上げ時に Android が識別できる、標準部品の種類を返す。 */
		String className() {
			switch (role) {
				case "button": return "android.widget.Button";
				case "textbox": return "android.widget.EditText";
				case "img": return "android.widget.ImageView";
				default: return "android.widget.TextView";
			}
		}
	}

	/** システムの支援技術の状態は問い合わせ時点で判定する。 */
	Accessibility(VelixView view) {
		this.view = view;
		manager = view.getContext().getSystemService(AccessibilityManager.class);
	}

	/** 利用されていない間は、描画ごとの JSON 作成や JNI 呼び出しを避ける。 */
	void afterDraw() {
		dirty = true;
		if (manager != null && manager.isEnabled() && refresh()) {
			view.sendAccessibilityEvent(AccessibilityEvent.TYPE_WINDOW_CONTENT_CHANGED);
		}
	}

	/** 変更があれば表示順に作り直す。削除された番号を別の操作に再利用しない。 */
	private boolean refresh() {
		if (!dirty) return false;
		dirty = false;
		String json = Native.semantics(view.hostId());
		if (json == null) json = "[]";
		if (json.equals(previous)) return false;
		Map<Long, Integer> ids = new HashMap<>();
		for (Map.Entry<Integer, Item> entry : items.entrySet()) {
			ids.put(entry.getValue().node, entry.getKey());
		}
		Map<Integer, Item> next = new LinkedHashMap<>();
		try {
			float density = view.getResources().getDisplayMetrics().density;
			JSONArray nodes = new JSONArray(json);
			for (int i = 0; i < nodes.length(); i++) {
				Item item = new Item(nodes.getJSONObject(i), density);
				if (item.role.equals("img") && item.label.isEmpty()) continue;
				Integer old = ids.get(item.node);
				int key = old != null && items.get(old).role.equals(item.role) ? old : nextId++;
				next.put(key, item);
			}
		} catch (JSONException | NumberFormatException error) {
			// 壊れたデータは読み上げず、古いボタン操作も残さない。
			next.clear();
		}
		items = next;
		previous = json;
		if (!items.containsKey(focused)) focused = NONE;
		if (!items.containsKey(hovered)) hovered = NONE;
		return true;
	}

	/** 仮想ビューの画面内の位置、読み上げ名、状態、操作の一覧を返す。 */
	@Override
	public AccessibilityNodeInfo createAccessibilityNodeInfo(int id) {
		refresh();
		if (id == HOST_VIEW_ID) {
			AccessibilityNodeInfo root = AccessibilityNodeInfo.obtain(view);
			view.onInitializeAccessibilityNodeInfo(root);
			for (int child : items.keySet()) root.addChild(view, child);
			return root;
		}
		Item item = items.get(id);
		if (item == null) return null;
		AccessibilityNodeInfo info = AccessibilityNodeInfo.obtain(view, id);
		info.setParent(view);
		info.setPackageName(view.getContext().getPackageName());
		info.setClassName(item.className());
		info.setBoundsInParent(item.bounds);
		int[] position = new int[2];
		view.getLocationOnScreen(position);
		Rect screen = new Rect(item.bounds);
		screen.offset(position[0], position[1]);
		info.setBoundsInScreen(screen);
		info.setVisibleToUser(view.isShown() && Rect.intersects(item.bounds, new Rect(0, 0, view.getWidth(), view.getHeight())));
		info.setEnabled(!item.disabled);
		info.setFocusable(item.actionable());
		info.setFocused(item.focused);
		info.setAccessibilityFocused(id == focused);
		info.addAction(id == focused ? AccessibilityNodeInfo.ACTION_CLEAR_ACCESSIBILITY_FOCUS
				: AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS);
		if (item.role.equals("textbox")) {
			info.setEditable(!item.disabled);
			info.setPassword(item.value == null);
			info.setHintText(item.label);
			info.setShowingHintText(item.value == null || item.value.isEmpty());
			info.setText(item.value);
			if (!item.disabled) info.addAction(AccessibilityNodeInfo.ACTION_SET_TEXT);
		} else if (item.role.equals("img")) {
			info.setContentDescription(item.label);
		} else {
			info.setText(item.label);
		}
		if (item.actionable()) {
			info.setClickable(true);
			info.addAction(AccessibilityNodeInfo.ACTION_CLICK);
		}
		return info;
	}

	/** 読み上げ用と入力用のフォーカスは別々に返す。 */
	@Override
	public AccessibilityNodeInfo findFocus(int focus) {
		refresh();
		if (focus == AccessibilityNodeInfo.FOCUS_ACCESSIBILITY) return createAccessibilityNodeInfo(focused);
		for (Map.Entry<Integer, Item> entry : items.entrySet()) {
			if (entry.getValue().focused) return createAccessibilityNodeInfo(entry.getKey());
		}
		return null;
	}

	/** フォーカス変更またはクリックを処理し、必要な入力欄の更新を同じスレッドで行う。 */
	@Override
	public boolean performAction(int id, int action, Bundle arguments) {
		if (id == HOST_VIEW_ID) return view.performAccessibilityAction(action, arguments);
		refresh();
		Item item = items.get(id);
		if (item == null) return false;
		if (action == AccessibilityNodeInfo.ACTION_ACCESSIBILITY_FOCUS && id != focused) {
			notifyNode(focused, AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUS_CLEARED);
			focused = id;
			notifyNode(id, AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUSED);
			return true;
		}
		if (action == AccessibilityNodeInfo.ACTION_CLEAR_ACCESSIBILITY_FOCUS && id == focused) {
			focused = NONE;
			notifyNode(id, AccessibilityEvent.TYPE_VIEW_ACCESSIBILITY_FOCUS_CLEARED);
			return true;
		}
		if (!item.actionable()) return false;
		long host = view.hostId();
		if (action == AccessibilityNodeInfo.ACTION_CLICK) {
			if (!Native.activate(host, item.node)) return false;
			view.flush();
			notifyNode(id, AccessibilityEvent.TYPE_VIEW_CLICKED);
			return true;
		}
		if (action == AccessibilityNodeInfo.ACTION_SET_TEXT && item.role.equals("textbox") && arguments != null) {
			CharSequence text = arguments.getCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE);
			if (text == null || !Native.startEditing(host, item.node)) return false;
			Native.edit(host, Native.SELECT_ALL);
			Native.commitText(host, text.toString(), 1);
			view.flush();
			return true;
		}
		return false;
	}

	/** タッチ探索では、最後に描いた手前の要素を優先して通知する。 */
	boolean explore(MotionEvent event) {
		if (manager == null || !manager.isTouchExplorationEnabled()) return false;
		refresh();
		int next = NONE;
		if (event.getActionMasked() != MotionEvent.ACTION_HOVER_EXIT) {
			for (Map.Entry<Integer, Item> entry : items.entrySet()) {
				if (entry.getValue().bounds.contains((int) event.getX(), (int) event.getY())) {
					next = entry.getKey();
				}
			}
		}
		if (next != hovered) {
			notifyNode(next, AccessibilityEvent.TYPE_VIEW_HOVER_ENTER);
			notifyNode(hovered, AccessibilityEvent.TYPE_VIEW_HOVER_EXIT);
			hovered = next;
		}
		return true;
	}

	/** 変化した要素を親に知らせる。入力値は通知に含めない。 */
	private void notifyNode(int id, int type) {
		Item item = items.get(id);
		ViewParent parent = view.getParent();
		if (item == null || manager == null || !manager.isEnabled() || parent == null) return;
		AccessibilityEvent event = AccessibilityEvent.obtain(type);
		event.setSource(view, id);
		event.setClassName(item.className());
		event.setPackageName(view.getContext().getPackageName());
		event.setEnabled(!item.disabled);
		event.setContentDescription(item.label);
		parent.requestSendAccessibilityEvent(view, event);
	}
}
