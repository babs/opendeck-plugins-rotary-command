// OpenDeck >= 2.13 renders a declared `Encoder` block with a strip layout ($X1 by default)
// that pins the title top-left and ignores show/alignment (#6); without it, it renders like a key.
#[test]
fn encoder_actions_declare_no_layout_block() {
	let manifest: serde_json::Value = serde_json::from_str(include_str!("../assets/manifest.json"))
		.expect("manifest is valid JSON");
	let actions = manifest["Actions"].as_array().expect("Actions array");
	assert!(!actions.is_empty());
	for action in actions {
		assert!(
			action.get("Encoder").is_none(),
			"action {} declares an Encoder block",
			action["UUID"]
		);
	}
}
