//! Persistent configuration for Voice Lines & Speech Player (`[mod]` in `viper_speech_player.toml`).

use alloc::string::String;

use crate::catalog::{category_index_by_id, CATEGORIES};
use crate::speech_engine::{SpeechStyle, VoiceOverride};

pub const SETTING_QUICK_CATEGORY: &str = "quick_category";
pub const SETTING_SPEECH_STYLE: &str = "speech_style";
pub const SETTING_VOICE_OVERRIDE: &str = "voice_override";
pub const SETTING_ALLOW_REPEAT: &str = "allow_repeat";
pub const SETTING_ONLY_SUPPORTED: &str = "only_supported";
pub const SETTING_PAIN_INTENSITY: &str = "pain_intensity";
pub const SETTING_NOTIFICATIONS: &str = "notifications";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModConfig {
    pub quick_category: usize,
    pub speech_style: SpeechStyle,
    pub voice_override: VoiceOverride,
    pub allow_repeat: bool,
    pub only_supported: bool,
    pub pain_intensity: i32,
    pub notifications: bool,
}

impl Default for ModConfig {
    fn default() -> Self {
        Self {
            quick_category: 2, // "greet"
            speech_style: SpeechStyle::Force,
            voice_override: VoiceOverride::Auto,
            allow_repeat: true,
            only_supported: true,
            pain_intensity: 50,
            notifications: true,
        }
    }
}

impl ModConfig {
    pub fn apply_lookup<'a, F>(&mut self, mut get: F)
    where
        F: FnMut(&str) -> Option<&'a str>,
    {
        if let Some(v) = get(SETTING_QUICK_CATEGORY) {
            if let Some(idx) = category_index_by_id(v) {
                self.quick_category = idx;
            }
        }
        if let Some(v) = get(SETTING_SPEECH_STYLE) {
            if let Some(st) = SpeechStyle::from_id(v) {
                self.speech_style = st;
            }
        }
        if let Some(v) = get(SETTING_VOICE_OVERRIDE) {
            self.voice_override = VoiceOverride::parse(v);
        }
        if let Some(v) = get(SETTING_ALLOW_REPEAT).and_then(parse_bool) {
            self.allow_repeat = v;
        }
        if let Some(v) = get(SETTING_ONLY_SUPPORTED).and_then(parse_bool) {
            self.only_supported = v;
        }
        if let Some(v) = get(SETTING_PAIN_INTENSITY).and_then(|s| s.trim().parse::<i32>().ok()) {
            self.pain_intensity = v.clamp(10, 100);
        }
        if let Some(v) = get(SETTING_NOTIFICATIONS).and_then(parse_bool) {
            self.notifications = v;
        }
    }

    pub fn quick_category_id(&self) -> &'static str {
        CATEGORIES
            .get(self.quick_category)
            .map(|c| c.id)
            .unwrap_or("greet")
    }

    pub fn custom_voice_name(&self) -> Option<&str> {
        match &self.voice_override {
            VoiceOverride::Custom(s) => Some(s.as_str()),
            _ => None,
        }
    }

    #[cfg(not(test))]
    pub fn save(&self, g: &viper::Game<'_>) {
        let s = g.settings();
        let _ = s.set(SETTING_QUICK_CATEGORY, self.quick_category_id());
        let _ = s.set(SETTING_SPEECH_STYLE, self.speech_style.id());
        let _ = s.set(SETTING_VOICE_OVERRIDE, self.voice_override.to_setting_string());
        let _ = s.set(SETTING_ALLOW_REPEAT, self.allow_repeat);
        let _ = s.set(SETTING_ONLY_SUPPORTED, self.only_supported);
        let _ = s.set(SETTING_PAIN_INTENSITY, self.pain_intensity as i64);
        let _ = s.set(SETTING_NOTIFICATIONS, self.notifications);
        let _ = s.save();
    }
}

pub fn parse_bool(s: &str) -> Option<bool> {
    match s.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

pub fn matches_query(label: &str, context: Option<&str>, query: &str) -> bool {
    let q = query.trim();
    if q.is_empty() {
        return true;
    }
    let ql = q.to_ascii_lowercase();
    if label.to_ascii_lowercase().contains(&ql) {
        return true;
    }
    if let Some(ctx) = context {
        if ctx.to_ascii_lowercase().contains(&ql) {
            return true;
        }
    }
    false
}

/// Formats a compact status summary for notifications.
pub fn format_played_notice(label: &str, voice: &VoiceOverride, style: SpeechStyle) -> String {
    if voice.is_auto() {
        alloc::format!("Speech: {label} ({})", style.id())
    } else {
        alloc::format!("Speech: {label} [{}]", voice.label())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_loads_and_clamps_values() {
        let mut cfg = ModConfig::default();
        cfg.apply_lookup(|k| match k {
            SETTING_QUICK_CATEGORY => Some("taunt"),
            SETTING_SPEECH_STYLE => Some("shouted"),
            SETTING_VOICE_OVERRIDE => Some("lucia"),
            SETTING_ALLOW_REPEAT => Some("false"),
            SETTING_ONLY_SUPPORTED => Some("true"),
            SETTING_PAIN_INTENSITY => Some("250"),
            SETTING_NOTIFICATIONS => Some("off"),
            _ => None,
        });
        assert_eq!(cfg.quick_category_id(), "taunt");
        assert_eq!(cfg.speech_style, SpeechStyle::ForceShouted);
        assert_eq!(cfg.voice_override, VoiceOverride::Lucia);
        assert!(!cfg.allow_repeat);
        assert!(cfg.only_supported);
        assert_eq!(cfg.pain_intensity, 100);
        assert!(!cfg.notifications);
    }

    #[test]
    fn search_matches_label_and_context_case_insensitively() {
        assert!(matches_query("Greet Friendly", Some("GREET_FRIENDLY"), "greet"));
        assert!(matches_query("Curse High", Some("GENERIC_CURSE_HIGH"), "generic_curse"));
        assert!(!matches_query("Greet Friendly", Some("GREET_FRIENDLY"), "megaphone"));
        assert!(matches_query("Pain #1 - Effort / Moan", None, "moan"));
    }
}
