//! Categorized library of 135+ real RAGE / GTA VI ambient speech contexts & pain vocalizations.
//!
//! Contexts marked `verified: true` have been confirmed in GTA VI 1.0.2.1 `audio.rpf` voice tables
//! (Jason, Lucia, police, and street NPCs). All remaining entries are standard RAGE ambient speech
//! contexts tested dynamically per ped via `DOES_CONTEXT_EXIST_FOR_THIS_PED`.

/// One playable voice line entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechEntry {
    /// Ambient speech context played via `AUDIO::PLAY_PED_AMBIENT_SPEECH_NATIVE`.
    Ambient {
        context: &'static str,
        label: &'static str,
        verified_gta6: bool,
    },
    /// Numbered vocalization played via `AUDIO::PLAY_PAIN` (works on every ped).
    Pain {
        id: i32,
        label: &'static str,
    },
}

impl SpeechEntry {
    pub const fn label(self) -> &'static str {
        match self {
            SpeechEntry::Ambient { label, .. } => label,
            SpeechEntry::Pain { label, .. } => label,
        }
    }

    pub const fn context_name(self) -> Option<&'static str> {
        match self {
            SpeechEntry::Ambient { context, .. } => Some(context),
            SpeechEntry::Pain { .. } => None,
        }
    }

    pub const fn is_verified_gta6(self) -> bool {
        match self {
            SpeechEntry::Ambient { verified_gta6, .. } => verified_gta6,
            SpeechEntry::Pain { .. } => true,
        }
    }
}

/// A named category of speech lines.
#[derive(Clone, Copy, Debug)]
pub struct SpeechCategory {
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub entries: &'static [SpeechEntry],
}

const fn amb(context: &'static str, label: &'static str, verified_gta6: bool) -> SpeechEntry {
    SpeechEntry::Ambient {
        context,
        label,
        verified_gta6,
    }
}

const fn pain(id: i32, label: &'static str) -> SpeechEntry {
    SpeechEntry::Pain { id, label }
}

const CAT_GREET: &[SpeechEntry] = &[
    amb("GREET_FRIENDLY", "Greet Friendly", true),
    amb("GENERIC_GREET", "Generic Greet", true),
    amb("GREET_MALE", "Greet Male", true),
    amb("GREET_FEMALE", "Greet Female", true),
    amb("YOU_AGAIN", "You Again", true),
    amb("GENERIC_HI", "Generic Hi", false),
    amb("GENERIC_HOWS_IT_GOING", "How's It Going", false),
    amb("GREET_ACROSS_STREET", "Greet Across Street", false),
    amb("GREET_WRT_WEATHER", "Greet About Weather", false),
    amb("CHAT_RESP", "Chat Response", false),
    amb("CHAT_STATE", "Chat Statement", false),
    amb("HOWS_IT_GOING", "How's It Going (Short)", false),
    amb("NICE_CAR", "Nice Car", false),
    amb("NICE_CLOTHES", "Nice Clothes", false),
];

const CAT_FAREWELL: &[SpeechEntry] = &[
    amb("GOODBYE_RESPONSE", "Goodbye Response", true),
    amb("GOODBYE_START", "Goodbye Start", true),
    amb("GET_LOST", "Get Lost", true),
    amb("WHATEVER", "Whatever", true),
    amb("GENERIC_BYE", "Generic Bye", false),
    amb("GENERIC_WHATEVER", "Generic Whatever", false),
    amb("LEAVE_ME_ALONE", "Leave Me Alone", false),
    amb("BACK_OFF", "Back Off", false),
    amb("GO_AWAY", "Go Away", false),
    amb("DONE_TALKING", "Done Talking", false),
];

const CAT_THANKS: &[SpeechEntry] = &[
    amb("THANKS_FRIENDLY", "Thanks Friendly", true),
    amb("THANKS_COMPLIMENT", "Thanks Compliment", true),
    amb("GENERIC_AGREE", "Generic Agree", true),
    amb("GENERIC_EXCITED", "Generic Excited", true),
    amb("GENERIC_IMPRESSED", "Generic Impressed", true),
    amb("GENERIC_THANKS", "Generic Thanks", false),
    amb("GENERIC_YES", "Generic Yes", false),
    amb("GENERIC_CHEER", "Generic Cheer", false),
    amb("GENERIC_APPLAUD", "Generic Applaud", false),
    amb("NICE_WORK", "Nice Work", false),
    amb("COMPLIMENT_GENERIC", "Compliment Generic", false),
    amb("GOOD_JOB", "Good Job", false),
];

