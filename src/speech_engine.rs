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
use core::sync::atomic::{AtomicU8, AtomicUsize, Ordering};
#[cfg(not(test))]
use viper_rt::command::{self as raw, Args, GameImage, Handle};
#[cfg(not(test))]
use viper_rt::link::{game_addr, game_base};
#[cfg(not(test))]
use viper_rt::sys;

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

pub const HASH_IS_AMBIENT_SPEECH_DISABLED: u64 = 0x95D3_C000_6CD3_D2F6;
pub const RVA_IS_AMBIENT_SPEECH_DISABLED: u32 = 0x04BF_42C0;

pub const HASH_SET_SPEECH_DISABLED_FOR_PED: u64 = 0xEF70_C8D8_58AD_D389;
pub const RVA_SET_SPEECH_DISABLED_FOR_PED: u32 = 0x04BF_9530;

pub const HASH_STOP_PED_SPEAKING: u64 = 0xAADF_1C2C_629B_28BF;
pub const RVA_STOP_PED_SPEAKING: u32 = 0x04BF_8B40;

pub const HASH_GET_PLAYING_SPEECH_CONTEXT: u64 = 0x56C9_2433_B567_1DD7;
pub const RVA_GET_PLAYING_SPEECH_CONTEXT: u32 = 0x04BF_4970;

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

/// Exact mathematical inverse of [`finalize_joaat`].
///
/// Recovers the un-finalized RAGE `atPartialStringHash` from a finalized 32-bit JOAAT hash
/// (such as the value returned by `AUDIO::_GET_PLAYING_SPEECH_CONTEXT`), so captured nearby NPC
/// speech can be replayed directly via `AUDIO::PLAY_PED_AMBIENT_SPEECH_NATIVE` even when its
/// original string name is unknown.
#[inline]
pub const fn unfinalize_joaat(mut h: u32) -> u32 {
    // Inverse of h = h + (h << 15) = h * 0x0000_8001 (mod 2^32)
    h = h.wrapping_mul(0x3FFF_8001);
    // Inverse of h ^= h >> 11 (since 11 * 3 >= 32, two passes invert it exactly)
    h ^= h >> 11;
    h ^= h >> 22;
    // Inverse of h = h + (h << 3) = h * 9 (mod 2^32)
    h.wrapping_mul(0x38E3_8E39)
}

/// Full finalized RAGE JOAAT hash (used for voice bank names and speech param presets).
#[inline]
pub const fn joaat(s: &str) -> u32 {
    finalize_joaat(partial_joaat(s))
}

/// One speech context captured live from a nearby speaking NPC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeardSpeech {
    pub partial_hash: u32,
    pub full_hash: u32,
    pub known_label: Option<&'static str>,
    pub speaker_model: u64,
}

/// Deduplicated newest-first ring buffer of recently heard nearby NPC speech contexts.
#[derive(Clone, Debug, Default)]
pub struct HeardBuffer {
    entries: alloc::vec::Vec<HeardSpeech>,
}

impl HeardBuffer {
    pub const MAX_ENTRIES: usize = 40;

    pub fn new() -> Self {
        Self {
            entries: alloc::vec::Vec::new(),
        }
    }

    /// Inserts or promotes `item` to the front (most recent). Returns `true` if `partial_hash`
    /// was not previously in the buffer (first time heard this session / since clear).
    pub fn record(&mut self, item: HeardSpeech) -> bool {
        if item.partial_hash == 0 {
            return false;
        }
        if let Some(pos) = self
            .entries
            .iter()
            .position(|e| e.partial_hash == item.partial_hash)
        {
            self.entries.remove(pos);
            self.entries.insert(0, item);
            return false;
        }
        self.entries.insert(0, item);
        if self.entries.len() > Self::MAX_ENTRIES {
            self.entries.truncate(Self::MAX_ENTRIES);
        }
        true
    }

