//! Verified GTA VI (1.0.2.1) native ped speech & vocalization engine.
//!
//! Calls GTA VI's RAGE9 script command handlers directly via `viper_rt::command::invoke`,
//! with fail-closed runtime hash verification before invoking any handler:
//! - `AUDIO::PLAY_PED_AMBIENT_SPEECH_NATIVE` (`0xD72BDB9D71FB0122`, RVA `0x04BF3050`)
//! - `AUDIO::DOES_CONTEXT_EXIST_FOR_THIS_PED` (`0x686575CC36EAAA0C`, RVA `0x04BF3580`)
//! - `AUDIO::STOP_CURRENT_PLAYING_SPEECH` (`0x907E26F2862D0F19`, RVA `0x04BF9AF0`)
//! - `AUDIO::IS_ANY_SPEECH_PLAYING` (`0xA05C61368D6F8DCA`, RVA `0x04BF5580`)
//! - `AUDIO::PLAY_PAIN` (`0xFC75A31343651E99`, RVA `0x04BF2E40`)

use alloc::string::{String, ToString};

#[cfg(not(test))]
use core::sync::atomic::{AtomicU8, Ordering};
#[cfg(not(test))]
use viper_rt::command::{self as raw, Args, Handle};
#[cfg(not(test))]
use viper_rt::link::game_addr;

/// Verified GTA VI 1.0.2.1 native hashes and handler RVAs (from `profiles/natives.1.0.2.1.json`).
pub const HASH_PLAY_PED_AMBIENT_SPEECH: u64 = 0xD72B_DB9D_71FB_0122;
pub const RVA_PLAY_PED_AMBIENT_SPEECH: u32 = 0x04BF_3050;

pub const HASH_DOES_CONTEXT_EXIST: u64 = 0x6865_75CC_36EA_AA0C;
pub const RVA_DOES_CONTEXT_EXIST: u32 = 0x04BF_3580;

pub const HASH_STOP_CURRENT_SPEECH: u64 = 0x907E_26F2_862D_0F19;
pub const RVA_STOP_CURRENT_SPEECH: u32 = 0x04BF_9AF0;

pub const HASH_IS_ANY_SPEECH_PLAYING: u64 = 0xA05C_6136_8D6F_8DCA;
pub const RVA_IS_ANY_SPEECH_PLAYING: u32 = 0x04BF_5580;

pub const HASH_PLAY_PAIN: u64 = 0xFC75_A313_4365_1E99;
pub const RVA_PLAY_PAIN: u32 = 0x04BF_2E40;

/// Verified protagonist ambient voice hashes (`joaat("jason")`, `joaat("lucia")`).
pub const VOICE_HASH_JASON: u32 = 0x257E_5BAC;
pub const VOICE_HASH_LUCIA: u32 = 0x2FE5_AF54;

/// Un-finalized RAGE `atPartialStringHash` (lowercase ASCII, backslash -> slash).
///
/// GTA VI's `PLAY_PED_AMBIENT_SPEECH_NATIVE` filler (`0x142AAA9E0`) copies `+0x10` straight into
/// `audSpeechInitParams+0x130`, where the speech engine binary-searches `.dat` context tables by
/// the **partial** hash and applies the JOAAT finalizer itself.
#[inline]
pub const fn partial_joaat(s: &str) -> u32 {
    let bytes = s.as_bytes();
    let mut h: u32 = 0;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        let c = if b >= b'A' && b <= b'Z' {
            b + 32
        } else if b == b'\\' {
            b'/'
        } else {
            b
        };
        h = h.wrapping_add(c as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
        i += 1;
    }
    h
}

/// Final avalanche mix of RAGE's Jenkins one-at-a-time hash.
#[inline]
pub const fn finalize_joaat(mut h: u32) -> u32 {
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

/// Full finalized RAGE JOAAT hash (used for voice bank names and speech param presets).
#[inline]
pub const fn joaat(s: &str) -> u32 {
    finalize_joaat(partial_joaat(s))
}

/// Speech parameter presets (`SetSpeechParams` at `request + 0x1C`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechStyle {
    Force,
    Standard,
    ForceShouted,
    ForceFrontend,
    ForceNormalClear,
    Interrupt,
    InterruptShouted,
    ForceMegaphone,
}

