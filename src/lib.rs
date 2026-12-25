//! Voice Lines & Speech Player (`viper_speech_player`) for GTA VI (VIper).
//!
//! Lets players trigger 135+ categorized ambient speech lines and vocalizations for Jason,
//! Lucia, or any NPC ped they are currently playing as, with live per-ped availability
//! detection, speech style presets, optional voice override, instant Play Speech / Play Random /
//! Stop Speech buttons, rebindable quick-play hotkeys, searchable Mod Menu, and custom Launcher UI.

#![cfg_attr(not(test), no_std)]
#![cfg_attr(test, allow(dead_code))]

extern crate alloc;

mod catalog;
mod config;
mod speech_engine;

#[cfg(not(test))]
mod runtime {
    use alloc::format;
    use alloc::rc::Rc;
    use alloc::string::{String, ToString};
    use alloc::vec::Vec;
    use core::cell::RefCell;

    use viper::menu::{Event, Menu, MenuHandler, Page, Row};
    use viper::{Game, Mod, Result};

    use crate::catalog::{Rng, SpeechEntry, CATEGORIES, total_entry_count};
    use crate::config::{format_played_notice, matches_query, ModConfig};
    use crate::speech_engine::{
        does_context_exist_for_ped, is_speech_playing, natives_ready, play_ambient_speech,
        play_pain, stop_current_speech, SpeechStyle, VoiceOverride,
    };

    const PAGE_MAIN: u32 = 0;
    const PAGE_SETTINGS: u32 = 1;
    const PAGE_SEARCH_ALL: u32 = 2;
    const PAGE_CATEGORY_BASE: u32 = 100;

    struct ModState {
        config: ModConfig,
        rng: Rng,
        last_played: Option<SpeechEntry>,
        saved_custom_voice: Option<String>,
        // Active filtered entries for the currently open category or search-all page:
        active_cat_entries: Vec<SpeechEntry>,
        active_cat_index: usize,
        active_search_entries: Vec<SpeechEntry>,
    }

    impl ModState {
        fn new(config: ModConfig) -> Self {
            let saved_custom_voice = config.custom_voice_name().map(|s| s.to_string());
            Self {
                config,
                rng: Rng::new(0x5A17_C0DE_1337_BEEF),
                last_played: None,
                saved_custom_voice,
                active_cat_entries: Vec::new(),
                active_cat_index: 0,
                active_search_entries: Vec::new(),
            }
        }
    }

    pub fn register(m: &mut Mod) {
        m.author("VIper Community")
            .description("Play 135+ categorized voice lines & speech as Jason, Lucia, or any NPC")
            .url("https://viper-mods.com");

        let mut initial = ModConfig::default();
        initial.apply_lookup(|k| m.setting(k));

        let state = Rc::new(RefCell::new(ModState::new(initial)));

        // Standardized Mod Menu (auto-assigned F5-F12 in Key Bindings; zero hardcoded F-keys).
        m.mod_menu(SpeechMenu {
            state: Rc::clone(&state),
        });

        // Rebindable quick-play actions (unbound by default per VIper key binding rules).
        {
            let st = Rc::clone(&state);
            m.unbound_action("play_speech", move |g| {
                play_last_or_random(g, &mut st.borrow_mut())
            });
        }
        {
            let st = Rc::clone(&state);
            m.unbound_action("play_random", move |g| {
                let mut s = st.borrow_mut();
                let cat_idx = s.config.quick_category;
                play_random_in_category(g, &mut s, cat_idx)
            });
        }
        {
            let st = Rc::clone(&state);
            m.unbound_action("stop_speech", move |g| stop_player_speech(g, &st.borrow()));
        }
        {
            let st = Rc::clone(&state);
            m.unbound_action("cycle_category", move |g| {
                let mut s = st.borrow_mut();
                s.config.quick_category = (s.config.quick_category + 1) % CATEGORIES.len();
                s.config.save(g);
                let title = CATEGORIES[s.config.quick_category].title;
                if s.config.notifications {
                    let _ = g.notify(&format!("Speech quick category: {title}"));
                }
                Ok(())
            });
        }

        // Live config reload when settings are updated from the VIper overlay/launcher.
        {
            let st = Rc::clone(&state);
            m.on_config_reload(move |cfg| {
                let mut updated = ModConfig::default();
                updated.apply_lookup(|k| cfg.get(&format!("mod.{k}")));
                let mut s = st.borrow_mut();
                if let Some(custom) = updated.custom_voice_name() {
                    s.saved_custom_voice = Some(custom.to_string());
                }
                s.config = updated;
            });
        }

        m.on_unload(|g| {
            if let Ok(ped) = g.player() {
                if let Ok(h) = ped.handle() {
                    stop_current_speech(h);
                }
            }
            Ok(())
        });
    }

