/** 位置の検査に使う、時刻を手で進める UI スレッドの代役。 */
package android.os;

import java.util.ArrayList;
import java.util.List;

/** 予約した処理を、advance を呼ぶまで行わない。 */
public final class Handler {
	/** 予約した処理と時刻。 */
	private static final class Task {
		final Runnable action;
		final long time;

		/** 値を覚える。 */
		Task(Runnable action, long time) {
			this.action = action;
			this.time = time;
		}
	}

	private final List<Task> tasks = new ArrayList<>();
	private long now;

	/** 次に進めたときに行う。 */
	public boolean post(Runnable action) {
		return postDelayed(action, 0);
	}

	/** 指定した時間が過ぎたら行う。 */
	public boolean postDelayed(Runnable action, long delay) {
		return tasks.add(new Task(action, now + delay));
	}

	/** まだ行っていない予約を取り消す。 */
	public void removeCallbacks(Runnable action) {
		tasks.removeIf(task -> task.action == action);
	}

	/** まだ行っていない予約の数を返す。 */
	public int size() {
		return tasks.size();
	}

	/** 時刻を進め、その間に期限が来た処理を早い順に行う。 */
	public void advance(long duration) {
		long end = now + duration;

		for (Task task = next(end); task != null; task = next(end)) {
			tasks.remove(task);
			now = task.time;
			task.action.run();
		}

		now = end;
	}

	/** 期限までで最も早い予約を返す。なければ null。 */
	private Task next(long end) {
		Task first = null;

		for (Task task : tasks) {
			if (task.time <= end && (first == null || task.time < first.time)) {
				first = task;
			}
		}

		return first;
	}
}
