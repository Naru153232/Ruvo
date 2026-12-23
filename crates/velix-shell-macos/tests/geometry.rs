//! 支援技術に渡す座標を確認する。

use velix_shell_macos::geometry::from_bottom;

/// 上から205にある高さ50の欄は、高さ664のビューでは下から409にある。
#[test]
fn measures_from_the_bottom() {
	assert_eq!(from_bottom(205.0, 50.0, 664.0), 409.0);
}

/// 上端に付いた要素と下端に付いた要素が入れ替わる。
#[test]
fn swaps_the_edges() {
	assert_eq!(from_bottom(0.0, 40.0, 600.0), 560.0);
	assert_eq!(from_bottom(560.0, 40.0, 600.0), 0.0);
}

/// スクロールで上にはみ出した要素は、ビューの上端より上に置く。
#[test]
fn keeps_elements_outside_the_view() {
	assert_eq!(from_bottom(-30.0, 20.0, 600.0), 610.0);
}