    fn player_handle(g: &Game<'_>) -> Result<viper::ScriptHandle> {
        g.player()?.handle()
    }

    fn play_entry(g: &Game<'_>, s: &mut ModState, entry: SpeechEntry) -> Result<bool> {
        if !natives_ready() {
            let _ = g.notify("Speech natives unavailable on this game build.");
            return Ok(false);
        }
        let ped = player_handle(g)?;
        let voice_hash = s.config.voice_override.voice_hash();
        let ok = match entry {
            SpeechEntry::Ambient { context, .. } => play_ambient_speech(
                ped,
                context,
                voice_hash,
                s.config.speech_style,
                s.config.allow_repeat,
            ),
            SpeechEntry::Pain { id, .. } => play_pain(ped, id, s.config.pain_intensity as f32),
        };
        if ok {
            s.last_played = Some(entry);
            if s.config.notifications {
                let _ = g.notify(&format_played_notice(
                    entry.label(),
                    &s.config.voice_override,
                    s.config.speech_style,
                ));
            }
        } else if s.config.notifications {
            let _ = g.notify(&format!(
                "Voice has no line for '{}'. Try another line or Voice Override.",
                entry.label()
            ));
        }
        Ok(ok)
    }

    fn play_last_or_random(g: &Game<'_>, s: &mut ModState) -> Result<()> {
        if let Some(entry) = s.last_played {
            let _ = play_entry(g, s, entry)?;
            return Ok(());
        }
        let cat_idx = s.config.quick_category;
        play_random_in_category(g, s, cat_idx)
    }

    fn play_random_in_category(g: &Game<'_>, s: &mut ModState, cat_idx: usize) -> Result<()> {
        if !natives_ready() {
            let _ = g.notify("Speech natives unavailable on this game build.");
            return Ok(());
        }
        let ped = player_handle(g)?;
        let cat = &CATEGORIES[cat_idx.min(CATEGORIES.len() - 1)];

        // Prefer lines the current ped actually supports when using Auto voice.
        let mut pool: Vec<SpeechEntry> = Vec::new();
        if s.config.voice_override.is_auto() {
            for &entry in cat.entries {
                match entry {
                    SpeechEntry::Pain { .. } => pool.push(entry),
                    SpeechEntry::Ambient { context, .. } => {
                        if does_context_exist_for_ped(ped, context) {
                            pool.push(entry);
                        }
                    }
                }
            }
        }
        if pool.is_empty() {
            pool.extend_from_slice(cat.entries);
        }

        // Try up to pool.len() candidates starting from a random offset so we land on a playable line.
        let start = s.rng.index(pool.len());
        let voice_hash = s.config.voice_override.voice_hash();
        for step in 0..pool.len() {
            let entry = pool[(start + step) % pool.len()];
            let ok = match entry {
                SpeechEntry::Ambient { context, .. } => play_ambient_speech(
                    ped,
                    context,
                    voice_hash,
                    s.config.speech_style,
                    s.config.allow_repeat,
                ),
                SpeechEntry::Pain { id, .. } => play_pain(ped, id, s.config.pain_intensity as f32),
            };
            if ok {
                s.last_played = Some(entry);
                if s.config.notifications {
                    let _ = g.notify(&format_played_notice(
                        entry.label(),
                        &s.config.voice_override,
                        s.config.speech_style,
                    ));
                }
                return Ok(());
            }
        }

        if s.config.notifications {
            let _ = g.notify(&format!(
                "No '{}' lines matched this ped's voice. Try another category or Voice Override.",
                cat.title
            ));
        }
        Ok(())
    }

    fn stop_player_speech(g: &Game<'_>, s: &ModState) -> Result<()> {
        let ped = player_handle(g)?;
        let was_playing = is_speech_playing(ped);
        stop_current_speech(ped);
        if s.config.notifications {
            let msg = if was_playing {
                "Speech stopped."
            } else {
                "No active speech to stop."
            };
            let _ = g.notify(msg);
        }
        Ok(())
    }