impl SpeechStyle {
    pub const ALL: &'static [SpeechStyle] = &[
        SpeechStyle::Force,
        SpeechStyle::Standard,
        SpeechStyle::ForceShouted,
        SpeechStyle::ForceFrontend,
        SpeechStyle::ForceNormalClear,
        SpeechStyle::Interrupt,
        SpeechStyle::InterruptShouted,
        SpeechStyle::ForceMegaphone,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            SpeechStyle::Force => "force",
            SpeechStyle::Standard => "standard",
            SpeechStyle::ForceShouted => "shouted",
            SpeechStyle::ForceFrontend => "frontend",
            SpeechStyle::ForceNormalClear => "normal_clear",
            SpeechStyle::Interrupt => "interrupt",
            SpeechStyle::InterruptShouted => "interrupt_shouted",
            SpeechStyle::ForceMegaphone => "megaphone",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            SpeechStyle::Force => "Force Normal (Default)",
            SpeechStyle::Standard => "Standard (Scripts)",
            SpeechStyle::ForceShouted => "Force Shouted",
            SpeechStyle::ForceFrontend => "Force Frontend (Loud)",
            SpeechStyle::ForceNormalClear => "Force Normal Clear",
            SpeechStyle::Interrupt => "Interrupt Current",
            SpeechStyle::InterruptShouted => "Interrupt Shouted",
            SpeechStyle::ForceMegaphone => "Force Megaphone",
        }
    }

    pub const fn preset_hash(self) -> u32 {
        match self {
            // Verified in GTA VI 1.0.2.1 (`SPEECH_PARAMS_FORCE` = 0xF85DD899)
            SpeechStyle::Force => joaat("SPEECH_PARAMS_FORCE"),
            // Verified in GTA VI 1.0.2.1 scripts (`SPEECH_PARAMS_BEAT` = 0xA7D938A5)
            SpeechStyle::Standard => joaat("SPEECH_PARAMS_BEAT"),
            SpeechStyle::ForceShouted => joaat("SPEECH_PARAMS_FORCE_SHOUTED"),
            SpeechStyle::ForceFrontend => joaat("SPEECH_PARAMS_FORCE_FRONTEND"),
            SpeechStyle::ForceNormalClear => joaat("SPEECH_PARAMS_FORCE_NORMAL_CLEAR"),
            SpeechStyle::Interrupt => joaat("SPEECH_PARAMS_INTERRUPT"),
            SpeechStyle::InterruptShouted => joaat("SPEECH_PARAMS_INTERRUPT_SHOUTED"),
            SpeechStyle::ForceMegaphone => joaat("SPEECH_PARAMS_FORCE_MEGAPHONE"),
        }
    }

    pub fn from_id(s: &str) -> Option<Self> {
        let lower = s.trim().to_ascii_lowercase();
        match lower.as_str() {
            "force" | "force_normal" | "speech_params_force" => Some(SpeechStyle::Force),
            "standard" | "beat" | "scripts" | "speech_params_standard" => Some(SpeechStyle::Standard),
            "shouted" | "force_shouted" | "speech_params_force_shouted" => Some(SpeechStyle::ForceShouted),
            "frontend" | "force_frontend" | "speech_params_force_frontend" => Some(SpeechStyle::ForceFrontend),
            "normal_clear" | "force_normal_clear" => Some(SpeechStyle::ForceNormalClear),
            "interrupt" | "speech_params_interrupt" => Some(SpeechStyle::Interrupt),
            "interrupt_shouted" | "speech_params_interrupt_shouted" => Some(SpeechStyle::InterruptShouted),
            "megaphone" | "force_megaphone" | "speech_params_force_megaphone" => Some(SpeechStyle::ForceMegaphone),
            _ => None,
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&x| x == self).unwrap_or(0)
    }

    pub fn from_index(idx: usize) -> Self {
        Self::ALL.get(idx).copied().unwrap_or(SpeechStyle::Force)
    }
}

/// Optional voice bank override. `Auto` (`0`) uses the player ped's own active voice
/// (works automatically for Jason, Lucia, and any NPC ped the player is playing as).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VoiceOverride {
    Auto,
    Jason,
    Lucia,
    Custom(String),
}

impl VoiceOverride {
    pub fn parse(raw: &str) -> Self {
        let t = raw.trim();
        if t.is_empty() || t.eq_ignore_ascii_case("auto") || t.eq_ignore_ascii_case("own") || t == "0" {
            return VoiceOverride::Auto;
        }
        if t.eq_ignore_ascii_case("jason") {
            return VoiceOverride::Jason;
        }
        if t.eq_ignore_ascii_case("lucia") {
            return VoiceOverride::Lucia;
        }
        VoiceOverride::Custom(t.to_string())
    }

    pub fn to_setting_string(&self) -> String {
        match self {
            VoiceOverride::Auto => "auto".to_string(),
            VoiceOverride::Jason => "jason".to_string(),
            VoiceOverride::Lucia => "lucia".to_string(),
            VoiceOverride::Custom(name) => name.clone(),
        }
    }

