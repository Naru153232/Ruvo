//! Android の部品で見せる操作部品の一覧と、警告やメニューを、Java に渡す JSON にする。

use ruvo_platform::{
	Color, ControlKind, ControlSupport, DialogKind, DialogRequest, DialogRole, Overlay,
	OverlayContent, Rect,
};
use serde_json::{Value, json};

/// Java が標準の大きさを答える順。`SystemControls.sizes` と合わせる。
const MEASURED: [(ControlKind, &[&str]); 5] = [
	(ControlKind::Switch, &["tint", "track", "thumb"]),
	(ControlKind::Checkbox, &["tint"]),
	(ControlKind::Radio, &["tint"]),
	(ControlKind::Slider, &["tint", "track", "thumb"]),
	(ControlKind::Progress, &["tint", "track", "indeterminate"]),
];

/// 標準の大きさの並びから、部品の一覧を作る。数が足りなければ空にして、Ruvo が描く。
pub fn supported(sizes: &str) -> Vec<ControlSupport> {
	let sizes: Vec<f32> = serde_json::from_str(sizes).unwrap_or_default();

	if sizes.len() != MEASURED.len() * 2 {
		return Vec::new();
	}

	let mut found: Vec<ControlSupport> = MEASURED
		.iter()
		.zip(sizes.as_chunks::<2>().0)
		.map(|((kind, options), size)| ControlSupport {
			kind: *kind,
			// 棒の幅はアプリの指定に合わせる。
			width: match kind {
				ControlKind::Slider | ControlKind::Progress => 0.0,
				_ => size[0],
			},
			height: size[1],
			options,
		})
		.collect();

	found.push(ControlSupport {
		kind: ControlKind::Spinner,
		width: 0.0,
		height: 0.0,
		options: &["tint"],
	});
	found
}

/// 四角形を `[x, y, 幅, 高さ]` にする。
pub fn corners(rect: Rect) -> [f32; 4] {
	[rect.x, rect.y, rect.width, rect.height]
}

/// 色を Android の `0xAARRGGBB` にする。
fn argb(color: Option<Color>) -> Value {
	let byte = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u32;

	color.map_or(Value::Null, |color| {
		json!(byte(color.a) << 24 | byte(color.r) << 16 | byte(color.g) << 8 | byte(color.b))
	})
}

/// 操作部品だけを取り出し、置き場所と値の JSON にする。
pub fn list(overlays: &[Overlay]) -> String {
	let items: Vec<Value> = overlays
		.iter()
		.filter_map(|overlay| {
			let OverlayContent::Control(control) = &overlay.content else {
				return None;
			};

			Some(json!({
				"node": overlay.node,
				"kind": control.kind.name(),
				"value": control.value,
				"disabled": control.disabled,
				"opacity": control.opacity,
				"tint": argb(control.tint),
				"track": argb(control.track),
				"thumb": argb(control.thumb),
				"frame": corners(overlay.frame),
				"clip": corners(overlay.clip),
				"visible": overlay.visible,
			}))
		})
		.collect();

	Value::Array(items).to_string()
}

/// 警告かメニューの依頼を JSON にする。
pub fn dialog(request: &DialogRequest) -> String {
	let buttons: Vec<Value> = request
		.buttons
		.iter()
		.map(|button| {
			json!({
				"label": button.label,
				"role": match button.role {
					DialogRole::Normal => "",
					DialogRole::Cancel => "cancel",
					DialogRole::Destructive => "destructive",
				},
				"disabled": button.disabled,
				"checked": button.checked,
			})
		})
		.collect();

	json!({
		"id": request.id,
		"kind": match request.kind {
			DialogKind::Menu => "menu",
			DialogKind::Date => "date",
			DialogKind::Time => "time",
			DialogKind::Alert | DialogKind::Sheet => "alert",
		},
		"title": request.title,
		"message": request.message,
		"buttons": buttons,
		"cancelable": request.cancelable,
		"input": request.input.as_ref().map(|input| json!({
			"value": input.value, "placeholder": input.placeholder, "secure": input.secure,
		})),
		"at": request.at,
		"value": request.moment.value,
		"min": request.moment.min,
		"max": request.moment.max,
		"step": request.moment.step,
	})
	.to_string()
}

#[cfg(test)]
mod tests {
	use super::*;
	use ruvo_platform::Control;

	/// 大きさの数が合うときだけ使い、棒の幅は伸び縮みにする。
	#[test]
	fn reads_sizes() {
		let found = supported("[52,32,32,32,32,32,0,48,0,16]");

		assert_eq!(found.len(), 6);
		assert_eq!((found[0].width, found[0].height), (52.0, 32.0));
		assert_eq!((found[3].width, found[3].height), (0.0, 48.0));
		assert!(supported("[]").is_empty());
	}

	/// 部品だけを、色を整数にして並べる。
	#[test]
	fn lists_controls() {
		let area = Rect::new(1.0, 2.0, 3.0, 4.0);
		let overlay = Overlay {
			node: 7,
			content: OverlayContent::Control(Control {
				kind: ControlKind::Switch,
				value: Some(1.0),
				items: Vec::new(),
				at_min: false,
				at_max: false,
				disabled: false,
				opacity: 1.0,
				tint: Some(Color {
					r: 1.0,
					g: 0.0,
					b: 0.0,
					a: 1.0,
				}),
				track: None,
				thumb: None,
			}),
			frame: area,
			clip: area,
			visible: true,
		};
		let items: Value = serde_json::from_str(&list(&[overlay])).expect("JSON");

		assert_eq!(items[0]["kind"], "switch");
		assert_eq!(items[0]["tint"], 0xFFFF_0000_u32);
		assert_eq!(items[0]["track"], Value::Null);
		assert_eq!(items[0]["frame"], json!([1.0, 2.0, 3.0, 4.0]));
	}
}
