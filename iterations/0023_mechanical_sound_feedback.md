# Iteration 0023: Mechanical Sound Feedback

## 📋 Objectives

Enhance the immersive experience by adding audio feedback. Satisfying mechanical "clicks" for typing and distinct warning sounds for errors significantly improve muscle memory reinforcement.

## 🎯 Deliverable

An integrated audio system that:
- Respects the `sound_enabled` flag in the configuration.
- Plays a subtle mechanical click on correct key presses.
- Plays a discrete "buzz" or different click on errors.
- Plays a "victory" sound when completing an exercise or lesson.

## ✅ Technical Tasks

### 1. Add `rodio` dependency
Add the audio playback library to `Cargo.toml`.

### 2. Audio Manager implementation
Create `src/audio.rs` to handle:
- Sound file loading (embedded or relative path).
- Asynchronous playback to avoid UI freezing.
- Volume control.

### 3. Integration with Input handlers
Call the audio manager from:
- `QwertyMode::handle_input`
- `VimLessonMode::handle_input`
- `SandboxMode::handle_input`

### 4. Configuration Check
Ensure the `ConfigManager` is consulted before playing any sound.

## 🎓 Acceptance Criteria

- [ ] Sounds are audible when `sound_enabled` is true.
- [ ] No sounds are played when `sound_enabled` is false.
- [ ] No noticeable latency between key press and sound.
- [ ] Different sounds for success, error, and completion.
- [ ] Application does not crash if audio device is unavailable.

## 📝 Developer Notes

**Estimated Time:** 3-4 hours

**Resources:** Use small OGG or WAV files for low latency. Consider embedding the sound bytes in the binary using `include_bytes!` for a portable "PWA-like" experience.
