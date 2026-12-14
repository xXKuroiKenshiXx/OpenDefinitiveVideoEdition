//! Copying one effect or one transition and pasting it elsewhere.

use openeditor_project::{ClipId, TrackItem};
use serde_json::json;

use crate::Session;

fn demo() -> (Session, Vec<ClipId>) {
    let mut s = Session::default();
    s.execute("file.openDemoProject", json!({})).unwrap();
    let clips = s.active_sequence().unwrap().video_tracks[0].items.iter().map(|i| i.id).collect();
    (s, clips)
}

fn item(s: &Session, c: ClipId) -> TrackItem {
    s.active_sequence().unwrap().find_item(c).unwrap().1.clone()
}

fn blurs(s: &Session, c: ClipId) -> usize {
    item(s, c).effects.iter().filter(|e| e.effect == "gaussian_blur").count()
}

#[test]
fn a_copied_effect_pastes_onto_another_clip_without_the_clip() {
    let (mut s, clips) = demo();
    let (a, b) = (clips[0], clips[2]);
    s.state.selection = vec![a];
    s.execute("effects.apply", json!({"effect": "gaussian_blur"})).unwrap();
    let effects = item(&s, a).effects;
    let index = effects.iter().position(|e| e.effect == "gaussian_blur").unwrap();
    s.state.selected_effect = crate::EffectSel::of(a, &effects, index);
    s.execute("edit.copyEffect", json!({})).unwrap();

    let count = s.active_sequence().unwrap().video_tracks[0].items.len();
    s.state.selection = vec![b];
    s.execute("edit.paste", json!({})).unwrap();
    assert_eq!(blurs(&s, b), 1);
    assert_eq!(s.active_sequence().unwrap().video_tracks[0].items.len(), count);

    // copying a clip afterwards makes Paste a clip paste again
    s.execute("edit.copy", json!({})).unwrap();
    assert!(s.state.effect_clipboard.is_none());
}

#[test]
fn a_copied_transition_pastes_at_another_cut() {
    let (mut s, clips) = demo();
    s.execute("sequence.applyVideoTransition", json!({"clip": clips[0].0, "edge": "in", "effect": "dip_to_black", "frames": 10})).unwrap();
    let copied = s.active_sequence().unwrap().video_tracks[0].transitions.last().unwrap().clone();
    s.state.selection.clear();
    s.state.transition_selection = vec![copied.id];
    s.execute("edit.copy", json!({})).unwrap();

    s.state.transition_selection.clear();
    s.state.selection = vec![clips[2]];
    let before = s.active_sequence().unwrap().video_tracks[0].transitions.len();
    s.execute("edit.paste", json!({})).unwrap();
    let after = &s.active_sequence().unwrap().video_tracks[0].transitions;
    assert!(after.len() > before);
    assert!(after.iter().all(|t| t.effect.effect != copied.effect.effect || t.duration <= copied.duration));
}
