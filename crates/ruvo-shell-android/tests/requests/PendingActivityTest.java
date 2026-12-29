/** ファイルの選択と共有が使う番号管理を、画面や OS を使わずに確かめる。 */
package dev.ruvo.shell;

import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.List;

final class PendingActivityTest {
	/** 取り消しと受信の順序を入れ替え、同じ依頼から二度結果が届かないことを確認する。 */
	public static void main(String[] args) {
		ArrayDeque<Runnable> queue = new ArrayDeque<>();
		List<Integer> closed = new ArrayList<>();
		List<Integer> released = new ArrayList<>();
		PendingActivity pending = new PendingActivity(queue::add, closed::add,
				() -> released.add(1));

		assert pending.start(1, () -> pending.opened(10));
		assert !pending.start(2, () -> pending.opened(20));
		pending.cancel(1);
		assert pending.start(2, () -> pending.opened(20));
		queue.remove().run();
		assert pending.receive(10) == 0;
		queue.remove().run();
		assert pending.receive(21) == 0;
		assert pending.receive(20) == 2;
		assert pending.receive(20) == 0;
		assert !pending.finish(1);
		assert pending.finish(2);
		assert !pending.finish(2);
		assert released.size() == 2;
		assert closed.isEmpty();

		assert pending.start(3, () -> pending.opened(30));
		queue.remove().run();
		pending.cancel(2);
		pending.cancel(3);
		assert !pending.finish(3);
		assert released.size() == 3;
		assert closed.equals(List.of(30));

		assert pending.start(4, () -> pending.opened(40));
		queue.remove().run();
		pending.close();
		pending.close();
		assert !pending.start(5, () -> pending.opened(50));
		assert pending.receive(40) == 0;
		assert released.size() == 4;
		assert closed.equals(List.of(30, 40));
	}
}
