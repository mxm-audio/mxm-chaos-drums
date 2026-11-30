//! Each square's waveform (the owner, 2026-11-30: *"the waveform display is a nice guide to the
//! sound"*): its cell's sound as Resample captures it, struck alone from rest, its neighbours at
//! rest but coupled (`mxm_chaos_drums_dsp::capture::capture_cell`), so what a square draws is what
//! Resample would play. Rendered off the editor's frame and cached per cell by its signature,
//! through mxm-kit's `mxm_drum_shell::kit::Traces`, as the other drum plugins' cells are, and drawn
//! with their painter.

use std::fmt::Write as _;
use std::hash::{DefaultHasher, Hasher as _};

use mxm_chaos_drums_dsp::capture::{capture_cell, cells_couple};
use mxm_chaos_drums_dsp::{CELLS, available};
use mxm_drum_shell::kit::{TRACE_RATE, Trace, Traces};

use crate::capture::{Patches, patches};
use crate::params::MxmChaosDrumsParams;

fn traces() -> Traces {
    Traces::new(crate::NAME)
}

/// A hasher written to through `Debug`, which names every field: a setting added to the capture's
/// key moves the signature without a line here.
struct Hash(DefaultHasher);

impl std::fmt::Write for Hash {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.0.write(s.as_bytes());
        Ok(())
    }
}

/// What each cell's trace is drawn from: the capture's kit settings and the cell's own, or every
/// cell's where one struck cell can reach the others (`cells_couple`). At Temper 0 a change to one
/// cell redraws its square alone.
fn signatures(patches: &Patches) -> [u64; CELLS] {
    let mut kit = Hash(DefaultHasher::new());
    let _ = write!(kit, "{:?}", patches.0);
    if cells_couple(&patches.0) {
        let _ = write!(kit, "{:?}", patches.1);
        return [kit.0.finish(); CELLS];
    }
    std::array::from_fn(|cell| {
        let mut own = Hash(kit.0.clone());
        let _ = write!(own, "{:?}", patches.1[cell]);
        own.0.finish()
    })
}

fn render(patches: &Patches, cell: usize, signature: u64) -> Trace {
    let mut shot = capture_cell(patches, cell, TRACE_RATE).into_iter();
    Trace::render(signature, || shot.next().unwrap_or(0.0))
}

/// Every cell's trace this frame: the one cached while its sound is unchanged, otherwise the stale
/// one while the new renders. `first`, the cell being edited, asks for its render before the rest,
/// so a knob turned redraws the square it plays first. Nothing for a cell playing no model.
pub fn all(
    ctx: &egui::Context,
    params: &MxmChaosDrumsParams,
    first: usize,
) -> [Option<Trace>; CELLS] {
    let patches = patches(params);
    let signatures = signatures(&patches);
    let mut found: [Option<Trace>; CELLS] = std::array::from_fn(|_| None);
    for cell in std::iter::once(first).chain((0..CELLS).filter(|&c| c != first)) {
        let signature = signatures[cell];
        let playing = available(params.cells[cell].model_id()).is_some();
        found[cell] = traces().get(ctx, cell, playing.then_some(signature), move || {
            render(&patches, cell, signature)
        });
    }
    found
}

/// Whether a cell is heard: not muted, and soloed when anything is.
pub fn heard(params: &MxmChaosDrumsParams, cell: usize) -> bool {
    let soloing = params.cells.iter().any(|c| c.solo.value());
    let p = &params.cells[cell];
    !p.mute.value() && (!soloing || p.solo.value())
}

/// Renders every cell's trace into the cache at once — for a test's pictures, which draw a few
/// frames and would otherwise catch the cache half filled.
#[cfg(test)]
pub fn warm(ctx: &egui::Context, params: &MxmChaosDrumsParams) {
    let patches = patches(params);
    let signatures = signatures(&patches);
    for (cell, signature) in signatures.into_iter().enumerate() {
        if available(params.cells[cell].model_id()).is_some() {
            traces().put(ctx, cell, render(&patches, cell, signature));
        }
    }
}
