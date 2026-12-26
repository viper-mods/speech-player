# Changelog

## v0.1.2-beta.4

- Added **Recently Heard Nearby** live NPC speech capture: polls nearby speaking NPCs every 200 ms via verified `AUDIO::IS_ANY_SPEECH_PLAYING` + `AUDIO::_GET_PLAYING_SPEECH_CONTEXT`, recovers the exact RAGE9 partial hash using the exact inverse of `finalize_joaat` (`unfinalize_joaat`), records up to 40 unique lines in a newest-first **Recently Heard Nearby** submenu at the top of the menu, and logs newly heard hashes to `viper_speech_player.log`. Players can immediately replay ANY line they hear an NPC speak in the world (confrontations, shoving/talking-down, phone calls, street banter) even if its context name hasn't been cracked from `audio.rpf` yet!

## v0.1.2-beta.3

- Stripped all unverified legacy GTA V context names from **Confront & Provoke** (27 entries) and **Ped Conversations** (27 entries) and populated both categories exclusively with **100% verified GTA VI `1.0.2.1` `audio.rpf` speech contexts** (`PLAYER_TOO_CLOSE`, `TOO_CLOSE`, `PLAYER_FOLLOWING`, `DEFENSIVE_SHOVE`, `TALKDOWN_*`, `FINAL_WARNING`, `LAST_WARNING`, `ANTISOCIAL_BEHAVIOR_RESPONSE*`, `PROVOKED_CONFUSED`, `LAW_INTERACT_CONFRONT`, `LISTENING_*`, `PHONE_MUTTER`, `GENERIC_FOLLOWUP`, `GENERIC_SEGUE`, `WHATEVER_*`, `CAN_I_HELP_YOU`, `BLUEGILL_BARTENDER`, etc.).
- Enabled per-category `DOES_CONTEXT_EXIST_FOR_THIS_PED` filtering by default (`only_supported = true`) with live `N ready` counts on every category row and automatic supported-first sorting so players never click silent entries.

## v0.1.2-beta.2

- Added two new speech categories — **Confront & Provoke** (28 contexts covering staring, following, trespassing, personal space, shouting threats/insults, winning disputes, and confrontation reactions) and **Ped Conversations** (35 contexts covering bartender/shop/tour banter, across-the-street chat, phone-call conversations #1–#4, and ambient social chatter) — bringing the catalog to **350+ total entries across 13 categories**, all dynamically scanned per ped in **Available For This Ped**.

## v0.1.2-beta.1

- Expanded the speech catalog from 20 verified GTA VI contexts (137 total) to **210+ verified GTA VI 1.0.2.1 `audio.rpf` speech contexts (290+ total)** covering passing street greetings (`GREET_DISMISSIVE`, `GREET_WARY`, `GREET_REJECT`, `GREET_SHOUTED`, `CAN_I_HELP_YOU`, `MOVE_ALONG`), altercations & bumps (`BUMP`, `BLOCKED`, `DODGE_CAR`, `TOO_CLOSE`, `DEFENSIVE_SHOVE`, `GENERIC_OUTRAGE_INSULT`, `INSULT_RESPONSE_DISMISSIVE`, `ANTISOCIAL_BEHAVIOR_RESPONSE`, `PROVOKED_CONFUSED`, `SHUT_UP`, `QUIT_IT`, `TALKDOWN_*`, verified street taunt `0x7544FF0B`), shock & panic (`ATTACKED_REACTION`, `CAUGHT_OFF_GUARD`, `COMBAT_FLEE`, `COMBAT_SURRENDER`, `SNAP_REACTION_*`), combat, police, and listening/ambient reactions — fixing ambient NPCs that previously appeared silent because GTA V context names don't exist in GTA VI.
- Added a top-level **Available For This Ped** submenu that dynamically filters all 290+ contexts via `DOES_CONTEXT_EXIST_FOR_THIS_PED` to show every working voice line for whichever NPC ped you are playing as, plus cross-category automatic fallback for `Play Speech` and `Play Random in Category`.
- Hardened `play_ambient_speech` to unmute disabled ambient speech on swapped/NPC peds (`IS_AMBIENT_SPEECH_DISABLED` + `_SET_SPEECH_DISABLED_FOR_PED` + `STOP_PED_SPEAKING`), clear colliding active speech when `Allow Repeat` is on, fall back to verified `SPEECH_PARAMS_FORCE` if a legacy preset fails, and retry up to 3 times on confirmed-available contexts to overcome RAGE9's `0x3B` chance-roll refusal.

## v0.1.1-beta.1

- Fixed `"Speech natives unavailable on this game build."` on GTA VI `1.0.2.1`: replaced the naive 160-byte linear handler scan (which missed `js near` cold identification blocks past +160 bytes in larger RAGE9 speech handlers) with proper RAGE9 `cmp dword [rcx+0x10], 0` + `js short`/`js near` branch-following verification (`viper_rt::command::decode_handler` + 12-byte prologue gap support) and an automatic `.pdata` hash-index fallback (`viper_rt::command::index_running_game`).
- Switched native resolution from all-or-nothing to granular per-native resolution with diagnostic logging in `viper.log`.
- Updated `viper` and `viper-rt` dependencies to the latest public VIper SDK (`4e6f1473`).

## v0.1.0

- Initial release of Voice Lines & Speech Player (`viper_speech_player`) for GTA VI (VIper).
- Added verified GTA VI 1.0.2.1 native speech engine (`PLAY_PED_AMBIENT_SPEECH_NATIVE` with 0x60-byte aligned request struct and partial JOAAT context hashing, `DOES_CONTEXT_EXIST_FOR_THIS_PED`, `STOP_CURRENT_PLAYING_SPEECH`, `IS_ANY_SPEECH_PLAYING`, and `PLAY_PAIN`) with fail-closed runtime handler hash verification.
- Added 137 categorized voice lines and pain vocalizations across 11 categories, live per-ped availability badges, searchable menu, 8 speech style presets, optional voice override, rebindable quick-play hotkeys, and custom VIper Launcher settings UI.
