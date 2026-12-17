use super::*;

#[test]
fn debug_flags_include_debug_mode() {
    assert!(DEBUG_FLAGS.contains(&FeatureFlag::DebugMode));
}