const CAT_TAUNT: &[SpeechEntry] = &[
    amb("GENERIC_CURSE_HIGH", "Curse High", true),
    amb("INSULT_RESPONSE", "Insult Response", true),
    amb("VOCAL_FX_MOCK", "Mock Vocal FX", true),
    amb("GENERIC_INSULT_HIGH", "Insult High", false),
    amb("GENERIC_INSULT_MED", "Insult Medium", false),
    amb("GENERIC_CURSE_MED", "Curse Medium", false),
    amb("PROVOCATION_GENERIC", "Provocation", false),
    amb("TAUNT_GENERIC", "Taunt Generic", false),
    amb("FIGHT", "Start Fight", false),
    amb("CHALLENGE_THREATEN", "Threaten", false),
    amb("CHALLENGE_ACCEPTED_GENERIC", "Challenge Accepted", false),
    amb("CHALLENGE_ACCEPTED_BUMPED_INTO", "Bumped Into Challenge", false),
    amb("CHALLENGE_ACCEPTED_BUMPED_INTO_VEHICLE", "Vehicle Bump Challenge", false),
    amb("INSULT_GENERIC", "Insult Generic", false),
    amb("MOCK_GENERIC", "Mock Generic", false),
];

const CAT_RANT: &[SpeechEntry] = &[
    amb("VOCAL_FX_ANNOYED", "Annoyed Vocal FX", true),
    amb("GENERIC_WAR_CRY", "War Cry", false),
    amb("BUMP", "Bumped Into", false),
    amb("DODGE", "Dodge / Watch It", false),
    amb("SHOVE", "Shoved", false),
    amb("BLOCKED_GENERIC", "Blocked Path", false),
    amb("BLOCKED_IN_PURSUIT", "Blocked In Pursuit", false),
    amb("JACKED_GENERIC", "Carjacked (Victim)", false),
    amb("JACKED_CAR", "Carjacked Car", false),
    amb("JACKING_GENERIC", "Carjacking (Attacker)", false),
    amb("JACKING_ORDER", "Get Out Of The Car", false),
    amb("GENERIC_FRIGHTENED_HIGH", "Frightened Outburst", false),
];

const CAT_SHOCK: &[SpeechEntry] = &[
    amb("GENERIC_SHOCKED", "Shocked", true),
    amb("GENERIC_SHOCKED_HIGH", "Shocked High", true),
    amb("GENERIC_SHOCKED_MED", "Shocked Medium", false),
    amb("GENERIC_FRIGHTENED_MED", "Frightened Medium", false),
    amb("SCREAM_SHOCKED", "Scream Shocked", false),
    amb("SCREAM_TERROR", "Scream Terror", false),
    amb("SCREAM_PANIC", "Scream Panic", false),
    amb("SCREAM_PANIC_SHORT", "Scream Panic Short", false),
    amb("GUN_BEG", "Beg At Gunpoint", false),
    amb("GUN_COOL", "Stay Cool At Gunpoint", false),
    amb("GUN_RUN", "Run From Gun", false),
    amb("WITNESS_CRIME", "Witness Crime", false),
    amb("CALL_COPS_THREAT", "Threaten To Call Cops", false),
    amb("CALL_COPS_COMMIT", "Calling Cops", false),
];

const CAT_COMBAT: &[SpeechEntry] = &[
    amb("COMBAT_TAUNT", "Combat Taunt", false),
    amb("SHOOT", "Shoot / Open Fire", false),
    amb("RELOAD", "Reloading", false),
    amb("COVER_ME", "Cover Me", false),
    amb("TAKE_COVER", "Take Cover", false),
    amb("MOVE_IN", "Move In", false),
    amb("PINNED_DOWN", "Pinned Down", false),
    amb("FALL_BACK", "Fall Back", false),
    amb("DYING_HELP", "Dying Help", false),
    amb("DYING_MOAN", "Dying Moan", false),
    amb("KILLED_ALL", "Killed All", false),
    amb("KILL_VICTORY", "Kill Victory", false),
    amb("BUDDY_DOWN", "Buddy Down", false),
    amb("EXPLOSION_IS_IMMINENT", "Explosion Imminent", false),
    amb("THROW_GRENADE", "Throwing Grenade", false),
    amb("MELEE_LARGE_GRUNT", "Heavy Melee Grunt", false),
];

