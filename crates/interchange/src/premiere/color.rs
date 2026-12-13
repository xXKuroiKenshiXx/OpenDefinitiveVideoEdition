//! Lumetri colour, which only the `craft-prproj` reader decodes, carried onto the native import.

use super::effects::put_effect;
use crate::{Imported, Report};

const LUMETRI: &str = "lumetri";

/// Copy each clip's Lumetri effects from `other` onto the clip of `native` that sits at the same
/// place: same sequence name, video track index, start and duration.
pub(crate) fn carry(native: &mut Imported, other: &Imported, report: &mut Report) {
    let ids: Vec<_> = native.project.sequences().map(|item| (item.id, item.name.clone())).collect();
    let mut carried = 0usize;
    for (id, name) in ids {
        let Some(from) = other.project.sequences().find(|item| item.name == name).and_then(|item| item.as_sequence()) else { continue };
        let Some(sequence) = native.project.sequence_mut(id) else { continue };
        for (track, source) in sequence.video_tracks.iter_mut().zip(&from.video_tracks) {
            for clip in &mut track.items {
                let Some(twin) = source.items.iter().find(|item| item.start == clip.start && item.duration == clip.duration) else { continue };
                if clip.effects.iter().any(|effect| effect.effect == LUMETRI) {
                    continue;
                }
                for effect in twin.effects.iter().filter(|effect| effect.effect == LUMETRI) {
                    put_effect(&mut clip.effects, effect.clone());
                    carried += 1;
                }
            }
        }
    }
    if carried > 0 {
        report.info(format!("Premiere colour corrections carried over: {carried}"));
    }
}
