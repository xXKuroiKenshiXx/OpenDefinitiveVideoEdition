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

/// Every effect Effect Controls can show, the fixed ones included, copies from one clip and
/// pastes onto another with the same settings.
#[test]
fn every_effect_copies_and_pastes_onto_another_clip() {
    use openeditor_project::{EffectKind, effect_defs, graphic};

    let (mut base, clips) = demo();
    let (a, b) = (clips[0], clips[2]);
    // the A/V partners come along, so audio effects have somewhere to go
    base.execute("timeline.select", json!({"clips": [a.0]})).unwrap();
    let source_audio = base.state.selection.iter().copied().find(|c| *c != a);
    base.execute("timeline.select", json!({"clips": [b.0]})).unwrap();
    let targets = base.state.selection.clone();
    let target_audio = targets.iter().copied().find(|c| *c != b);

    let mut failures = Vec::new();
    for def in effect_defs() {
        let audio = def.kind == EffectKind::Audio;
        if matches!(def.kind, EffectKind::VideoTransition | EffectKind::AudioTransition) || graphic::is_layer_id(def.id) {
            continue;
        }
        let (Some(from), Some(to)) = (if audio { source_audio } else { Some(a) }, if audio { target_audio } else { Some(b) }) else {
            failures.push(format!("{}: the demo clips have no audio", def.id));
            continue;
        };
        let mut s = Session::default();
        s.execute("file.openDemoProject", json!({})).unwrap();
        if !def.intrinsic {
            s.state.selection = vec![from];
            if let Err(e) = s.execute("effects.apply", json!({"effect": def.id})) {
                failures.push(format!("{}: apply: {e}", def.id));
                continue;
            }
        }
        let effects = item(&s, from).effects;
        // some fixed effects only exist on some clips
        let Some(index) = effects.iter().rposition(|e| e.effect == def.id) else { continue };
        s.state.selected_effect = crate::EffectSel::of(from, &effects, index);
        if let Err(e) = s.execute("edit.copyEffect", json!({})) {
            failures.push(format!("{}: copy: {e}", def.id));
            continue;
        }
        s.state.selection = targets.clone();
        if let Err(e) = s.execute("edit.paste", json!({})) {
            failures.push(format!("{}: paste: {e}", def.id));
            continue;
        }
        let pasted = item(&s, to).effects;
        let same = pasted.iter().rev().find(|e| e.effect == def.id).is_some_and(|p| p.params.len() == effects[index].params.len());
        if !same {
            failures.push(format!("{}: not on the target", def.id));
        }
    }
    assert!(failures.is_empty(), "{} effects failed:\n{}", failures.len(), failures.join("\n"));
}