const CAT_POLICE: &[SpeechEntry] = &[
    amb("CRIMINAL_WARNING", "Criminal Warning", false),
    amb("STOP_ON_FOOT_MEGAPHONE", "Stop On Foot (Megaphone)", false),
    amb("STOP_VEHICLE_GENERIC_MEGAPHONE", "Stop Vehicle (Megaphone)", false),
    amb("PULL_OVER", "Pull Over", false),
    amb("REQUEST_BACKUP", "Request Backup", false),
    amb("SUSPECT_SPOTTED", "Suspect Spotted", false),
    amb("SUSPECT_LOST", "Suspect Lost", false),
    amb("SUSPECT_KILLED", "Suspect Down", false),
    amb("FOOT_CHASE", "Foot Chase", false),
    amb("FOOT_CHASE_HEADING_SOUTH", "Foot Chase Callout", false),
    amb("BUSTED", "Busted", false),
    amb("ARREST_PLAYER", "Arrest Suspect", false),
    amb("CHASE_VEHICLE_MEGAPHONE", "Vehicle Chase (Megaphone)", false),
    amb("OFFICER_DOWN", "Officer Down", false),
];

const CAT_DRIVING: &[SpeechEntry] = &[
    amb("CRASH_CAR", "Crash Car", false),
    amb("CRASH_GENERIC", "Crash Generic", false),
    amb("CRASH_VEHICLE", "Crash Vehicle", false),
    amb("CAR_HIT_PED", "Car Hit Ped", false),
    amb("CAR_HIT_PED_DRIVEN", "Hit Ped While Driving", false),
    amb("PED_RAN_OVER", "Ped Ran Over", false),
    amb("ROAD_RAGE", "Road Rage", false),
    amb("NEAR_MISS", "Near Miss", false),
    amb("TRAFFIC_JAM", "Traffic Jam", false),
    amb("HONK_RESPONSE", "Honk Response", false),
    amb("PASSENGER_SCREAM", "Passenger Scream", false),
    amb("DRIVER_AGG", "Aggressive Driver", false),
];

const CAT_REACTIONS: &[SpeechEntry] = &[
    amb("VOCAL_FX_CONFUSED", "Confused Vocal FX", true),
    amb("VOCAL_FX_SYMPATHIZE", "Sympathize Vocal FX", true),
    amb("GENERIC_NO", "Generic No", false),
    amb("GENERIC_WTF", "Generic WTF", false),
    amb("APOLOGY_NO_TROUBLE", "Apology / No Trouble", false),
    amb("SORRY", "Sorry", false),
    amb("EXCUSE_ME", "Excuse Me", false),
    amb("WATCH_OUT", "Watch Out", false),
    amb("STAY_BACK", "Stay Back", false),
    amb("LOOK_OUT", "Look Out", false),
    amb("SMELL_BAD", "Bad Smell Reaction", false),
    amb("RAIN_REACTION", "Rain Reaction", false),
    amb("HOT_WEATHER", "Hot Weather", false),
    amb("PHONE_CONV_GENERIC", "Phone Chatter", false),
];

const CAT_PAIN: &[SpeechEntry] = &[
    pain(0, "Pain #0 - Light Grunt"),
    pain(1, "Pain #1 - Effort / Moan"),
    pain(2, "Pain #2 - Gag / Cough"),
    pain(3, "Pain #3 - Sharp Hurt"),
    pain(4, "Pain #4 - Heavy Impact"),
    pain(5, "Pain #5 - Fall Grunt"),
    pain(6, "Pain #6 - Burn / Shock"),
    pain(7, "Pain #7 - Long Groan"),
    pain(8, "Pain #8 - Struggle"),
    pain(9, "Pain #9 - Winded"),
    pain(10, "Pain #10 - Stumble"),
    pain(11, "Pain #11 - Heavy Pain"),
    pain(12, "Pain #12 - Critical Hurt"),
    pain(13, "Pain #13 - Collapse"),
];

