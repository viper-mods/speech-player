//! Categorized library of 290+ real GTA VI (1.0.2.1) & RAGE9 ambient speech contexts and pain
//! vocalizations.
//!
//! Contexts marked `verified_gta6: true` have been confirmed directly in GTA VI 1.0.2.1
//! `audio.rpf` voice tables (`Core.Speech.Ped.rpf` — Jason, Lucia, police, and street NPCs).
//! Every entry is tested dynamically per ped via `AUDIO::DOES_CONTEXT_EXIST_FOR_THIS_PED`, and
//! the "Available For This Ped" menu view surfaces all working lines for whichever NPC you are
//! currently playing as.

/// One playable voice line entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechEntry {
    /// Ambient speech context played via `AUDIO::PLAY_PED_AMBIENT_SPEECH_NATIVE`.
    Ambient {
        context: &'static str,
        label: &'static str,
        verified_gta6: bool,
    },
    /// Ambient speech context identified directly by its verified GTA VI partial JOAAT hash.
    AmbientHash {
        partial_hash: u32,
        label: &'static str,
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
            SpeechEntry::AmbientHash { label, .. } => label,
            SpeechEntry::Pain { label, .. } => label,
        }
    }

    pub const fn context_name(self) -> Option<&'static str> {
        match self {
            SpeechEntry::Ambient { context, .. } => Some(context),
            SpeechEntry::AmbientHash { .. } | SpeechEntry::Pain { .. } => None,
        }
    }

    pub const fn is_verified_gta6(self) -> bool {
        match self {
            SpeechEntry::Ambient { verified_gta6, .. } => verified_gta6,
            SpeechEntry::AmbientHash { .. } | SpeechEntry::Pain { .. } => true,
        }
    }

    pub const fn is_pain(self) -> bool {
        matches!(self, SpeechEntry::Pain { .. })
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

const fn amb_hash(partial_hash: u32, label: &'static str) -> SpeechEntry {
    SpeechEntry::AmbientHash {
        partial_hash,
        label,
    }
}

const fn pain(id: i32, label: &'static str) -> SpeechEntry {
    SpeechEntry::Pain { id, label }
}

const CAT_GREET: &[SpeechEntry] = &[
    amb("GENERIC_GREET", "Generic Greet", true),
    amb("GREET_FRIENDLY", "Greet Friendly", true),
    amb("GREET_DISMISSIVE", "Greet Dismissive", true),
    amb("GREET_SHOUTED", "Greet Shouted", true),
    amb("GREET_WARY", "Greet Wary", true),
    amb("GREET_REJECT", "Greet Reject", true),
    amb("GREET_MORNING", "Good Morning", true),
    amb("GREET_MALE", "Greet Male", true),
    amb("GREET_FEMALE", "Greet Female", true),
    amb("YOU_AGAIN", "You Again", true),
    amb("CAN_I_HELP_YOU", "Can I Help You?", true),
    amb("CAN_WE_HELP_YOU", "Can We Help You?", true),
    amb("SEEN_ANYTHING", "Seen Anything?", true),
    amb("GOING_WELL", "Going Well", true),
    amb("GOING_BADLY", "Going Badly", true),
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
    amb("GOODBYE_WARY", "Goodbye Wary", true),
    amb("WHATEVER", "Whatever", true),
    amb("WHATEVER_COMMENT", "Whatever Comment", true),
    amb("WHATEVER_MINOR", "Whatever (Minor)", true),
    amb("WHATEVER_WARY", "Whatever (Wary)", true),
    amb("WHATEVER_FINAL", "Whatever (Final)", true),
    amb("WHATEVER_PERIMETER", "Whatever (Perimeter)", true),
    amb("MOVE_ALONG", "Move Along", true),
    amb("KEEP_MOVING", "Keep Moving", true),
    amb("KEEP_GOING", "Keep Going", true),
    amb("GET_LOST", "Get Lost", true),
    amb("GET_OUT", "Get Out", true),
    amb("GET_BACK", "Get Back", true),
    amb("JUST_LEAVE_ME", "Just Leave Me Alone", true),
    amb("IM_LEAVING", "I'm Leaving", true),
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
    amb("THANKS_WARY", "Thanks Wary", true),
    amb("GENERIC_AGREE", "Generic Agree", true),
    amb("AGREE_WARY", "Agree Wary", true),
    amb("GENERIC_NO_PROBLEM", "No Problem", true),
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
    amb("GENERIC_OUTRAGE_INSULT", "Outrage Insult", true),
    amb("INSULT_RESPONSE", "Insult Response", true),
    amb("INSULT_RESPONSE_DISMISSIVE", "Insult Response (Dismissive)", true),
    amb("GENERIC_CURSE_HIGH", "Curse High", true),
    amb("GENERIC_CURSE_TO_SELF", "Curse To Self", true),
    amb("VOCAL_FX_MOCK", "Mock Vocal FX", true),
    amb("PROVOKED_CONFUSED", "Provoked Confused", true),
    amb("VOCAL_FX_PROVOKED_CONFUSED", "Provoked Confused (Vocal FX)", true),
    amb("ANTISOCIAL_BEHAVIOR_RESPONSE", "Antisocial Response", true),
    amb("ANTISOCIAL_BEHAVIOR_RESPONSE_HIGH", "Antisocial Response High", true),
    amb("ANTISOCIAL_BEHAVIOR_RESPONSE_MALE", "Antisocial Response (Male)", true),
    amb("ANTISOCIAL_BEHAVIOR_RESPONSE_FEMALE", "Antisocial Response (Female)", true),
    amb("SHUT_UP", "Shut Up", true),
    amb("QUIT_IT", "Quit It", true),
    amb("STOP_THAT", "Stop That", true),
    amb("CHALLENGE_THREATEN_SUPPORT", "Challenge / Threaten", true),
    amb("SHOCK_THEM", "Shock Them", true),
    amb_hash(0x7544_FF0B, "Street Taunt (GTA VI Verified)"),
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
    amb("BUMP", "Bumped Into", true),
    amb("BLOCKED", "Blocked Path", true),
    amb("TOO_CLOSE", "Too Close", true),
    amb("PLAYER_TOO_CLOSE", "Player Too Close", true),
    amb("PLAYER_FOLLOWING", "Stop Following Me", true),
    amb("DEFENSIVE_SHOVE", "Defensive Shove", true),
    amb("VOCAL_FX_ANNOYED", "Annoyed Vocal FX", true),
    amb("HOLD_IT", "Hold It", true),
    amb("HOLD_UP", "Hold Up", true),
    amb("JUST_STOP", "Just Stop", true),
    amb("JUST_STOP_HIGH", "Just Stop (High)", true),
    amb("TALKDOWN", "Talkdown", true),
    amb("TALKDOWN_LOW", "Talkdown (Low)", true),
    amb("TALKDOWN_HIGH", "Talkdown (High)", true),
    amb("TALKDOWN_ESCALATED", "Talkdown (Escalated)", true),
    amb("FINAL_WARNING", "Final Warning", true),
    amb("LAST_WARNING", "Last Warning", true),
    amb("GENERIC_NOT_IMPRESSED", "Not Impressed", true),
    amb("GENERIC_DISAPPOINTED", "Disappointed", true),
    amb("GENERIC_FRIGHTENED_HIGH", "Frightened Outburst", true),
    amb("GENERIC_WAR_CRY", "War Cry", false),
    amb("DODGE", "Dodge / Watch It", false),
    amb("SHOVE", "Shoved", false),
    amb("BLOCKED_GENERIC", "Blocked Path (Alt)", false),
    amb("BLOCKED_IN_PURSUIT", "Blocked In Pursuit", false),
    amb("JACKED_GENERIC", "Carjacked (Victim)", false),
    amb("JACKED_CAR", "Carjacked Car", false),
    amb("JACKING_GENERIC", "Carjacking (Attacker)", false),
    amb("JACKING_ORDER", "Get Out Of The Car", false),
];

const CAT_SHOCK: &[SpeechEntry] = &[
    amb("GENERIC_SHOCKED", "Shocked", true),
    amb("GENERIC_SHOCKED_HIGH", "Shocked High", true),
    amb("ATTACKED_REACTION", "Attacked Reaction", true),
    amb("VOCAL_FX_ATTACKED_REACTION", "Attacked Reaction (Vocal FX)", true),
    amb("CAUGHT_OFF_GUARD", "Caught Off Guard", true),
    amb("SNAP_REACTION_SUDDEN", "Sudden Snap Reaction", true),
    amb("SNAP_REACTION_ONGOING", "Ongoing Snap Reaction", true),
    amb("INCOMING_REACTION", "Incoming Reaction", true),
    amb("COMBAT_FLEE", "Fleeing Panic", true),
    amb("COMBAT_SURRENDER", "Surrender", true),
    amb("COMBAT_COWER_OVERWHELMED", "Cower Overwhelmed", true),
    amb("IM_HIT", "I'm Hit!", true),
    amb("NOWHERE_TO_GO", "Nowhere To Go", true),
    amb("CALM_CIVILIAN", "Calm Civilian", true),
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
    amb("SHOTS_FIRED", "Shots Fired!", true),
    amb("SHOT_AT_NEAR_MISS", "Shot At / Near Miss", true),
    amb("OPENS_FIRE", "Opening Fire", true),
    amb("OPENS_FIRE_GROUP", "Opening Fire (Group)", true),
    amb("RELOAD_NEEDED", "Reload Needed", true),
    amb("COMBAT_RIFF", "Combat Riff", true),
    amb("HEAT_RIFF", "Heat Riff", true),
    amb("HEAT_RIFF_HIGH", "Heat Riff High", true),
    amb("COMBAT_CLEAR", "Combat Clear", true),
    amb("COMBAT_COPY", "Combat Copy", true),
    amb("COMBAT_NEGATIVE", "Combat Negative", true),
    amb("COMBAT_CURSE_TO_SELF", "Combat Curse To Self", true),
    amb("COMBAT_COMMENT_UNEXPECTED", "Combat Unexpected", true),
    amb("TAKE_COVER", "Take Cover", true),
    amb("KEEP_COVER", "Keep Cover", true),
    amb("GET_IN_COVER", "Get In Cover", true),
    amb("COVER_ME", "Cover Me", true),
    amb("COVER_FRIENDLY", "Covering Friendly", true),
    amb("COVER_FRIENDLY_RELOAD", "Cover Me (Reloading)", true),
    amb("COVER_FRIENDLY_MOVE", "Cover Me (Moving)", true),
    amb("MOVE_UP", "Move Up", true),
    amb("BACK_UP", "Back Up", true),
    amb("FALL_BACK", "Fall Back", true),
    amb("PINNED_DOWN", "Pinned Down", true),
    amb("PINNED_DOWN_SOLO", "Pinned Down (Solo)", true),
    amb("PINNED_DOWN_SOLO_OVERWHELMED", "Pinned Down (Overwhelmed)", true),
    amb("SHOOTING_TIRES", "Shooting Tires", true),
    amb("GRENADE_CALLOUT", "Grenade Callout", true),
    amb("CALLOUT_FLASHBANG", "Flashbang Callout", true),
    amb("CLOSE_RANGE_DO_OR_DIE", "Close Range Do Or Die", true),
    amb("DESPERATE_CHARGE", "Desperate Charge", true),
    amb("SPREAD_OUT", "Spread Out", true),
    amb("GROUP_UP", "Group Up", true),
    amb("CANT_REACH_EM", "Can't Reach 'Em", true),
    amb("DAMAGE_STRUCTURE", "Damage Structure", true),
    amb("COMBAT_TAUNT", "Combat Taunt", false),
    amb("SHOOT", "Shoot / Open Fire", false),
    amb("RELOAD", "Reloading", false),
    amb("MOVE_IN", "Move In", false),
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
    amb("SHOW_ME_YOUR_HANDS_COMBAT", "Show Me Your Hands!", true),
    amb("DROP_THE_WEAPON_HIGH", "Drop The Weapon (High)", true),
    amb("DROP_THE_WEAPON_LOW", "Drop The Weapon (Low)", true),
    amb("DROP_THE_WEAPON_SNAP", "Drop The Weapon (Snap)", true),
    amb("DROP_THE_GUN_FINAL_WARNING", "Drop The Gun (Final Warning)", true),
    amb("DONT_MOVE_COMBAT", "Don't Move (Combat)", true),
    amb("DONT_MOVE_HIGH", "Don't Move (High)", true),
    amb("DONT_MOVE_SNAP_LOW", "Don't Move (Low)", true),
    amb("DONT_MOVE_SNAP_MED", "Don't Move (Med)", true),
    amb("GET_DOWN_HIGH", "Get Down!", true),
    amb("GET_ON_THE_GROUND_COMBAT", "Get On The Ground!", true),
    amb("STAY_DOWN", "Stay Down!", true),
    amb("STOP_THE_VEHICLE_HIGH", "Stop The Vehicle!", true),
    amb("PULL_OVER", "Pull Over", true),
    amb("STOP_RUNNING_CHASE", "Stop Running (Chase)", true),
    amb("STOP_RUNNING", "Stop Running", true),
    amb("FOOT_CHASE", "Foot Chase", true),
    amb("FOOT_CHASE_GROUP", "Foot Chase (Group)", true),
    amb("WEAPON_DRAWN_CALLOUT", "Weapon Drawn!", true),
    amb("I_HAVE_VISUAL", "I Have Visual", true),
    amb("I_HAVE_VISUAL_GROUP", "I Have Visual (Group)", true),
    amb("I_HAVE_VISUAL_FEMALE", "I Have Visual (Female)", true),
    amb("LOST_VISUAL", "Lost Visual", true),
    amb("NO_VISUAL", "No Visual", true),
    amb("POSSIBLE_VISUAL", "Possible Visual", true),
    amb("SUDDEN_VISUAL", "Sudden Visual", true),
    amb("SUDDEN_VISUAL_HIGH", "Sudden Visual (High)", true),
    amb("SUSPECT_WOUNDED", "Suspect Wounded", true),
    amb("SUBJECT_WOUNDED", "Subject Wounded", true),
    amb("SUBJECT_DOWN", "Subject Down", true),
    amb("OFFICER_DOWN", "Officer Down!", true),
    amb("SUSPECT_WENT_THAT_WAY", "Suspect Went That Way", true),
    amb("SUSPECT_WENT_THAT_WAY_FEMALE", "Suspect Went That Way (F)", true),
    amb("SUSPECT_WENT_IN_THERE", "Suspect Went In There", true),
    amb("ARREST_CALM", "Arrest (Calm)", true),
    amb("DISPATCH_ARREST", "Dispatch Arrest", true),
    amb("DISPATCH_COPY", "Dispatch Copy", true),
    amb("DISPATCH_NEGATIVE", "Dispatch Negative", true),
    amb("UNIT_READY", "Unit Ready", true),
    amb("MAKE_PERIMETER", "Make Perimeter", true),
    amb("SURROUNDED_MEGAPHONE", "Surrounded (Megaphone)", true),
    amb("CALL_FOR_SUPPORT", "Call For Support", true),
    amb("SEARCHING_RIFF", "Searching Riff", true),
    amb("SEARCHING_CHECK_THAT_OUT", "Searching: Check That Out", true),
    amb("FORGIVE_CRIME", "Forgive Crime", true),
    amb("INITIATE_CONTACT_WITH_SUSPECT_HIGH_WANTED", "Contact Suspect (High Wanted)", true),
    amb("INITIATE_CONTACT_WITH_SUSPECT_LOW_WANTED", "Contact Suspect (Low Wanted)", true),
    amb("INITIATE_CONTACT_WITH_SUSPECT_ARMED", "Contact Suspect (Armed)", true),
    amb("LAW_INTERACT_CONFRONT", "Law Confront", true),
    amb("LAW_INTERACT_SUSPICIOUS", "Law Suspicious", true),
    amb("LAW_INTERACT_LOW_SUSPICION", "Law Low Suspicion", true),
    amb("LAW_INTERACT_HOLD_UP", "Law Hold Up", true),
    amb("LAW_INTERACT_MOVE_ALONG", "Law Move Along", true),
    amb("LAW_INTERACT_NO_BUSINESS_HERE", "No Business Here", true),
    amb("LAW_INTERACT_APPROACH_AREA", "Law Approach Area", true),
    amb("LAW_INTERACT_APPROACH_ACTIVITY", "Law Approach Activity", true),
    amb("GUARD_SPOTTED_ENTERING", "Guard Spotted Entering", true),
    amb("BRIBE_OFFER", "Bribe Offer", true),
    amb("CRIMINAL_WARNING", "Criminal Warning", false),
    amb("STOP_ON_FOOT_MEGAPHONE", "Stop On Foot (Megaphone)", false),
    amb("STOP_VEHICLE_GENERIC_MEGAPHONE", "Stop Vehicle (Megaphone)", false),
    amb("REQUEST_BACKUP", "Request Backup", false),
    amb("SUSPECT_SPOTTED", "Suspect Spotted", false),
    amb("SUSPECT_LOST", "Suspect Lost", false),
    amb("SUSPECT_KILLED", "Suspect Down", false),
    amb("BUSTED", "Busted", false),
    amb("ARREST_PLAYER", "Arrest Suspect", false),
    amb("CHASE_VEHICLE_MEGAPHONE", "Vehicle Chase (Megaphone)", false),
];

const CAT_DRIVING: &[SpeechEntry] = &[
    amb("DODGE_CAR", "Dodge Car!", true),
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
    amb("GENERIC_FOLLOWUP", "Generic Followup", true),
    amb("GENERIC_HIGH_FOLLOWUP", "High Followup", true),
    amb("GENERIC_NO_IDEA", "No Idea", true),
    amb("GENERIC_SEGUE", "Generic Segue", true),
    amb("LISTENING_BORED", "Listening (Bored)", true),
    amb("LISTENING_MUTTER", "Listening (Mutter)", true),
    amb("LISTENING_DISBELIEF", "Listening (Disbelief)", true),
    amb("LISTENING_UNSURE", "Listening (Unsure)", true),
    amb("LISTENING_COOL", "Listening (Cool)", true),
    amb("LISTENING_DISAGREE", "Listening (Disagree)", true),
    amb("PHONE_MUTTER", "Phone Mutter", true),
    amb("DISCOVERY_MUTTER", "Discovery Mutter", true),
    amb("CHECK_THAT_OUT", "Check That Out", true),
    amb("CHECK_THIS_OUT", "Check This Out", true),
    amb("CALL_OUT_OVER_THERE", "Over There!", true),
    amb("NOTHING_HERE", "Nothing Here", true),
    amb("INTERVIEW_IGNORED", "Ignored", true),
    amb("COMESBACK_OUTSIDER", "Outsider Comeback", true),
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

const CAT_CONFRONT: &[SpeechEntry] = &[
    amb("PROVOKE_STARING", "Provoke: Staring", false),
    amb("PROVOKE_FOLLOWING", "Provoke: Following", false),
    amb("PROVOKE_TRESPASS", "Provoke: Trespassing", false),
    amb("PROVOKE_BUMPED_INTO", "Provoke: Bumped Into", false),
    amb("PROVOKE_HIT_CAR", "Provoke: Hit Car", false),
    amb("PROVOKE_BAR", "Provoke: Bar Confrontation", false),
    amb("WON_DISPUTE", "Won Dispute / Argument", false),
    amb("SHOUT_INSULT", "Shout Insult", false),
    amb("SHOUT_THREATEN_PED", "Shout Threaten (Ped)", false),
    amb("SHOUT_THREATEN_GANG", "Shout Threaten (Gang)", false),
    amb("SHOUT_THREATEN_COP", "Shout Threaten (Cop)", false),
    amb("CHALLENGE_ACCEPTED_HIT_CAR", "Challenge Accepted (Hit Car)", false),
    amb("FRIEND_FOLLOWED_BY_PLAYER", "Friend Followed By Player", false),
    amb("SEE_WEIRDO_PHONE", "See Weirdo (On Phone)", false),
    amb("PHONE_SURPRISE_PLAYER_APPEARANCE", "Weirded Out By Appearance", false),
    amb("GENERIC_INTERRUPT_ANNOYED", "Interrupted (Annoyed)", false),
    amb("NO_LOITERING_MEGAPHONE", "No Loitering (Megaphone)", false),
    amb("STARING_REACTION", "Staring Reaction", false),
    amb("STOP_STARING", "Stop Staring", false),
    amb("CONFRONT_GENERIC", "Confront Generic", false),
    amb("CONFRONT_PLAYER", "Confront Player", false),
    amb("PERSONAL_SPACE", "Personal Space", false),
    amb("CREEP_REACTION", "Creep Reaction", false),
    amb("FOLLOWING_PLAYER", "Following Reaction", false),
    amb("DEFUSE_GENERIC", "Defuse Situation", false),
    amb("ANTAGONIZE_GENERIC", "Antagonize Generic", false),
    amb("INTIMIDATE_GENERIC", "Intimidate Generic", false),
    amb("WARNING_GENERIC", "Warning Generic", false),
];

const CAT_CONVERSATIONS: &[SpeechEntry] = &[
    amb("BLUEGILL_BARTENDER", "Bartender Banter", true),
    amb("CHAT_ACROSS_STREET_STATE", "Chat Across Street (Start)", false),
    amb("CHAT_ACROSS_STREET_RESP", "Chat Across Street (Reply)", false),
    amb("GOODBYE_ACROSS_STREET", "Goodbye Across Street", false),
    amb("AGREE_ACROSS_STREET", "Agree Across Street", false),
    amb("TOUR_CHAT", "Tour Group Chat", false),
    amb("SHOP_BANTER", "Shop Banter", false),
    amb("GOLF_CHAT", "Golf Group Chat", false),
    amb("TENNIS_CHAT", "Tennis Group Chat", false),
    amb("HOOKER_CHAT_SOLO", "Street Chat (Solo)", false),
    amb("LAUGH", "Laugh / Chuckle", false),
    amb("LOOKING_AT_PHONE", "Looking At Phone", false),
    amb("PHONE_CALL_COPS", "Phone: Calling Cops", false),
    amb("PHONE_SURPRISE_GUNFIRE", "Phone: Gunfire Surprise", false),
    amb("PHONE_SURPRISE_EXPLOSION", "Phone: Explosion Surprise", false),
    amb("PHONE_CONV1_INTRO", "Phone Call #1 - Intro", false),
    amb("PHONE_CONV1_CHAT1", "Phone Call #1 - Chat 1", false),
    amb("PHONE_CONV1_CHAT2", "Phone Call #1 - Chat 2", false),
    amb("PHONE_CONV1_CHAT3", "Phone Call #1 - Chat 3", false),
    amb("PHONE_CONV1_OUTRO", "Phone Call #1 - Outro", false),
    amb("PHONE_CONV2_INTRO", "Phone Call #2 - Intro", false),
    amb("PHONE_CONV2_CHAT1", "Phone Call #2 - Chat 1", false),
    amb("PHONE_CONV2_CHAT2", "Phone Call #2 - Chat 2", false),
    amb("PHONE_CONV2_CHAT3", "Phone Call #2 - Chat 3", false),
    amb("PHONE_CONV2_OUTRO", "Phone Call #2 - Outro", false),
    amb("PHONE_CONV3_INTRO", "Phone Call #3 - Intro", false),
    amb("PHONE_CONV3_CHAT1", "Phone Call #3 - Chat 1", false),
    amb("PHONE_CONV3_CHAT2", "Phone Call #3 - Chat 2", false),
    amb("PHONE_CONV3_CHAT3", "Phone Call #3 - Chat 3", false),
    amb("PHONE_CONV3_OUTRO", "Phone Call #3 - Outro", false),
    amb("PHONE_CONV4_INTRO", "Phone Call #4 - Intro", false),
    amb("PHONE_CONV4_CHAT1", "Phone Call #4 - Chat 1", false),
    amb("PHONE_CONV4_CHAT2", "Phone Call #4 - Chat 2", false),
    amb("PHONE_CONV4_CHAT3", "Phone Call #4 - Chat 3", false),
    amb("PHONE_CONV4_OUTRO", "Phone Call #4 - Outro", false),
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
        subtitle: "Friendly, dismissive, wary, and passing street greetings",
        entries: CAT_GREET,
    },
    SpeechCategory {
        id: "farewell",
        title: "Farewell & Dismiss",
        subtitle: "Goodbyes, brush-offs, move-along, and telling people to leave",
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
        subtitle: "Outrage insults, curses, provocations, and antisocial responses",
        entries: CAT_TAUNT,
    },
    SpeechCategory {
        id: "rant",
        title: "Rant & Altercation",
        subtitle: "Bumps, shoves, too-close, warnings, talkdowns, and heated outbursts",
        entries: CAT_RANT,
    },
    SpeechCategory {
        id: "shock",
        title: "Shock & Panic",
        subtitle: "Gasps, attacked reactions, fleeing, surrender, and alarm",
        entries: CAT_SHOCK,
    },
    SpeechCategory {
        id: "combat",
        title: "Combat & Shootout",
        subtitle: "Gunfight callouts, reloads, cover, pinned down, and combat riffs",
        entries: CAT_COMBAT,
    },
    SpeechCategory {
        id: "police",
        title: "Police & Wanted",
        subtitle: "Pursuit warnings, visual callouts, arrest commands, and dispatch",
        entries: CAT_POLICE,
    },
    SpeechCategory {
        id: "driving",
        title: "Driving & Road Rage",
        subtitle: "Dodge car, crashes, near misses, honking, and road rage",
        entries: CAT_DRIVING,
    },
    SpeechCategory {
        id: "reactions",
        title: "Reactions & Ambient",
        subtitle: "Listening reactions, phone mutters, followups, and everyday chatter",
        entries: CAT_REACTIONS,
    },
    SpeechCategory {
        id: "confront",
        title: "Confront & Provoke",
        subtitle: "Staring, following, trespassing, personal space, and confrontation lines",
        entries: CAT_CONFRONT,
    },
    SpeechCategory {
        id: "conversations",
        title: "Ped Conversations",
        subtitle: "Ambient banter, across-the-street chat, phone calls, and social chatter",
        entries: CAT_CONVERSATIONS,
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
        assert_eq!(CATEGORIES.len(), 13);
        assert!(total_entry_count() >= 350, "got {}", total_entry_count());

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
        assert!(seen_contexts.len() >= 335, "expected 335+ ambient contexts, got {}", seen_contexts.len());
        assert!(verified_count >= 210, "expected 210+ verified GTA VI entries, got {verified_count}");
    }

    #[test]
    fn category_lookup_works() {
        assert_eq!(category_index_by_id("greet"), Some(0));
        assert_eq!(category_index_by_id("confront"), Some(10));
        assert_eq!(category_index_by_id("conversations"), Some(11));
        assert_eq!(category_index_by_id("PAIN"), Some(12));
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