    pub fn entries(&self) -> &[HeardSpeech] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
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

/// Bytes at the start of a native handler scanned for `cmp dword ptr [rcx+10h], 0`.
pub const NATIVE_PROLOGUE_WINDOW: usize = 80;
/// Maximum gap (in bytes) between `cmp dword ptr [rcx+10h], 0` and `js short`/`js near`.
pub const NATIVE_JS_GAP_WINDOW: usize = 12;
/// Bytes scanned at the `js` target for `movabs r64, imm64` (`48/49 B8..BF <u64>`).
pub const NATIVE_ID_BLOCK_WINDOW: usize = 40;

/// Decodes a RAGE9 self-identifying native handler starting at `rva`.
///
/// Follows the canonical GTA VI 1.0.2.1 handler prologue:
/// `cmp dword ptr [rcx+10h], 0` (`83 79 10 00`), followed within 12 bytes by
/// `js short` (`78 rel8`) or `js near` (`0F 88 rel32`), jumping to the identification block
/// (which may be well past +160 bytes in larger handlers) containing `movabs r64, imm64`.
///
/// Returns `Some((native_hash, movabs_rva))` if the handler matches.
pub fn decode_native_stub<'a, F>(rva: u32, mut read_at: F) -> Option<(u64, u32)>
where
    F: FnMut(u32, usize) -> Option<&'a [u8]>,
{
    let prologue = read_at(rva, NATIVE_PROLOGUE_WINDOW + 4 + NATIVE_JS_GAP_WINDOW + 6)?;
    let cmp_limit = prologue.len().min(NATIVE_PROLOGUE_WINDOW + 4);
    let cmp_pos = prologue[..cmp_limit]
        .windows(4)
        .position(|w| w == [0x83, 0x79, 0x10, 0x00])?;
    let cmp_after = cmp_pos + 4;

    let search_end = (cmp_after + NATIVE_JS_GAP_WINDOW).min(prologue.len());
    let mut target: Option<i64> = None;
    let mut j = cmp_after;
    while j < search_end {
        if j + 2 <= prologue.len() && prologue[j] == 0x78 {
            target = Some(rva as i64 + (j + 2) as i64 + prologue[j + 1] as i8 as i64);
            break;
        }
        if j + 6 <= prologue.len() && prologue[j] == 0x0F && prologue[j + 1] == 0x88 {
            let disp = i32::from_le_bytes([
                prologue[j + 2],
                prologue[j + 3],
                prologue[j + 4],
                prologue[j + 5],
            ]);
            target = Some(rva as i64 + (j + 6) as i64 + disp as i64);
            break;
        }
        j += 1;
    }

    let target_rva = u32::try_from(target?).ok()?;
    let id_block = read_at(target_rva, NATIVE_ID_BLOCK_WINDOW + 10)?;
    let scan_end = id_block.len().saturating_sub(10).min(NATIVE_ID_BLOCK_WINDOW);
    for m in 0..=scan_end {
        if m + 10 <= id_block.len()
            && matches!(id_block[m], 0x48 | 0x49)
            && (0xB8..=0xBF).contains(&id_block[m + 1])
        {
            let imm = u64::from_le_bytes([
                id_block[m + 2],
                id_block[m + 3],
                id_block[m + 4],
                id_block[m + 5],
                id_block[m + 6],
                id_block[m + 7],
                id_block[m + 8],
                id_block[m + 9],
            ]);
            if imm != 0 {
                return Some((imm, target_rva.wrapping_add(m as u32)));
            }
        }
    }
    None
}

/// Fail-closed runtime resolution state for the 8 speech native handlers.
/// `0` = uninitialized, `1` = initialized.
#[cfg(not(test))]
static NATIVES_INIT: AtomicU8 = AtomicU8::new(0);

#[cfg(not(test))]
static ADDR_PLAY_PED_AMBIENT_SPEECH: AtomicUsize = AtomicUsize::new(0);
#[cfg(not(test))]
static ADDR_DOES_CONTEXT_EXIST: AtomicUsize = AtomicUsize::new(0);
#[cfg(not(test))]
static ADDR_STOP_CURRENT_SPEECH: AtomicUsize = AtomicUsize::new(0);
#[cfg(not(test))]
static ADDR_IS_ANY_SPEECH_PLAYING: AtomicUsize = AtomicUsize::new(0);
#[cfg(not(test))]
static ADDR_PLAY_PAIN: AtomicUsize = AtomicUsize::new(0);
#[cfg(not(test))]
static ADDR_IS_AMBIENT_SPEECH_DISABLED: AtomicUsize = AtomicUsize::new(0);
#[cfg(not(test))]
static ADDR_SET_SPEECH_DISABLED_FOR_PED: AtomicUsize = AtomicUsize::new(0);
#[cfg(not(test))]
static ADDR_STOP_PED_SPEAKING: AtomicUsize = AtomicUsize::new(0);
#[cfg(not(test))]
static ADDR_GET_PLAYING_SPEECH_CONTEXT: AtomicUsize = AtomicUsize::new(0);

/// Safely reads `len` readable bytes from `game_addr(rva)` using `VirtualQuery`.
#[cfg(not(test))]
fn read_game_code(rva: u32, len: usize) -> Option<&'static [u8]> {
    let addr = game_addr(rva);
    if addr == 0 {
        return None;
    }
    let region = sys::query(addr)?;
    let end = addr.checked_add(len)?;
    let region_end = region.base.checked_add(region.size)?;
    if !region.readable() || end > region_end {
        return None;
    }
    // SAFETY: verified committed and readable in the mapped game image via `VirtualQuery`.
    Some(unsafe { core::slice::from_raw_parts(addr as *const u8, len) })
}