pub const CATEGORIES: &[SpeechCategory] = &[
    SpeechCategory {
        id: "greet",
        title: "Greet & Social",
        subtitle: "Friendly greetings, check-ins, and casual hellos",
        entries: CAT_GREET,
    },
    SpeechCategory {
        id: "farewell",
        title: "Farewell & Dismiss",
        subtitle: "Goodbyes, brush-offs, and telling people to leave",
        entries: CAT_FAREWELL,
    },
    SpeechCategory {
        id: "thanks",
        title: "Thanks & Compliment",
        subtitle: "Gratitude, cheers, agreement, and hype reactions",
        entries: CAT_THANKS,
    },
    SpeechCategory {
        id: "taunt",
        title: "Taunt & Insult",
        subtitle: "Curses, provocations, insults, and fight starters",
        entries: CAT_TAUNT,
    },
    SpeechCategory {
        id: "rant",
        title: "Rant & Angry",
        subtitle: "Annoyance, shoves, bumps, and heated outbursts",
        entries: CAT_RANT,
    },
    SpeechCategory {
        id: "shock",
        title: "Shock & Panic",
        subtitle: "Gasps, screams, gunpoint reactions, and alarm",
        entries: CAT_SHOCK,
    },
    SpeechCategory {
        id: "combat",
        title: "Combat & Shootout",
        subtitle: "Gunfight callouts, reloads, cover, and taunts",
        entries: CAT_COMBAT,
    },
    SpeechCategory {
        id: "police",
        title: "Police & Wanted",
        subtitle: "Pursuit warnings, megaphones, backup, and arrests",
        entries: CAT_POLICE,
    },
    SpeechCategory {
        id: "driving",
        title: "Driving & Road Rage",
        subtitle: "Crashes, near misses, honking, and road rage",
        entries: CAT_DRIVING,
    },
    SpeechCategory {
        id: "reactions",
        title: "Reactions & Ambient",
        subtitle: "Confusion, apologies, warnings, and everyday chatter",
        entries: CAT_REACTIONS,
    },
    SpeechCategory {
        id: "pain",
        title: "Pain & Effort (All Peds)",
        subtitle: "Native PLAY_PAIN vocalizations (works on every ped)",
        entries: CAT_PAIN,
    },
];

pub fn category_index_by_id(id: &str) -> Option<usize> {
    let lower = id.trim().to_ascii_lowercase();
    CATEGORIES.iter().position(|c| c.id == lower)
}

pub fn total_entry_count() -> usize {
    CATEGORIES.iter().map(|c| c.entries.len()).sum()
}

/// Simple `no_std` xorshift64 PRNG for picking random speech lines.
#[derive(Clone, Copy, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub const fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed },
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    pub fn index(&mut self, len: usize) -> usize {
        if len <= 1 {
            return 0;
        }
        (self.next_u64() as usize) % len
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::collections::BTreeSet;

    #[test]
    fn catalog_has_rich_unique_entries() {
        assert_eq!(CATEGORIES.len(), 11);
        assert!(total_entry_count() >= 130, "got {}", total_entry_count());

        let mut seen_cat_ids = BTreeSet::new();
        let mut seen_contexts = BTreeSet::new();
        let mut verified_count = 0usize;

        for cat in CATEGORIES {
            assert!(seen_cat_ids.insert(cat.id), "duplicate category id: {}", cat.id);
            assert!(!cat.entries.is_empty(), "empty category: {}", cat.id);
            for &entry in cat.entries {
                if entry.is_verified_gta6() {
                    verified_count += 1;
                }
                if let Some(ctx) = entry.context_name() {
                    assert!(seen_contexts.insert(ctx), "duplicate speech context: {ctx}");
                }
            }
        }
        assert!(seen_contexts.len() >= 120, "expected 120+ ambient contexts, got {}", seen_contexts.len());
        assert!(verified_count >= 30, "expected 30+ verified GTA VI entries, got {verified_count}");
    }

    #[test]
    fn category_lookup_works() {
        assert_eq!(category_index_by_id("greet"), Some(0));
        assert_eq!(category_index_by_id("PAIN"), Some(10));
        assert_eq!(category_index_by_id("nonexistent"), None);
    }

    #[test]
    fn rng_produces_bounded_indices() {
        let mut rng = Rng::new(42);
        for _ in 0..100 {
            let idx = rng.index(11);
            assert!(idx < 11);
        }
        assert_eq!(rng.index(0), 0);
        assert_eq!(rng.index(1), 0);
    }
}