    pub fn label(&self) -> String {
        match self {
            VoiceOverride::Auto => "Current Ped (Auto)".to_string(),
            VoiceOverride::Jason => "Jason (Override)".to_string(),
            VoiceOverride::Lucia => "Lucia (Override)".to_string(),
            VoiceOverride::Custom(name) => alloc::format!("Custom: {name}"),
        }
    }

    /// Returns the finalized voice bank hash for `request + 0x14` (`0` = ped's own voice).
    pub fn voice_hash(&self) -> u32 {
        match self {
            VoiceOverride::Auto => 0,
            VoiceOverride::Jason => VOICE_HASH_JASON,
            VoiceOverride::Lucia => VOICE_HASH_LUCIA,
            VoiceOverride::Custom(name) => {
                if let Some(hex) = name.strip_prefix("0x").or_else(|| name.strip_prefix("0X")) {
                    u32::from_str_radix(hex, 16).unwrap_or_else(|_| joaat(name))
                } else {
                    joaat(name)
                }
            }
        }
    }

    pub fn is_auto(&self) -> bool {
        matches!(self, VoiceOverride::Auto)
    }

    pub fn preset_index(&self) -> usize {
        match self {
            VoiceOverride::Auto => 0,
            VoiceOverride::Jason => 1,
            VoiceOverride::Lucia => 2,
            VoiceOverride::Custom(_) => 3,
        }
    }

    pub fn from_preset_index(idx: usize, existing_custom: Option<&str>) -> Self {
        match idx {
            0 => VoiceOverride::Auto,
            1 => VoiceOverride::Jason,
            2 => VoiceOverride::Lucia,
            _ => match existing_custom {
                Some(s) if !s.trim().is_empty() => VoiceOverride::Custom(s.trim().to_string()),
                _ => VoiceOverride::Auto,
            },
        }
    }
}

/// Exact 0x60-byte aligned request buffer for GTA VI 1.0.2.1 `AUDIO::PLAY_PED_AMBIENT_SPEECH_NATIVE`.
///
/// The engine filler (`0x142AAA9E0`) reads up to `+0x4F`, so zero-initializing `0x60` bytes
/// prevents stack garbage from leaking into `params + 0x84` or triggering the extra setter at `+0x4C`.
#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SpeechRequest {
    pub bytes: [u8; 0x60],
}

impl SpeechRequest {
    pub fn pack(
        context_partial_hash: u32,
        voice_hash: u32,
        variation: i32,
        preset_hash: u32,
        allow_repeat: bool,
    ) -> Self {
        let mut bytes = [0u8; 0x60];
        bytes[0x10..0x14].copy_from_slice(&context_partial_hash.to_le_bytes());
        bytes[0x14..0x18].copy_from_slice(&voice_hash.to_le_bytes());
        bytes[0x18..0x1C].copy_from_slice(&(variation as u32).to_le_bytes());
        bytes[0x1C..0x20].copy_from_slice(&preset_hash.to_le_bytes());
        // Script defaults: +0x20 = 0, +0x24 = 4, +0x28 = 2
        bytes[0x24..0x28].copy_from_slice(&4u32.to_le_bytes());
        bytes[0x28..0x2C].copy_from_slice(&2u32.to_le_bytes());
        // Script flags: +0x40 = 2, +0x44 = 1, +0x45 = no_repeat (0 allows repeat), +0x46 = 1
        bytes[0x40] = 2;
        bytes[0x44] = 1;
        bytes[0x45] = if allow_repeat { 0 } else { 1 };
        bytes[0x46] = 1;
        Self { bytes }
    }
}

/// Fail-closed runtime verification state for the 5 speech native handlers.
/// `0` = unchecked, `1` = verified ok, `2` = hash mismatch (disabled safely).
#[cfg(not(test))]
static NATIVES_STATE: AtomicU8 = AtomicU8::new(0);

/// Checks that the function at `rva` contains the exact 8-byte little-endian `expected_hash`
/// in its `movabs reg, imm64` identification stub (first 160 bytes of the handler).
#[cfg(not(test))]
fn verify_handler_hash(rva: u32, expected_hash: u64) -> bool {
    let addr = game_addr(rva);
    if addr == 0 {
        return false;
    }
    let needle = expected_hash.to_le_bytes();
    // SAFETY: `rva` is a verified code RVA in the game image; we only read 160 bytes.
    let slice = unsafe { core::slice::from_raw_parts(addr as *const u8, 160) };
    slice.windows(8).any(|w| w == needle)
}