    struct SpeechMenu {
        state: Rc<RefCell<ModState>>,
    }

    impl SpeechMenu {
        fn build_main_rows(g: &Game<'_>, s: &ModState) -> Vec<Row> {
            let ped_opt = player_handle(g).ok();
            let auto_voice = s.config.voice_override.is_auto();
            let quick_cat = &CATEGORIES[s.config.quick_category.min(CATEGORIES.len() - 1)];

            let mut rows = Vec::with_capacity(CATEGORIES.len() + 6);

            let play_detail = match s.last_played {
                Some(entry) => entry.label().to_string(),
                None => format!("Random: {}", quick_cat.title),
            };
            rows.push(
                Row::action("Play Speech")
                    .detail(play_detail)
                    .description("Play the last selected voice line (or a random line from your Quick Category)."),
            );
            rows.push(
                Row::action("Play Random in Category")
                    .detail(quick_cat.title)
                    .description("Pick and play a random supported voice line from the active Quick Category."),
            );
            rows.push(
                Row::action("Stop Speech")
                    .description("Immediately stop any currently playing speech on your character."),
            );

            for cat in CATEGORIES {
                let detail = if auto_voice {
                    if let Some(ped) = ped_opt {
                        let supported = cat
                            .entries
                            .iter()
                            .filter(|&&e| match e {
                                SpeechEntry::Pain { .. } => true,
                                SpeechEntry::Ambient { context, .. } => {
                                    does_context_exist_for_ped(ped, context)
                                }
                            })
                            .count();
                        if supported > 0 {
                            format!("{supported}/{} avail", cat.entries.len())
                        } else {
                            format!("{} lines", cat.entries.len())
                        }
                    } else {
                        format!("{} lines", cat.entries.len())
                    }
                } else {
                    format!("{} lines", cat.entries.len())
                };
                rows.push(
                    Row::submenu(cat.title)
                        .detail(detail)
                        .description(cat.subtitle),
                );
            }

            rows.push(
                Row::submenu("Search All Speech Lines")
                    .detail(format!("{} total", total_entry_count()))
                    .description("Filter all 135+ speech contexts and pain vocalizations by name."),
            );
            rows.push(
                Row::submenu("Settings")
                    .detail(s.config.voice_override.label())
                    .description("Voice override, speech style preset, repeat mode, and filter options."),
            );

            rows
        }

        fn build_category_rows(
            g: &Game<'_>,
            s: &mut ModState,
            cat_idx: usize,
            query: &str,
        ) -> Vec<Row> {
            let ped_opt = player_handle(g).ok();
            let auto_voice = s.config.voice_override.is_auto();
            let cat = &CATEGORIES[cat_idx.min(CATEGORIES.len() - 1)];

            s.active_cat_index = cat_idx;
            s.active_cat_entries.clear();

            let mut rows = Vec::new();
            rows.push(
                Row::action(format!("Play Random ({})", cat.title))
                    .description("Play a random line from this category (prefers lines your ped supports)."),
            );
            rows.push(
                Row::action("Stop Speech")
                    .description("Stop currently playing speech."),
            );

            for &entry in cat.entries {
                if !matches_query(entry.label(), entry.context_name(), query) {
                    continue;
                }
                let supported = match (auto_voice, ped_opt, entry) {
                    (_, _, SpeechEntry::Pain { .. }) => true,
                    (true, Some(ped), SpeechEntry::Ambient { context, .. }) => {
                        does_context_exist_for_ped(ped, context)
                    }
                    _ => false,
                };
                if auto_voice && s.config.only_supported && !supported {
                    continue;
                }
                s.active_cat_entries.push(entry);
                let mut row = Row::action(entry.label());
                if supported {
                    row = row.marked(true).detail("Ready");
                } else if let Some(ctx) = entry.context_name() {
                    row = row.detail(ctx);
                }
                if let Some(ctx) = entry.context_name() {
                    if entry.is_verified_gta6() {
                        row = row.description(format!("Context: {ctx} (GTA VI verified)"));
                    } else {
                        row = row.description(format!("Context: {ctx}"));
                    }
                } else {
                    row = row.description("Native PLAY_PAIN vocalization (supported by every ped).");
                }
                rows.push(row);
            }

            if s.active_cat_entries.is_empty() {
                rows.push(Row::action(
                    "No matching lines (disable 'Only Supported' or clear search)",
                ));
            }
            rows
        }