/// Verifies that the RAGE9 native handler at `rva` self-identifies as `expected_hash`.
///
/// Uses `viper_rt::command::decode_handler` first (fast path via `GameImage`), then falls back
/// to `decode_native_stub` (which handles up to a 12-byte prologue gap before `js short`/`js near`).
#[cfg(not(test))]
fn verify_handler_at_rva(img: Option<&GameImage>, rva: u32, expected_hash: u64) -> Option<usize> {
    if let Some(game_img) = img {
        if let Some((hash, _)) = raw::decode_handler(game_img, rva) {
            if hash == expected_hash {
                return Some(game_addr(rva));
            }
        }
    }
    if let Some((hash, _)) = decode_native_stub(rva, read_game_code) {
        if hash == expected_hash {
            return Some(game_addr(rva));
        }
    }
    None
}

/// Resolves all 8 GTA VI speech native handlers once per session.
///
/// Fast path: verifies the known 1.0.2.1 RVAs by following `cmp [rcx+10h], 0` -> `js short`/`js near`
/// to the `movabs` identification block.
/// Fallback path: if any handler moved (e.g. another build), sweeps `.pdata` via
/// `viper_rt::command::index_running_game()` and matches by 64-bit native hash.
#[cfg(not(test))]
fn ensure_natives_resolved() {
    if NATIVES_INIT.load(Ordering::Acquire) != 0 {
        return;
    }

    let base = game_base();
    // SAFETY: `base` is the running game's mapped PE image.
    let img = unsafe { GameImage::from_pe_base(base) };

    let specs: [(&str, u64, u32, &AtomicUsize); 9] = [
        (
            "PLAY_PED_AMBIENT_SPEECH_NATIVE",
            HASH_PLAY_PED_AMBIENT_SPEECH,
            RVA_PLAY_PED_AMBIENT_SPEECH,
            &ADDR_PLAY_PED_AMBIENT_SPEECH,
        ),
        (
            "DOES_CONTEXT_EXIST_FOR_THIS_PED",
            HASH_DOES_CONTEXT_EXIST,
            RVA_DOES_CONTEXT_EXIST,
            &ADDR_DOES_CONTEXT_EXIST,
        ),
        (
            "STOP_CURRENT_PLAYING_SPEECH",
            HASH_STOP_CURRENT_SPEECH,
            RVA_STOP_CURRENT_SPEECH,
            &ADDR_STOP_CURRENT_SPEECH,
        ),
        (
            "IS_ANY_SPEECH_PLAYING",
            HASH_IS_ANY_SPEECH_PLAYING,
            RVA_IS_ANY_SPEECH_PLAYING,
            &ADDR_IS_ANY_SPEECH_PLAYING,
        ),
        (
            "PLAY_PAIN",
            HASH_PLAY_PAIN,
            RVA_PLAY_PAIN,
            &ADDR_PLAY_PAIN,
        ),
        (
            "IS_AMBIENT_SPEECH_DISABLED",
            HASH_IS_AMBIENT_SPEECH_DISABLED,
            RVA_IS_AMBIENT_SPEECH_DISABLED,
            &ADDR_IS_AMBIENT_SPEECH_DISABLED,
        ),
        (
            "_SET_SPEECH_DISABLED_FOR_PED",
            HASH_SET_SPEECH_DISABLED_FOR_PED,
            RVA_SET_SPEECH_DISABLED_FOR_PED,
            &ADDR_SET_SPEECH_DISABLED_FOR_PED,
        ),
        (
            "STOP_PED_SPEAKING",
            HASH_STOP_PED_SPEAKING,
            RVA_STOP_PED_SPEAKING,
            &ADDR_STOP_PED_SPEAKING,
        ),
        (
            "_GET_PLAYING_SPEECH_CONTEXT",
            HASH_GET_PLAYING_SPEECH_CONTEXT,
            RVA_GET_PLAYING_SPEECH_CONTEXT,
            &ADDR_GET_PLAYING_SPEECH_CONTEXT,
        ),
    ];

    let mut resolved = [0usize; 9];
    let mut missing = 0usize;
    for (i, &(_, hash, rva, _)) in specs.iter().enumerate() {
        if let Some(addr) = verify_handler_at_rva(img.as_ref(), rva, hash) {
            resolved[i] = addr;
        } else {
            missing += 1;
        }
    }

    let mut used_fallback = false;
    if missing > 0 && base != 0 {
        used_fallback = true;
        // SAFETY: called inside the patched, verified game image.
        let index = unsafe { raw::index_running_game() };
        for (i, &(_, hash, _, _)) in specs.iter().enumerate() {
            if resolved[i] == 0 {
                if let Ok(pos) = index.binary_search_by_key(&hash, |e| e.0) {
                    resolved[i] = game_addr(index[pos].1);
                }
            }
        }
    }

    let mut ok_count = 0usize;
    for (i, &(name, hash, _, slot)) in specs.iter().enumerate() {
        if resolved[i] != 0 {
            slot.store(resolved[i], Ordering::Release);
            ok_count += 1;
        } else {
            viper::log!(
                "speech-player: failed to resolve AUDIO::{name} (hash 0x{hash:016X})"
            );
        }
    }

    NATIVES_INIT.store(1, Ordering::Release);
    viper::log!(
        "speech-player: resolved {ok_count}/9 RAGE9 speech natives (path={})",
        if used_fallback { "pdata-index" } else { "fast-rva" }
    );
}

