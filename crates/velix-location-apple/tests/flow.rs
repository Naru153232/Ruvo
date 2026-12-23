//! 許可と測位の順序を、OS を使わずに確認する。

use velix_location_apple::flow::{Flow, Step};
use velix_platform::DeviceError::{Busy, Denied, Unavailable};
use velix_platform::LocationPermission as Permission;

/// 番号1の依頼を受け付け、許可状態を渡して始める。
fn started(permission: Permission) -> (Flow, Step) {
	let mut flow = Flow::new();

	flow.accept(1).unwrap();
	let step = flow.begin(1, permission);

	(flow, step)
}

/// 許可済みなら画面を出さずに測位し、応答を一度だけ受け取る。
#[test]
fn granted_locates_once() {
	let (mut flow, step) = started(Permission::Granted);

	assert_eq!(step, Step::Locate);
	assert!(flow.finish());
	assert!(!flow.finish());
	assert_eq!(flow.accept(2), Ok(()));
}

/// 未選択なら先に尋ね、許可された後で測位する。
#[test]
fn asks_before_locating() {
	let (mut flow, step) = started(Permission::Prompt);

	assert_eq!(step, Step::Ask);
	// OS は準備ができた時点の、まだ未選択の状態も知らせてくる。
	assert_eq!(flow.permission_changed(Permission::Prompt), Step::Wait);
	assert!(!flow.finish());
	assert_eq!(flow.permission_changed(Permission::Granted), Step::Locate);
	assert_eq!(flow.permission_changed(Permission::Granted), Step::Wait);
	assert!(flow.finish());
}

/// 拒否や不明な状態では測位せず、次の依頼を受けられる。
#[test]
fn refusal_never_locates() {
	assert_eq!(started(Permission::Denied).1, Step::Fail(Denied));
	assert_eq!(started(Permission::Unknown).1, Step::Fail(Unavailable));
	let (mut flow, _) = started(Permission::Prompt);

	assert_eq!(
		flow.permission_changed(Permission::Denied),
		Step::Fail(Denied)
	);
	assert_eq!(flow.permission_changed(Permission::Granted), Step::Wait);
	assert_eq!(flow.accept(2), Ok(()));
}

/// 許可待ちの間に中止したら、後から許可されても測位を始めない。
#[test]
fn cancelled_request_never_locates() {
	let (mut flow, _) = started(Permission::Prompt);

	assert!(flow.cancel(1));
	assert_eq!(flow.permission_changed(Permission::Granted), Step::Wait);
	assert!(!flow.finish());
}

/// 受け付けてから始めるまでの間に中止した依頼では、許可画面も出さない。
#[test]
fn cancelled_before_beginning() {
	let mut flow = Flow::new();

	flow.accept(1).unwrap();
	assert!(flow.cancel(1));
	flow.accept(2).unwrap();
	assert_eq!(flow.begin(1, Permission::Prompt), Step::Wait);
	assert_eq!(flow.begin(2, Permission::Prompt), Step::Ask);
}

/// 測位中に許可を取り消されたら、位置を受け取らない。
#[test]
fn revoked_while_locating() {
	let (mut flow, _) = started(Permission::Granted);

	assert_eq!(
		flow.permission_changed(Permission::Denied),
		Step::Fail(Denied)
	);
	assert!(!flow.finish());
}

/// 同時に二件は受けず、別の番号の中止で進行中の依頼を失わない。
#[test]
fn one_request_at_a_time() {
	let (mut flow, _) = started(Permission::Granted);

	assert_eq!(flow.accept(2), Err(Busy));
	assert!(!flow.cancel(2));
	assert!(flow.finish());
}