        fn build_search_all_rows(g: &Game<'_>, s: &mut ModState, query: &str) -> Vec<Row> {
            let ped_opt = player_handle(g).ok();
            let auto_voice = s.config.voice_override.is_auto();
            s.active_search_entries.clear();

            let mut rows = Vec::new();
            for cat in CATEGORIES {
                for &entry in cat.entries {
                    if !matches_query(entry.label(), entry.context_name(), query) {
                        continue;
                    }
                    let supported = match (auto_voice, ped_opt, entry) {
                        (_, _, SpeechEntry::Pain { .. }) => true,
                        (true, Some(ped), SpeechEntry::Ambient { context, .. }) => {
                            does_context_exist_for_ped(ped, context)
                        }
                        _ => false,
                    };
                    if auto_voice && s.config.only_supported && !supported {
                        continue;
                    }
                    s.active_search_entries.push(entry);
                    let mut row = Row::action(entry.label()).detail(cat.title);
                    if supported {
                        row = row.marked(true);
                    }
                    if let Some(ctx) = entry.context_name() {
                        row = row.description(format!("{} | Context: {ctx}", cat.title));
                    }
                    rows.push(row);
                }
            }
            if s.active_search_entries.is_empty() {
                rows.push(Row::action("No matching speech lines"));
            }
            rows
        }

        fn build_settings_rows(s: &ModState) -> Vec<Row> {
            let quick_cat = &CATEGORIES[s.config.quick_category.min(CATEGORIES.len() - 1)];
            alloc::vec![
                Row::action("Quick Category")
                    .detail(quick_cat.title)
                    .description("Press Enter to cycle the category used by 'Play Random in Category' and quick-play hotkeys."),
                Row::action("Speech Style")
                    .detail(s.config.speech_style.label())
                    .description("Press Enter to cycle RAGE speech parameter presets (Force Normal works best for most lines)."),
                Row::action("Voice Override")
                    .detail(s.config.voice_override.label())
                    .description("Press Enter to cycle Auto / Jason / Lucia (Auto uses whichever ped you are currently playing as)."),
                Row::toggle("Allow Repeat", s.config.allow_repeat)
                    .description("Allow replaying the same voice line back-to-back without cooldown."),
                Row::toggle("Only Supported Lines", s.config.only_supported)
                    .description("When Voice is Auto, hide lines not found on your current ped's voice."),
                Row::action("Pain Intensity")
                    .detail(format!("{}", s.config.pain_intensity))
                    .description("Press Enter to cycle intensity (10-100) passed to PLAY_PAIN for Pain & Effort vocalizations."),
                Row::toggle("Show Notifications", s.config.notifications)
                    .description("Display a brief notification when triggering or stopping speech."),
            ]
        }

        fn build_settings_page(s: &ModState) -> Page {
            Page::new(PAGE_SETTINGS, "Speech Player Settings", Self::build_settings_rows(s))
        }
    }

    impl MenuHandler for SpeechMenu {
        fn open(&mut self, g: &Game<'_>) -> Result<Page> {
            let s = self.state.borrow();
            let rows = Self::build_main_rows(g, &s);
            Ok(Page::new(PAGE_MAIN, "Voice Lines & Speech Player", rows))
        }