/// Returns `true` if at least one core playback native (`PLAY_PED_AMBIENT_SPEECH_NATIVE` or
/// `PLAY_PAIN`) resolved and verified on this game build.
#[cfg(not(test))]
pub fn natives_ready() -> bool {
    ensure_natives_resolved();
    ADDR_PLAY_PED_AMBIENT_SPEECH.load(Ordering::Acquire) != 0
        || ADDR_PLAY_PAIN.load(Ordering::Acquire) != 0
}

/// Queries `AUDIO::DOES_CONTEXT_EXIST_FOR_THIS_PED(ped, hash, false)` using a partial JOAAT hash.
/// Checks the partial hash first (GTA VI native format) and falls back to the finalized hash.
#[cfg(not(test))]
pub fn does_context_hash_exist_for_ped(ped: Handle, partial_hash: u32) -> bool {
    if ped.is_none() || partial_hash == 0 {
        return false;
    }
    ensure_natives_resolved();
    let handler = ADDR_DOES_CONTEXT_EXIST.load(Ordering::Acquire);
    if handler == 0 {
        return false;
    }
    let full = finalize_joaat(partial_hash);
    for hash in [partial_hash, full] {
        let mut a = Args::new();
        a.handle(ped).u32(hash).bool(false);
        // SAFETY: verified handler `AUDIO::DOES_CONTEXT_EXIST_FOR_THIS_PED` (Handle, u32, bool) -> bool.
        let res = unsafe { raw::invoke(handler, &a, 1) };
        if res.bool() {
            return true;
        }
    }
    false
}

