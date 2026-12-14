//! Copy and paste of one effect or one transition, apart from the clips that carry it.

use openeditor_project::{TrackKind, TransitionId};
use serde_json::{Value, json};

use crate::{EngineError, Result, Session, presets};

/// Copy the effect selected in Effect Controls.
pub(crate) fn copy_effect(s: &mut Session) -> Result<Value> {
    let sel = s.state.selected_effect.clone().ok_or_else(|| EngineError::Other("select an effect first".into()))?;
    let preset = presets::capture_for_clipboard(s, &sel)?;
    let name = preset.name.clone();
    clear(s);
    s.state.effect_clipboard = Some(preset);
    Ok(json!({"copied": 1, "effect": name}))
}

/// Put the copied effect on the selected clips.
pub(crate) fn paste_effect(s: &mut Session) -> Result<Value> {
    let preset = s.state.effect_clipboard.clone().ok_or_else(|| EngineError::Other("clipboard is empty".into()))?;
    let clips = s.state.selection.clone();
    if clips.is_empty() {
        return Err(EngineError::Other("select the clips to paste the effect on".into()));
    }
    presets::apply_to_clips(s, &preset, &clips, &format!("Paste {}", preset.name))
}

/// Copy the first selected transition.
pub(crate) fn copy_transition(s: &mut Session) -> Result<Value> {
    let q = s.active_sequence().ok_or(EngineError::NoSequence)?;
    let found = s.state.transition_selection.first().and_then(|id| {
        q.video_tracks
            .iter()
            .map(|t| (TrackKind::Video, t))
            .chain(q.audio_tracks.iter().map(|t| (TrackKind::Audio, t)))
            .find_map(|(kind, t)| t.transitions.iter().find(|x| x.id == *id).map(|x| (kind, x.clone())))
    });
    let copied = found.ok_or_else(|| EngineError::Other("select a transition first".into()))?;
    clear(s);
    s.state.transition_clipboard = Some(copied);
    Ok(json!({"copied": 1}))
}

/// Apply the copied transition where "apply default transition" would: the selected clips or
/// edit points, else the cut at the playhead. One undo step.
pub(crate) fn paste_transition(s: &mut Session) -> Result<Value> {
    let (kind, copied) = s.state.transition_clipboard.clone().ok_or_else(|| EngineError::Other("clipboard is empty".into()))?;
    let command = if kind == TrackKind::Video { "sequence.applyVideoTransition" } else { "sequence.applyAudioTransition" };
    let ids = |s: &Session| -> Vec<TransitionId> {
        s.active_sequence().map_or_else(Vec::new, |q| q.video_tracks.iter().chain(&q.audio_tracks).flat_map(|t| t.transitions.iter().map(|x| x.id)).collect())
    };
    let before = ids(s);
    let history = s.history.undo.len();
    let frames = (copied.duration.0 / s.sequence_rate().tick_of(1).0.max(1)).max(1);
    s.execute(command, json!({"effect": copied.effect.effect, "frames": frames}))?;
    // the new ones take the copied settings, not the defaults
    s.edit_sequence("Paste Transition", |q, _, _| {
        for t in q.all_tracks_mut() {
            for x in t.transitions.iter_mut().filter(|x| !before.contains(&x.id)) {
                x.effect = copied.effect.clone();
                x.reverse = copied.reverse;
            }
        }
        Ok(())
    })?;
    crate::clip_ops::collapse_history(s, history, "Paste Transition");
    Ok(json!({"pasted": ids(s).len() - before.len()}))
}

fn clear(s: &mut Session) {
    s.state.clipboard.clear();
    s.state.clipboard_markers.clear();
    s.state.clipboard_transitions.clear();
    s.state.caption_clipboard.clear();
    s.state.effect_clipboard = None;
    s.state.transition_clipboard = None;
}