        fn event(&mut self, g: &Game<'_>, menu: &mut Menu, event: Event) -> Result<()> {
            let row_search_all = 3 + CATEGORIES.len();
            let row_settings = row_search_all + 1;

            match event {
                Event::Selected { page: PAGE_MAIN, row } => match row {
                    0 => {
                        let mut s = self.state.borrow_mut();
                        play_last_or_random(g, &mut s)?;
                        let rows = Self::build_main_rows(g, &s);
                        if let Some(p) = menu.page_mut() {
                            p.set_rows(rows);
                        }
                    }
                    1 => {
                        let mut s = self.state.borrow_mut();
                        let cat_idx = s.config.quick_category;
                        play_random_in_category(g, &mut s, cat_idx)?;
                        let rows = Self::build_main_rows(g, &s);
                        if let Some(p) = menu.page_mut() {
                            p.set_rows(rows);
                        }
                    }
                    2 => {
                        stop_player_speech(g, &self.state.borrow())?;
                    }
                    r if r >= 3 && r < row_search_all => {
                        let cat_idx = r - 3;
                        let mut s = self.state.borrow_mut();
                        let rows = Self::build_category_rows(g, &mut s, cat_idx, "");
                        let title = CATEGORIES[cat_idx].title;
                        menu.push(
                            Page::new(PAGE_CATEGORY_BASE + cat_idx as u32, title, rows)
                                .with_search(),
                        );
                    }
                    r if r == row_search_all => {
                        let mut s = self.state.borrow_mut();
                        let rows = Self::build_search_all_rows(g, &mut s, "");
                        menu.push(
                            Page::new(PAGE_SEARCH_ALL, "All Speech Lines", rows).with_search(),
                        );
                    }
                    r if r == row_settings => {
                        let s = self.state.borrow();
                        menu.push(Self::build_settings_page(&s));
                    }
                    _ => {}
                },
                Event::Selected { page, row } if page >= PAGE_CATEGORY_BASE => {
                    let cat_idx = (page - PAGE_CATEGORY_BASE) as usize;
                    match row {
                        0 => {
                            let mut s = self.state.borrow_mut();
                            play_random_in_category(g, &mut s, cat_idx)?;
                        }
                        1 => {
                            stop_player_speech(g, &self.state.borrow())?;
                        }
                        _ => {
                            let entry_idx = row - 2;
                            let mut s = self.state.borrow_mut();
                            if let Some(&entry) = s.active_cat_entries.get(entry_idx) {
                                let _ = play_entry(g, &mut s, entry)?;
                            }
                        }
                    }
                }
                Event::Selected {
                    page: PAGE_SEARCH_ALL,
                    row,
                } => {
                    let mut s = self.state.borrow_mut();
                    if let Some(&entry) = s.active_search_entries.get(row) {
                        let _ = play_entry(g, &mut s, entry)?;
                    }
                }
                Event::Selected {
                    page: PAGE_SETTINGS,
                    row,
                } => {
                    let mut s = self.state.borrow_mut();
                    let changed = match row {
                        0 => {
                            s.config.quick_category =
                                (s.config.quick_category + 1) % CATEGORIES.len();
                            true
                        }
                        1 => {
                            let next =
                                (s.config.speech_style.index() + 1) % SpeechStyle::ALL.len();
                            s.config.speech_style = SpeechStyle::from_index(next);
                            true
                        }
                        2 => {
                            let count = if s.saved_custom_voice.is_some() { 4 } else { 3 };
                            let next = (s.config.voice_override.preset_index() + 1) % count;
                            let custom = s.saved_custom_voice.clone();
                            s.config.voice_override =
                                VoiceOverride::from_preset_index(next, custom.as_deref());
                            true
                        }
                        5 => {
                            let next = if s.config.pain_intensity >= 100 {
                                10
                            } else {
                                ((s.config.pain_intensity / 10) + 1) * 10
                            };
                            s.config.pain_intensity = next.clamp(10, 100);
                            true
                        }
                        _ => false,
                    };
                    if changed {
                        s.config.save(g);
                        let rows = Self::build_settings_rows(&s);
                        if let Some(p) = menu.page_mut() {
                            p.set_rows(rows);
                        }
                    }
                }
                Event::Search { page, text } if page >= PAGE_CATEGORY_BASE => {
                    let cat_idx = (page - PAGE_CATEGORY_BASE) as usize;
                    let mut s = self.state.borrow_mut();
                    let rows = Self::build_category_rows(g, &mut s, cat_idx, &text);
                    if let Some(p) = menu.page_mut() {
                        p.set_rows(rows);
                    }
                }
                Event::Search {
                    page: PAGE_SEARCH_ALL,
                    text,
                } => {
                    let mut s = self.state.borrow_mut();
                    let rows = Self::build_search_all_rows(g, &mut s, &text);
                    if let Some(p) = menu.page_mut() {
                        p.set_rows(rows);
                    }
                }
                Event::Toggled {
                    page: PAGE_SETTINGS,
                    row,
                    on,
                } => {
                    let mut s = self.state.borrow_mut();
                    match row {
                        3 => s.config.allow_repeat = on,
                        4 => s.config.only_supported = on,
                        6 => s.config.notifications = on,
                        _ => {}
                    }
                    s.config.save(g);
                }
                _ => {}
            }
            Ok(())
        }
    }
}

#[cfg(not(test))]
viper::register!(runtime::register);