/// Queries `AUDIO::DOES_CONTEXT_EXIST_FOR_THIS_PED(ped, hash, false)` for the ped's own voice.
#[cfg(not(test))]
pub fn does_context_exist_for_ped(ped: Handle, context_name: &str) -> bool {
    does_context_hash_exist_for_ped(ped, partial_joaat(context_name))
}

/// If ambient speech was disabled on `ped` (e.g. certain mission/swapped peds), re-enables it
/// via `_SET_SPEECH_DISABLED_FOR_PED(ped, false)` + `STOP_PED_SPEAKING(ped, false)`.
#[cfg(not(test))]
fn ensure_ped_speech_enabled(ped: Handle) {
    let check = ADDR_IS_AMBIENT_SPEECH_DISABLED.load(Ordering::Acquire);
    if check == 0 {
        return;
    }
    let mut a = Args::new();
    a.handle(ped);
    // SAFETY: verified handler `AUDIO::IS_AMBIENT_SPEECH_DISABLED` (Handle) -> bool.
    let disabled = unsafe { raw::invoke(check, &a, 1) }.bool();
    if !disabled {
        return;
    }
    let set_dis = ADDR_SET_SPEECH_DISABLED_FOR_PED.load(Ordering::Acquire);
    if set_dis != 0 {
        let mut b = Args::new();
        b.handle(ped).bool(false);
        // SAFETY: verified handler `AUDIO::_SET_SPEECH_DISABLED_FOR_PED` (Handle, bool) -> ().
        unsafe { raw::invoke(set_dis, &b, 0) };
    }
    let stop_spk = ADDR_STOP_PED_SPEAKING.load(Ordering::Acquire);
    if stop_spk != 0 {
        let mut c = Args::new();
        c.handle(ped).bool(false);
        // SAFETY: verified handler `AUDIO::STOP_PED_SPEAKING` (Handle, bool) -> ().
        unsafe { raw::invoke(stop_spk, &c, 0) };
    }
}

#[cfg(not(test))]
fn invoke_ambient_speech(
    handler: usize,
    ped: Handle,
    partial_hash: u32,
    voice_hash: u32,
    preset_hash: u32,
    allow_repeat: bool,
) -> bool {
    let req = SpeechRequest::pack(partial_hash, voice_hash, -1, preset_hash, allow_repeat);
    let mut a = Args::new();
    a.handle(ped).ptr(req.bytes.as_ptr());
    // SAFETY: verified handler `AUDIO::PLAY_PED_AMBIENT_SPEECH_NATIVE` (Handle, *const SpeechRequest) -> bool.
    unsafe { raw::invoke(handler, &a, 1) }.bool()
}