/// Verifies all 5 GTA VI speech native handlers once per session.
#[cfg(not(test))]
pub fn natives_ready() -> bool {
    match NATIVES_STATE.load(Ordering::Acquire) {
        1 => true,
        2 => false,
        _ => {
            let ok = verify_handler_hash(RVA_PLAY_PED_AMBIENT_SPEECH, HASH_PLAY_PED_AMBIENT_SPEECH)
                && verify_handler_hash(RVA_DOES_CONTEXT_EXIST, HASH_DOES_CONTEXT_EXIST)
                && verify_handler_hash(RVA_STOP_CURRENT_SPEECH, HASH_STOP_CURRENT_SPEECH)
                && verify_handler_hash(RVA_IS_ANY_SPEECH_PLAYING, HASH_IS_ANY_SPEECH_PLAYING)
                && verify_handler_hash(RVA_PLAY_PAIN, HASH_PLAY_PAIN);
            NATIVES_STATE.store(if ok { 1 } else { 2 }, Ordering::Release);
            if !ok {
                viper::log!("speech-player: native handler verification failed; speech calls disabled");
            }
            ok
        }
    }
}

/// Queries `AUDIO::DOES_CONTEXT_EXIST_FOR_THIS_PED(ped, hash, false)` for the ped's own voice.
/// Checks the partial hash first (GTA VI native format) and falls back to the finalized hash.
#[cfg(not(test))]
pub fn does_context_exist_for_ped(ped: Handle, context_name: &str) -> bool {
    if ped.is_none() || !natives_ready() {
        return false;
    }
    let partial = partial_joaat(context_name);
    let full = finalize_joaat(partial);
    for hash in [partial, full] {
        let mut a = Args::new();
        a.handle(ped).u32(hash).bool(false);
        // SAFETY: verified handler `AUDIO::DOES_CONTEXT_EXIST_FOR_THIS_PED` (Handle, u32, bool) -> bool.
        let res = unsafe { raw::invoke(game_addr(RVA_DOES_CONTEXT_EXIST), &a, 1) };
        if res.bool() {
            return true;
        }
    }
    false
}

/// Plays an ambient speech line on `ped` via `AUDIO::PLAY_PED_AMBIENT_SPEECH_NATIVE`.
///
/// Returns `true` if the game engine accepted and queued/started the speech line.
#[cfg(not(test))]
pub fn play_ambient_speech(
    ped: Handle,
    context_name: &str,
    voice_hash: u32,
    style: SpeechStyle,
    allow_repeat: bool,
) -> bool {
    if ped.is_none() || !natives_ready() {
        return false;
    }
    let partial = partial_joaat(context_name);
    let req = SpeechRequest::pack(partial, voice_hash, -1, style.preset_hash(), allow_repeat);
    let mut a = Args::new();
    a.handle(ped).ptr(req.bytes.as_ptr());
    // SAFETY: verified handler `AUDIO::PLAY_PED_AMBIENT_SPEECH_NATIVE` (Handle, *const SpeechRequest) -> bool.
    let res = unsafe { raw::invoke(game_addr(RVA_PLAY_PED_AMBIENT_SPEECH), &a, 1) };
    res.bool()
}

/// Stops any currently playing speech on `ped` via `AUDIO::STOP_CURRENT_PLAYING_SPEECH(ped, 0)`.
#[cfg(not(test))]
pub fn stop_current_speech(ped: Handle) {
    if ped.is_none() || !natives_ready() {
        return;
    }
    let mut a = Args::new();
    a.handle(ped).i32(0);
    // SAFETY: verified handler `AUDIO::STOP_CURRENT_PLAYING_SPEECH` (Handle, i32) -> ().
    unsafe { raw::invoke(game_addr(RVA_STOP_CURRENT_SPEECH), &a, 0) };
}

/// Returns `true` if any speech is currently playing on `ped`.
#[cfg(not(test))]
pub fn is_speech_playing(ped: Handle) -> bool {
    if ped.is_none() || !natives_ready() {
        return false;
    }
    let mut a = Args::new();
    a.handle(ped);
    // SAFETY: verified handler `AUDIO::IS_ANY_SPEECH_PLAYING` (Handle) -> bool.
    unsafe { raw::invoke(game_addr(RVA_IS_ANY_SPEECH_PLAYING), &a, 1) }.bool()
}

