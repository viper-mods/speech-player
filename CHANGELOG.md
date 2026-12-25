# Changelog

## v0.1.1-beta.1

- Fixed `"Speech natives unavailable on this game build."` on GTA VI `1.0.2.1`: replaced the naive 160-byte linear handler scan (which missed `js near` cold identification blocks past +160 bytes in larger RAGE9 speech handlers) with proper RAGE9 `cmp dword [rcx+0x10], 0` + `js short`/`js near` branch-following verification (`viper_rt::command::decode_handler` + 12-byte prologue gap support) and an automatic `.pdata` hash-index fallback (`viper_rt::command::index_running_game`).
- Switched native resolution from all-or-nothing to granular per-native resolution with diagnostic logging in `viper.log`.
- Updated `viper` and `viper-rt` dependencies to the latest public VIper SDK (`4e6f1473`).

## v0.1.0

- Initial release of Voice Lines & Speech Player (`viper_speech_player`) for GTA VI (VIper).
- Added verified GTA VI 1.0.2.1 native speech engine (`PLAY_PED_AMBIENT_SPEECH_NATIVE` with 0x60-byte aligned request struct and partial JOAAT context hashing, `DOES_CONTEXT_EXIST_FOR_THIS_PED`, `STOP_CURRENT_PLAYING_SPEECH`, `IS_ANY_SPEECH_PLAYING`, and `PLAY_PAIN`) with fail-closed runtime handler hash verification.
- Added 137 categorized voice lines and pain vocalizations across 11 categories, live per-ped availability badges, searchable menu, 8 speech style presets, optional voice override, rebindable quick-play hotkeys, and custom VIper Launcher settings UI.
