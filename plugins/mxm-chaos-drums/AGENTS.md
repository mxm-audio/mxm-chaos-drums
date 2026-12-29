# AGENTS.md — plugins/mxm-chaos-drums

Parent: [`../AGENTS.md`](../AGENTS.md)

# Purpose

The nice-plug shell over `mxm-chaos-drums-dsp`: identity, the parameters, the host contract, note
ownership, the outputs, presets, the cells' names, Resample and Export, and the editor. **P3 and
P5** (2026-11-02): the first version the owner explores; Resample and Export, P3's last part,
2026-11-03.

# Ownership

- `src/lib.rs`: identity, the two layouts, `activate`, `reset`, `process`, note ownership and the
  gates, the note names and the preset loader; its tests hold the note laws and the identity.
- `src/params.rs`: the 41 parameters a cell and the kit's, their IDs, ranges and readings, the
  Init kit, and the conversion to the DSP's settings.
- `src/routes.rs`: the route parameters, four a cell and four for the kit, and their source lists
  (`Choice`).
- `src/preset.rs`: the `mxm_preset::Instrument` binding: Init, sparse routes, instance settings.
- `src/slot_names.rs`: the cells' names (mxm-drum-shell's `DrumSlots`) and the host's note names.
- `src/editor.rs`: the panel: the app bar, and eight cards — Cells (the 4×4 grid and the Pool), Kit,
  LFOs, Pitch, Charge, Feeds, Controls, Output — each one tree, measured and drawn through the
  collection's bindings, each knob's route stack (`Stack`) under it; its tests hold the opening size,
  the paging, the keyboard cursor (every square's M, S and model included), adding and offering
  routes, and the tree checks for every card in every model. `src/editor/traces.rs`: each square's
  waveform, its signature and its render.
- `src/telemetry.rs`: what the audio thread tells the editor (each cell's charge, each edge's flow,
  the Pool, the meter, the tempo) and the cells the editor asks to hear, all atomics, and Resample's
  signals (mxm-drum-shell's `Signals`).
- `src/capture.rs`: Resample's `Capturer`: the patch a capture renders from (`patches`, the mix
  neutral, the buses and choke groups off: the DSP's `capture_patches`) and the kit's name a pack
  takes. The capture thread, the bank and the
  state machine are mxm-drum-shell's `capture`; the capture and the frozen players the DSP's.
- `src/pack.rs`: Export's sample pack, each cell's one-shot at unity gain (mxm-drum-shell's `pack`
  writes it).
- `control-map.json`: Master and two LFOs on existing roles.
- `src/kits.rs` (tests only): the fifty factory kits' sparse design, the generator that balances
  them and writes `presets/`, the balance itself (Init's too), and the checks that hold the files.
- `presets/`: the fifty kits and their `order.txt`, written by `kits`, never by hand; `cargo xtask
  bundle` installs them for the plugin's version.

# Local Contracts

- **Identity.** `CLAP_ID` `dk.mxm.mxm-chaos-drums`, from `plugin_name!`; `VST3_CLASS_ID` its
  FNV-1a hash written out, held by `identity::the_vst3_class_id_is_the_clap_ids_hash`. Permanent.
- **Keys.** Cell keys 36–51 strike cells 1–16; touch keys 52–67 touch them. Every channel plays
  the kit. A part a key, thirty-two, through `mxm-part-routing`'s ownership: a total order picks
  the owner; a hit is its own velocity; an older press's late release is ignored; a host's choke
  finds a released note's tail.
- **Gates.** A cell's gate stays open while its owner holds the note, and closes at its release,
  a choke, CC123 or a flood. A note-on released at its own sample strikes with no gate, though
  ownership would hand it one; a touch let go at its own sample touches nothing. CC120 is panic, and
  a sample's group that holds it is panic alone: its notes are dropped, as the drum machine's
  (`panic_dominates_triggers_in_the_same_group`), since host order cannot say which came first and
  silence is the safe reading. The DSP's own order (resets, then notes) is for the events it is given.
  Wheel and pressure are the kit's: the highest any channel holds. A pitch curve on a cell key
  tunes that cell until its next strike.
- **No `powf` before the performance.** Every parameter that reaches a cell's state is a linear
  amount with its curve in the DSP (`curves`), unsmoothed by nice-plug; Level, Pan and Master alone
  are skewed gain, smoothed in the DSP's mix. `SAMPLE_ACCURATE_AUTOMATION` is on, so a block's
  settings hold for all of it and the performance does not depend on the host's block size.
- **Transport.** A start of the host's transport is a transport reset at the block's first sample
  when Reset on play is on (its default, the owner, 2026-11-02).
- **Layouts.** Main plus sixteen mono outputs first; stereo only second, which MXM Player takes. A
  stereo-only host folds every cell's Output to the main pair.
- **The host learns which outputs the cells are routed to** (`src/outputs.rs`, mxm-drum-shell's
  `outputs`, the MXM CLAP extension `dk.mxm.outputs-in-use/1` and VST3 interface `IOutputsInUse`,
  one source for both; the owner, 2026-11-19 and 2026-11-20), whatever layout is active, so it can
  give a cell on its own output a track.
- **Parameters.** 41 a cell (`cell_ids`), 33 for the kit (`KIT_IDS`): 689. Output and Resample are
  instance settings no preset carries; Choke group is a kit setting presets carry. Routes are stored sparsely.
  *Deviation:* four route slots a cell, as the drum machine's, so `routing_checks` does not apply.
  IDs free during pre-alpha.
- **Resample and Export**, as the drum machine's, through mxm-drum-shell: toggling Resample is a
  parameter edit that `process` serves (`Resample::service`, a pointer swap at most), the capture on
  the plugin's own thread, never nice-plug's shared background one (a task left on it against a
  destroyed instance takes the thread down for every other); engaged at activation, the kit is
  captured then. The shell keeps a capture across activations as installed in the engine, and this
  plugin makes a new kit each activation, so the new kit carries the old one's capture
  (`capture::carry_capture`) for the shell to keep, replace or take away. A capture is the patch's sound, not its history (the DSP's `capture`): only the
  mix, Dynamics, the choke groups and the buses stay live while frozen (the buses then feed no
  cell), so changing anything else is Resample off, edit, on. Export needs
  Resample engaged and writes the kit heard, under its name, to the default pack folder or one
  chosen. The pair sits in the app bar, moving into its `…` menu when the bar is narrow.
- **Init** is the defaults: the brief's kit on the drum machine's role map, every model it names,
  every route Off, Temper 0 (`params::INIT`). Its Levels are the brief's balance (`kits::balance`):
  equal loudness per hit, the noise cells (`kits::is_noise`: the hats, the maraca, Raw dust) 6 dB
  under it, the whole kit down as far as 6 dB where a quiet cell needs the room. A balance is a
  preset's Levels, never a change to a model's sound (the owner, 2026-11-03).
- **The fifty factory kits** (`kits`, the owner, 2026-11-03) are abstract and far apart ("this is
  abstract sounds. So go wild"), re-voiced across the whole catalogue once P4 had built it (the
  owner: "With all the new models we need to redo the 50 presets"; 430 cells moved onto a P4 model,
  the closest pair 10.2 dB apart): no two of them, nor any and Init, nearer than `ALIKE_DB` by
  `distance`, each cell's level-free spectral fingerprint over its attack, body and tail
  (`no_two_kits_sound_alike`). They keep Init's keys, the cells on 46 and 47 cutting each other,
  each cell moving only what its model reads; each file is complete, so
  no default reaches a shipped kit, and balanced as Init is, a droning cell 6 dB under too. Change a
  kit in the design and rerun the generator; a change to a model or a default shows as a kit to
  regenerate (`the_shipped_kits_are_their_designs`, `init_and_every_kit_are_balanced`).
- **Realtime.** The kit, its delay lines and the frame buffer are made in `activate`; `process`
  allocates nothing (one sample's events are a fixed array). At rest it runs none of the core, and it
  reports `Normal` only when no LFO reaches the performance (`Kit::lfo_reaches_performance`): a
  sleeping host freezes the LFOs, and a later strike would then play otherwise than in a host that
  kept calling, so a bounce would differ from what was heard. Otherwise `KeepAlive`. A callback of no frames applies its
  events at once, so its status is theirs: the play start's reset, the editor's auditions and the
  notes at timing 0 are one sample (`Notes::opening`), as a framed callback's first sample is; a
  sample that panics drops the auditions with its notes.

- **The editor.** The grid's squares select a cell and strike it at velocity 100 (a click, or
  OPEN), as the drum machine's cells do, and each carries its cell's compact `M` and `S` in its
  top right corner (the owner, 2026-11-03) and **its model selector at its foot** (the owner,
  2026-11-28: the model selector moved into the cells, the Model card dropped, the flow lines kept;
  `selector_sublabel_cut`, one search for the sixteen, what the model is made of in its hover), Solo
  and a model chosen selecting the cell too; nowhere else has Mute, Solo or the model. The charge
  fill and the flow marks between squares stay as they were. **Each square draws its cell's sound**
  (the owner, 2026-11-30: "the waveform display is a nice guide to the sound"): Resample's one-shot
  of the cell (the DSP's `capture_cell`), so it shows what Resample would play, never the lattice's
  live history; drawn as the other drum plugins' cells draw theirs (mxm-drum-shell's `kit::Traces`
  and `paint_trace`), behind the words, each on a plate, the name's see-through as Mute and
  Solo are (`over_trace`, `SEE_THROUGH`; the owner, 2026-11-30), the charge over it all;
  rendered off the frame, the cell being edited first. At Temper 0 a cell's change redraws its own
  square alone (`cells_couple`); above it, every square. A square is sized from what it holds
  (`square`): the widest made-up name beside M and S, the selector showing the widest model label
  whole, and the waveform's band between them (`TRACE_BAND`). The Pitch card holds what the Model card had besides: Coarse, Fine and their routes. A model shows only the controls it reads, under its own names; the
  Output card's All cells row writes every cell's Output in one gesture.
- **Routes sit on each knob's tucked bare `+` trigger** (the owner, 2026-11-03: a Routes card "have
  been tried a few times and abandoned every time"), over the cell's four route slots or the kit's,
  as the drum machine's: each modulatable knob carries a tucked bare `+` (`Stack::trigger_on_knob`)
  offering the sources not on it while a slot is free; adding takes a free slot (one aimed at that
  knob first) in one bracketed gesture and reveals the knob's bordered active route group
  (title-only header + rows) at the bottom of the card; removing switches the source off and keeps
  the depth. **An unrouted target takes zero vertical space** while its card reserves
  `Stack::min_width`. **Each `+` is a cursor stop** (`cell_modulate_key`, `kit_modulate_key`,
  `mxm_ui::navigation::at`) while it offers a source. A route aimed at a control the model does not
  read is drawn under its general name, `Tone (unused)`, with a hover warning, removable, never
  offered more. No Routes card may come back. The host and a route name a control by its general
  name (`GENERAL_NAMES`).

# Work Guidance

- A change to what the instrument does starts in the brief, then the DSP, then here.

# Verification

```bash
cargo test -p mxm-chaos-drums
cargo xtask bundle mxm-chaos-drums --release
clap-validator validate "target/bundled/mxm-chaos-drums.clap"   # 38 passed, 0 failed, 6 skipped (2026-11-05)
MXM_FLOORS=1 cargo test -p mxm-chaos-drums --lib tree_checks -- --nocapture   # every card's floor
MXM_PICTURES=after cargo test -p mxm-chaos-drums --lib tree_pictures -- --ignored   # review pictures, below the build's target folder
cargo test -p mxm-chaos-drums --release --lib write_the_factory_kits -- --ignored   # rewrites presets/
cargo test -p mxm-chaos-drums --release --lib init_and_every_kit_are_balanced -- --ignored --nocapture
cargo test -p mxm-chaos-drums --release --lib no_two_kits_sound_alike -- --ignored --nocapture
```

On Windows the validator is the patched build: upstream's refuses the installed kits' folder, and
fails the three preset-discovery tests
([known issue](https://github.com/mxm-audio/mxm-kit/blob/main/docs/known-issues.md#clap-validator-refuses-every-windows-preset-folder-as-not-absolute)).
Its parameter fuzz times out if a capture is slow (Resample engaged at activation captures
then), which `capture_cost` watches.

# Child DOX Index

None.