/// Triggers a numbered native pain/effort vocalization (`0..=13`) on `ped` via `AUDIO::PLAY_PAIN`.
#[cfg(not(test))]
pub fn play_pain(ped: Handle, pain_id: i32, intensity: f32) -> bool {
    if ped.is_none() || !natives_ready() {
        return false;
    }
    let mut a = Args::new();
    a.handle(ped)
        .i32(pain_id.clamp(0, 13))
        .f32(intensity.clamp(1.0, 100.0))
        .bool(false);
    // SAFETY: verified handler `AUDIO::PLAY_PAIN` (Handle, i32, f32, bool) -> ().
    unsafe { raw::invoke(game_addr(RVA_PLAY_PAIN), &a, 0) };
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verified_gta6_partial_and_full_hashes() {
        assert_eq!(partial_joaat("greet_friendly"), 0x9123_729A);
        assert_eq!(partial_joaat("GREET_FRIENDLY"), 0x9123_729A);
        assert_eq!(partial_joaat("get_lost"), 0xD9AC_CC72);
        assert_eq!(partial_joaat("generic_curse_high"), 0xD24F_F087);
        assert_eq!(partial_joaat("generic_shocked"), 0x080A_D4ED);

        assert_eq!(joaat("jason"), VOICE_HASH_JASON);
        assert_eq!(joaat("lucia"), VOICE_HASH_LUCIA);
        assert_eq!(joaat("SPEECH_PARAMS_FORCE"), 0xF85D_D899);
        assert_eq!(joaat("SPEECH_PARAMS_BEAT"), 0xA7D9_38A5);
    }

    #[test]
    fn speech_request_layout_matches_1021_filler() {
        let req = SpeechRequest::pack(
            partial_joaat("greet_friendly"),
            0,
            -1,
            SpeechStyle::Force.preset_hash(),
            true,
        );
        assert_eq!(core::mem::size_of::<SpeechRequest>(), 0x60);
        assert_eq!(core::mem::align_of::<SpeechRequest>(), 16);
        assert_eq!(u32::from_le_bytes(req.bytes[0x10..0x14].try_into().unwrap()), 0x9123_729A);
        assert_eq!(u32::from_le_bytes(req.bytes[0x14..0x18].try_into().unwrap()), 0);
        assert_eq!(u32::from_le_bytes(req.bytes[0x18..0x1C].try_into().unwrap()), u32::MAX);
        assert_eq!(u32::from_le_bytes(req.bytes[0x1C..0x20].try_into().unwrap()), 0xF85D_D899);
        assert_eq!(u32::from_le_bytes(req.bytes[0x24..0x28].try_into().unwrap()), 4);
        assert_eq!(u32::from_le_bytes(req.bytes[0x28..0x2C].try_into().unwrap()), 2);
        assert_eq!(req.bytes[0x40], 2);
        assert_eq!(req.bytes[0x44], 1);
        assert_eq!(req.bytes[0x45], 0); // allow_repeat = true
        assert_eq!(req.bytes[0x46], 1);
        assert_eq!(req.bytes[0x47], 0);
        assert_eq!(u32::from_le_bytes(req.bytes[0x48..0x4C].try_into().unwrap()), 0);
        assert_eq!(u32::from_le_bytes(req.bytes[0x4C..0x50].try_into().unwrap()), 0);

        let no_rep = SpeechRequest::pack(0x1234, VOICE_HASH_LUCIA, -1, SpeechStyle::Standard.preset_hash(), false);
        assert_eq!(u32::from_le_bytes(no_rep.bytes[0x14..0x18].try_into().unwrap()), VOICE_HASH_LUCIA);
        assert_eq!(no_rep.bytes[0x45], 1); // allow_repeat = false
    }

    #[test]
    fn speech_style_round_trip() {
        for &style in SpeechStyle::ALL {
            assert_eq!(SpeechStyle::from_id(style.id()), Some(style));
            assert_eq!(SpeechStyle::from_index(style.index()), style);
        }
    }

    #[test]
    fn voice_override_parsing() {
        assert_eq!(VoiceOverride::parse("auto"), VoiceOverride::Auto);
        assert_eq!(VoiceOverride::parse(""), VoiceOverride::Auto);
        assert_eq!(VoiceOverride::parse("0"), VoiceOverride::Auto);
        assert_eq!(VoiceOverride::parse("jason"), VoiceOverride::Jason);
        assert_eq!(VoiceOverride::parse("LUCIA"), VoiceOverride::Lucia);
        assert_eq!(VoiceOverride::parse("jason").voice_hash(), VOICE_HASH_JASON);
        assert_eq!(VoiceOverride::parse("lucia").voice_hash(), VOICE_HASH_LUCIA);
        assert_eq!(VoiceOverride::parse("0x257E5BAC").voice_hash(), VOICE_HASH_JASON);
        assert_eq!(VoiceOverride::parse("jason_01").voice_hash(), joaat("jason_01"));
    }
}
