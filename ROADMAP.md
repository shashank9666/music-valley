# Music Valley — Complete Product Roadmap

## Product direction

Music Valley should feel like a friendly piano-learning studio rather than only a keyboard visualizer. The core loop should be:

> Choose a lesson or song → understand the notes → play with feedback → record the attempt → review progress → improve.

---

## 1. Clear visual identity and theme system
- **Midnight Studio**, **Paper Studio**, **Liquid Glass**, **Sunset**, **Forest**, **High Contrast**, **OLED Black**, and **Custom Theme** with live preview & contrast checks.
- Design tokens for layered surfaces, spacing (4/8/12/16/24/32/48 px), and control heights (32/40/48 px).

## 2. Layout & Transport
- Responsive top navigation (Studio, Learn, Create, Tools, Help), project title + unsaved indicator, and toast notifications.
- Transport bar: Master mute, metronome accent, count-in, tap tempo, tempo presets, time/key/scale signatures, loop region, undo/redo.
- Piano area: Zoom, mini-map, middle-C highlight, chord-name overlay, scale/chord highlight modes.

## 3. Piano Interaction & Audio Engine
- MIDI keyboard input, velocity, sustain, pitch bend, modulation, latency calibration, focus-safe input.
- Multi-instrument synth (Piano, Electric Piano, Organ, Synth Lead/Pad, Strings, Bass, Guitar, Marimba, Drums) + Reverb, Delay, Chorus, EQ, Limiter.

## 4. Learning Mode & Song Library
- Guided onboarding, note/rhythm/chord/scale/sight-reading/ear-training lessons.
- Falling notes, sheet music, piano-roll, speed slowdown (25%–100%), loop measure, accuracy & timing feedback, XP/streaks/badges.
- Song library with MIDI & MusicXML import/export.

## 5. Recording Studio & Composition Tools
- Multi-track timeline, piano-roll MIDI editor, quantization, humanization, take comping.
- Chord/scale/progression/arpeggiator/melody tools, Circle of Fifths.

## 6. Implementation Phases
- **Phase 1 — Finish the foundation**: Design tokens, responsive layout, tooltips, undo/redo, autosave, project metadata, keyboard navigation, settings, audio/MIDI error handling.
- **Phase 2 — Make practice excellent**: Lesson player, falling notes, slowdown, looping, timing feedback, progress dashboard.
- **Phase 3 — Make it a real studio**: Multi-track, MIDI editor, effects, instrument presets, MIDI/MusicXML/WAV/PDF/video export.
- **Phase 4 — Make it distinctive**: Chord/scale tools, song library, custom theme editor, achievements.
- **Phase 5 — Release quality**: Automated tests, crash recovery, installer, accessibility & latency review.