/// Plays an ambient speech line (by partial JOAAT hash) on `ped` via
/// `AUDIO::PLAY_PED_AMBIENT_SPEECH_NATIVE`.
///
/// Automatically unmutes disabled ambient speech on swapped/NPC peds, clears colliding active
/// speech when `allow_repeat` is enabled, falls back to the verified `SPEECH_PARAMS_FORCE` preset
/// if a legacy preset fails, and retries up to 3 times on confirmed-available contexts to overcome
/// RAGE9's `0x3B` chance-roll refusal on low-probability ambient lines.
#[cfg(not(test))]
pub fn play_ambient_speech_hash(
    ped: Handle,
    partial_hash: u32,
    voice_hash: u32,
    style: SpeechStyle,
    allow_repeat: bool,
) -> bool {
    if ped.is_none() || partial_hash == 0 {
        return false;
    }
    ensure_natives_resolved();
    let handler = ADDR_PLAY_PED_AMBIENT_SPEECH.load(Ordering::Acquire);
    if handler == 0 {
        return false;
    }

    ensure_ped_speech_enabled(ped);
    if allow_repeat && is_speech_playing(ped) {
        stop_current_speech(ped);
    }

    if invoke_ambient_speech(
        handler,
        ped,
        partial_hash,
        voice_hash,
        style.preset_hash(),
        allow_repeat,
    ) {
        return true;
    }

    // Fallback to verified GTA VI `SPEECH_PARAMS_FORCE` if a non-Force preset wasn't accepted.
    let force_preset = SpeechStyle::Force.preset_hash();
    if style != SpeechStyle::Force
        && invoke_ambient_speech(handler, ped, partial_hash, voice_hash, force_preset, true)
    {
        return true;
    }

    // If the ped's own voice definitely has this context, retry a few times to overcome
    // RAGE9's per-context chance roll (`0x3B`) on ambient street lines with chance < 1.0.
    if voice_hash == 0 && does_context_hash_exist_for_ped(ped, partial_hash) {
        for _ in 0..3 {
            if invoke_ambient_speech(handler, ped, partial_hash, 0, force_preset, true) {
                return true;
            }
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
    play_ambient_speech_hash(ped, partial_joaat(context_name), voice_hash, style, allow_repeat)
}

/// Stops any currently playing speech on `ped` via `AUDIO::STOP_CURRENT_PLAYING_SPEECH(ped, 0)`.
#[cfg(not(test))]
pub fn stop_current_speech(ped: Handle) {
    if ped.is_none() {
        return;
    }
    ensure_natives_resolved();
    let handler = ADDR_STOP_CURRENT_SPEECH.load(Ordering::Acquire);
    if handler == 0 {
        return;
    }
    let mut a = Args::new();
    a.handle(ped).i32(0);
    // SAFETY: verified handler `AUDIO::STOP_CURRENT_PLAYING_SPEECH` (Handle, i32) -> ().
    unsafe { raw::invoke(handler, &a, 0) };
}

/// Returns `true` if any speech is currently playing on `ped`.
#[cfg(not(test))]
pub fn is_speech_playing(ped: Handle) -> bool {
    if ped.is_none() {
        return false;
    }
    ensure_natives_resolved();
    let handler = ADDR_IS_ANY_SPEECH_PLAYING.load(Ordering::Acquire);
    if handler == 0 {
        return false;
    }
    let mut a = Args::new();
    a.handle(ped);
    // SAFETY: verified handler `AUDIO::IS_ANY_SPEECH_PLAYING` (Handle) -> bool.
    unsafe { raw::invoke(handler, &a, 1) }.bool()
}

/// Returns the non-zero finalized speech context hash currently playing on `ped` via
/// `AUDIO::_GET_PLAYING_SPEECH_CONTEXT(ped) -> u32`.
#[cfg(not(test))]
pub fn get_playing_speech_context(ped: Handle) -> Option<u32> {
    if ped.is_none() {
        return None;
    }
    ensure_natives_resolved();
    let handler = ADDR_GET_PLAYING_SPEECH_CONTEXT.load(Ordering::Acquire);
    if handler == 0 {
        return None;
    }
    let mut a = Args::new();
    a.handle(ped);
    // SAFETY: verified handler `AUDIO::_GET_PLAYING_SPEECH_CONTEXT` (Handle) -> u32.
    let raw_hash = unsafe { raw::invoke(handler, &a, 1) }.u32();
    (raw_hash != 0).then_some(raw_hash)
}

/// Converts a raw context hash returned by `_GET_PLAYING_SPEECH_CONTEXT` into `(partial_hash, full_hash)`
/// verified against the speaking `ped`'s own voice table when possible.
#[cfg(not(test))]
pub fn resolve_heard_context(ped: Handle, raw_hash: u32) -> (u32, u32) {
    let unfin = unfinalize_joaat(raw_hash);
    if does_context_hash_exist_for_ped(ped, unfin) {
        return (unfin, raw_hash);
    }
    if does_context_hash_exist_for_ped(ped, raw_hash) {
        return (raw_hash, finalize_joaat(raw_hash));
    }
    // Standard GTA VI 1.0.2.1 behavior: `_GET_PLAYING_SPEECH_CONTEXT` applies the final JOAAT mix.
    (unfin, raw_hash)
}

/// Triggers a numbered native pain/effort vocalization (`0..=13`) on `ped` via `AUDIO::PLAY_PAIN`.
#[cfg(not(test))]
pub fn play_pain(ped: Handle, pain_id: i32, intensity: f32) -> bool {
    if ped.is_none() {
        return false;
    }
    ensure_natives_resolved();
    let handler = ADDR_PLAY_PAIN.load(Ordering::Acquire);
    if handler == 0 {
        return false;
    }
    let mut a = Args::new();
    a.handle(ped)
        .i32(pain_id.clamp(0, 13))
        .f32(intensity.clamp(1.0, 100.0))
        .bool(false);
    // SAFETY: verified handler `AUDIO::PLAY_PAIN` (Handle, i32, f32, bool) -> ().
    unsafe { raw::invoke(handler, &a, 0) };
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

    #[test]
    fn decode_native_stub_follows_js_short() {
        let mut img = [0x90u8; 0x200];
        let rva = 0x20u32;
        // push rsi; sub rsp, 0x20; cmp dword [rcx+0x10], 0; mov rsi, rcx; js +0x30
        let prologue = [
            0x56, 0x48, 0x83, 0xEC, 0x20, 0x83, 0x79, 0x10, 0x00, 0x48, 0x89, 0xCE, 0x78, 0x30,
        ];
        img[rva as usize..rva as usize + prologue.len()].copy_from_slice(&prologue);
        // target = 0x20 + 14 + 0x30 = 0x5E
        let target = 0x5Eu32;
        img[target as usize] = 0x48;
        img[target as usize + 1] = 0xB9; // movabs rcx, HASH_IS_ANY_SPEECH_PLAYING
        img[target as usize + 2..target as usize + 10]
            .copy_from_slice(&HASH_IS_ANY_SPEECH_PLAYING.to_le_bytes());

        let got = decode_native_stub(rva, |off, len| img.get(off as usize..off as usize + len));
        assert_eq!(got, Some((HASH_IS_ANY_SPEECH_PLAYING, target)));
    }

    #[test]
    fn decode_native_stub_follows_js_near_past_160_bytes() {
        // Regression test: larger GTA VI 1.0.2.1 speech handlers use `js near` (0F 88 rel32)
        // jumping well past +160 bytes to the cold identification block.
        let mut img = [0x90u8; 0x600];
        let rva = 0x40u32;
        // push r14; push rsi; sub rsp, 0x80; cmp dword [rcx+0x10], 0; mov rdi, rcx; js near +0x1B0
        let disp: i32 = 0x1B0;
        let mut prologue = alloc::vec![
            0x41, 0x56, 0x56, 0x48, 0x81, 0xEC, 0x80, 0x00, 0x00, 0x00, 0x83, 0x79, 0x10, 0x00,
            0x48, 0x89, 0xCF, 0x0F, 0x88,
        ];
        prologue.extend_from_slice(&disp.to_le_bytes());
        let jump_end = rva as usize + prologue.len();
        img[rva as usize..jump_end].copy_from_slice(&prologue);

        // Place movabs at target + 4 (well beyond rva + 160 = 0xE0)
        let target = (jump_end as i64 + disp as i64) as u32;
        assert!((target - rva) as usize > 160);
        let mov_rva = target + 4;
        img[mov_rva as usize] = 0x49;
        img[mov_rva as usize + 1] = 0xBA; // movabs r10, HASH_PLAY_PED_AMBIENT_SPEECH
        img[mov_rva as usize + 2..mov_rva as usize + 10]
            .copy_from_slice(&HASH_PLAY_PED_AMBIENT_SPEECH.to_le_bytes());

        let got = decode_native_stub(rva, |off, len| img.get(off as usize..off as usize + len));
        assert_eq!(got, Some((HASH_PLAY_PED_AMBIENT_SPEECH, mov_rva)));
    }

    #[test]
    fn decode_native_stub_rejects_missing_cmp_or_js() {
        let img = [0x90u8; 0x300];
        assert_eq!(
            decode_native_stub(0x10, |off, len| img.get(off as usize..off as usize + len)),
            None
        );

        let mut no_js = [0x90u8; 0x300];
        no_js[0x15..0x19].copy_from_slice(&[0x83, 0x79, 0x10, 0x00]);
        assert_eq!(
            decode_native_stub(0x10, |off, len| no_js.get(off as usize..off as usize + len)),
            None
        );
    }

    #[test]
    fn unfinalize_joaat_is_exact_inverse() {
        for &ctx in &[
            "greet_friendly",
            "generic_greet",
            "bump",
            "talkdown_high",
            "generic_outrage_insult",
            "listening_bored",
            "phone_mutter",
            "jason",
            "lucia",
        ] {
            let p = partial_joaat(ctx);
            let f = finalize_joaat(p);
            assert_eq!(unfinalize_joaat(f), p, "failed round-trip for {ctx}");
        }
        for &sample in &[0u32, 1, 0x7544_FF0B, 0xDEAD_BEEF, 0xFFFF_FFFF, 0x1234_5678] {
            assert_eq!(unfinalize_joaat(finalize_joaat(sample)), sample);
        }
    }

    #[test]
    fn heard_buffer_deduplicates_promotes_and_caps() {
        let mut buf = HeardBuffer::new();
        assert!(buf.is_empty());

        let first = HeardSpeech {
            partial_hash: 0x1111_1111,
            full_hash: finalize_joaat(0x1111_1111),
            known_label: Some("Greet Friendly"),
            speaker_model: 0xAA,
        };
        let second = HeardSpeech {
            partial_hash: 0x2222_2222,
            full_hash: finalize_joaat(0x2222_2222),
            known_label: None,
            speaker_model: 0xBB,
        };

        assert!(buf.record(first));
        assert!(buf.record(second));
        assert_eq!(buf.len(), 2);
        assert_eq!(buf.entries()[0].partial_hash, 0x2222_2222);

        // Re-recording first promotes it to front and returns false (already known).
        assert!(!buf.record(first));
        assert_eq!(buf.len(), 2);
        assert_eq!(buf.entries()[0].partial_hash, 0x1111_1111);

        // Capacity cap at MAX_ENTRIES.
        for i in 1..=60u32 {
            let h = 0x5000_0000 + i;
            buf.record(HeardSpeech {
                partial_hash: h,
                full_hash: finalize_joaat(h),
                known_label: None,
                speaker_model: 0,
            });
        }
        assert_eq!(buf.len(), HeardBuffer::MAX_ENTRIES);
        assert_eq!(buf.entries()[0].partial_hash, 0x5000_0000 + 60);
    }
}
