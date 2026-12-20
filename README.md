# Voice Lines & Speech Player (`viper_speech_player`)

Play **135+ categorized GTA VI character voice lines, ambient speech, and vocalizations** as **Jason, Lucia, or any NPC ped** you are currently playing as.

## Features

- **Works for Jason, Lucia, and Any NPC**: Defaults to `Current Ped (Auto)` so whichever character or NPC model you are playing automatically speaks using their own native voice bank.
- **Live Per-Ped Availability Detection**: Queries `AUDIO::DOES_CONTEXT_EXIST_FOR_THIS_PED` on your active character so categories show how many lines are available for your current ped and highlight ready lines.
- **Instant Controls**:
  - **Play Speech**: Replays your last chosen line (or picks a random supported line from your Quick Category).
  - **Play Random in Category**: Automatically prefers lines confirmed for your current ped's voice.
  - **Stop Speech**: Immediately silences active speech via `AUDIO::STOP_CURRENT_PLAYING_SPEECH`.
- **11 Rich Categories (137 total lines & vocalizations)**:
  1. Greet & Social
  2. Farewell & Dismiss
  3. Thanks & Compliment
  4. Taunt & Insult
  5. Rant & Angry
  6. Shock & Panic
  7. Combat & Shootout
  8. Police & Wanted
  9. Driving & Road Rage
  10. Reactions & Ambient
  11. Pain & Effort (`AUDIO::PLAY_PAIN` 0-13, works on every ped)
- **Search All Speech Lines**: Built-in live search across all 135+ entries by label or RAGE context name.
- **8 Speech Style Presets**: Force Normal, Standard (Scripts), Force Shouted, Force Frontend, Force Normal Clear, Interrupt, Interrupt Shouted, and Force Megaphone.
- **Optional Voice Override**: Keep `Auto` or test `Jason`, `Lucia`, or any custom RAGE voice bank name / hex hash.
- **Rebindable Hotkeys**: Menu key auto-assigned in VIper's **Key Bindings** tab (`F5`-`F12`), plus optional unbound hotkeys for `play_speech`, `play_random`, `stop_speech`, and `cycle_category`.
- **Custom Launcher UI**: Configure defaults directly inside the VIper Launcher's **Installed Mods** tab.

## Building

```sh
cargo test --target $(rustc -vV | awk '/host:/ {print $2}')
cargo build --release
python3 ../../scripts/pe-check.py --strict target/x86_64-pc-windows-msvc/release/viper_speech_player.dll
```
