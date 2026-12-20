//! The texts file (`data/text/texts.csv`): every kind of fault has its "what" and "why", every exercise file its
//! name and goal, each key appears once, and no text claims exam success or national law. The game's menu has
//! its texts, none of which lets a wrapped line split "D-pad", the modes' description (`data/modes/modes.csv`) has
//! texts for each mode and a mode for every exercise file, and no vehicle file's name, which the menu shows, makes
//! such a claim either. The settings' description (`data/settings/settings.csv`) has its provenance, its columns and
//! kinds, and a text for every page, value and message, and for every setting but the controls page's bindings, whose
//! page shows the controls (`data/settings/controls.csv`), each with its text; a speed in a text is written
//! `{kmh:N}`.

mod common;

use sim_core::road_network::{Control, Turn};
use sim_core::route::Instruction;
use sim_core::{Exercise, FaultKind, TrafficChoice, VehicleParams, traffic_of};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const TEXTS: &str = include_str!("../../../data/text/texts.csv");
/// The modes the game's menu offers, in its order.
const MODES: &str = include_str!("../../../data/modes/modes.csv");
/// Practice only: what no text and no vehicle's name may say, since the game does not help to pass an exam, save
/// lessons or count toward a licence.
const CLAIMS: [&str; 5] = ["exam", "licence", "license", "lesson", "driving test"];
/// The texts of the game's menu, by the keys `game/main.gd` uses.
const MENU_KEYS: [&str; 20] = [
    "menu.title",
    "menu.start",
    "menu.settings",
    "menu.quit",
    "menu.back",
    "menu.keys",
    "menu.mode.heading",
    "menu.mode.practice",
    "menu.mode.in_traffic",
    "menu.vehicle.heading",
    "menu.vehicle.numbers",
    "menu.vehicle.drive.front",
    "menu.vehicle.drive.rear",
    "menu.vehicle.drive.all",
    "menu.vehicle.drive.mixed",
    "menu.vehicle.none",
    "menu.pause.heading",
    "menu.pause.resume",
    "menu.pause.restart",
    "menu.pause.main",
];

/// The rows of a CSV file: fields separated by commas, quoted fields may hold commas and doubled quotes.
fn rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .map(|line| {
            let mut fields = vec![String::new()];
            let mut quoted = false;
            let mut chars = line.chars().peekable();
            while let Some(c) = chars.next() {
                match (c, quoted) {
                    ('"', true) if chars.peek() == Some(&'"') => {
                        chars.next();
                        fields.last_mut().unwrap().push('"');
                    }
                    ('"', _) => quoted = !quoted,
                    (',', false) => fields.push(String::new()),
                    _ => fields.last_mut().unwrap().push(c),
                }
            }
            fields
        })
        .collect()
}

/// The texts file's shape, as the game reads it (`game/texts.gd`): the header is "key", "en" and any further
/// languages, each named once; every row has a field for each; English is never empty, since the game falls back to
/// it cell by cell; each key appears once; and every language has its own name, language.name in its column. The
/// English texts by key.
fn check_shape(text: &str) -> BTreeMap<String, String> {
    let rows = rows(text);
    let header = &rows[0];
    assert_eq!(
        header[..2],
        ["key", "en"],
        "the header starts with key and en"
    );
    let mut languages = BTreeSet::new();
    for language in &header[1..] {
        assert!(
            !language.is_empty() && languages.insert(language),
            "the header names each language once: {header:?}"
        );
    }
    let mut texts = BTreeMap::new();
    for row in &rows[1..] {
        assert_eq!(
            row.len(),
            header.len(),
            "row {row:?} has {} fields, the header {}",
            row.len(),
            header.len()
        );
        assert!(!row[1].is_empty(), "{} has no text", row[0]);
        for text in &row[1..] {
            assert!(
                !forbidden_claim(text),
                "forbidden claim in {}: {text}",
                row[0]
            );
        }
        assert!(
            texts.insert(row[0].clone(), row[1].clone()).is_none(),
            "{} appears twice",
            row[0]
        );
    }
    let names = rows
        .iter()
        .find(|row| row[0] == "language.name")
        .expect("a language.name row");
    for (language, name) in header[1..].iter().zip(&names[1..]) {
        assert!(
            !name.is_empty(),
            "the language {language} has no language.name"
        );
    }
    texts
}

/// T-2150, external review round 1, F3: a second language is one more column, with its own name in language.name;
/// the shipped file with such a column added passes the same shape check.
#[test]
fn finding_f3_a_second_language_passes_the_shape_check() {
    let copy: Vec<String> = TEXTS
        .lines()
        .enumerate()
        .map(|(i, line)| match i {
            0 => format!("{line},de"),
            _ if line.starts_with("language.name,") => format!("{line},Deutsch"),
            _ if line.starts_with("menu.settings,") => format!("{line},Einstellungen"),
            _ => format!("{line},"),
        })
        .collect();
    let texts = check_shape(&copy.join("\n"));
    assert_eq!(texts["language.name"], "English");
}

#[test]
fn every_fault_kind_and_exercise_has_its_texts_once() {
    let texts = check_shape(TEXTS);
    for kind in FaultKind::ALL {
        for part in ["what", "why"] {
            let key = format!("fault.{}.{part}", kind.key());
            assert!(texts.contains_key(&key), "no text for {key}");
        }
    }
    for (_, file) in common::EXERCISES {
        let key = Exercise::from_toml(file).unwrap().key;
        for part in ["name", "goal"] {
            assert!(
                texts.contains_key(&format!("exercise.{key}.{part}")),
                "no {part} for exercise {key}"
            );
        }
    }
    // Every instruction a route can give, and the note for leaving the route.
    let mut keys = vec!["route.off".to_string()];
    for turn in [Turn::Left, Turn::Right, Turn::Straight] {
        for control in [
            Control::Signal(0),
            Control::Stop,
            Control::GiveWay,
            Control::Priority,
            Control::Uncontrolled,
        ] {
            for bend in [false, true] {
                let junction = Instruction::Junction {
                    turn,
                    control,
                    bend,
                    distance_m: 0.0,
                };
                keys.push(junction.key());
            }
        }
    }
    keys.push(Instruction::End { distance_m: 0.0 }.key());
    for key in keys {
        assert!(texts.contains_key(&key), "no text for {key}");
    }
}

/// Rule 11: flag exam promises and wording that could present practice rules as law for review.
fn forbidden_claim(text: &str) -> bool {
    let lower = text.to_lowercase();
    CLAIMS.iter().any(|claim| lower.contains(claim))
        || lower
            .split(|c: char| !c.is_alphabetic())
            .any(|word| matches!(word, "law" | "laws" | "official" | "national"))
}

#[test]
fn the_claims_check_catches_promises_and_national_law() {
    for claim in [
        "Pass your driving test.",
        "These rules are national law.",
        "Official traffic rules",
    ] {
        assert!(forbidden_claim(claim), "missed {claim}");
    }
}

/// The texts by key (the test above holds the file's shape).
fn texts() -> BTreeMap<String, String> {
    rows(TEXTS)[1..]
        .iter()
        .map(|row| (row[0].clone(), row.get(1).cloned().unwrap_or_default()))
        .collect()
}

#[test]
fn the_contact_speeds_text_has_both_places() {
    let texts = texts();
    let line = texts
        .get("drive.contact_speeds")
        .expect("drive.contact_speeds");
    let mut places: Vec<_> = line
        .split('{')
        .skip(1)
        .map(|rest| rest.split_once('}').unwrap().0)
        .collect();
    places.sort_unstable();
    assert_eq!(places, ["mine", "other"]);
    assert!(!line.contains("{kmh:") && !line.contains('%'), "{line}");
}

/// T-2149: every text the menu shows has its key, with the places the game fills in; the modes' description has its
/// columns (found by their names, as the game finds them), today's three modes first, and texts for each mode; every
/// exercise file is in exactly one mode, which starts in one of its own exercises and has the road network that an
/// exercise with other drivers needs.
#[test]
fn the_menu_and_the_modes_have_their_texts() {
    let texts = texts();
    for key in MENU_KEYS {
        assert!(texts.contains_key(key), "no text for {key}");
    }
    for key in ["drive.rules", "drive.practice_rules"] {
        assert_eq!(texts[key].matches("%s").count(), 1, "{key}: rules preset");
    }
    for place in ["{mass}", "{wheelbase}", "{power}", "{drive}"] {
        assert!(
            texts["menu.vehicle.numbers"].contains(place),
            "menu.vehicle.numbers has no {place}"
        );
    }
    assert!(
        texts["menu.mode.in_traffic"].contains("{title}"),
        "menu.mode.in_traffic has no {{title}}"
    );
    // A wrapped line may break after a hyphen-minus: the menu's line of keys showed "Gamepad: D-" at the end of one
    // line and "pad" on the next. The texts write the word with the non-breaking hyphen U+2011.
    for (key, text) in &texts {
        assert!(
            !text.to_lowercase().contains("d-pad"),
            "{key} writes D-pad with a hyphen a wrapped line may break at; use U+2011: {text}"
        );
    }

    let rows = rows(MODES);
    let header = &rows[0];
    let [key, title, description, exercises, first, world] =
        ["key", "title", "description", "exercises", "first", "world"].map(|name| {
            header
                .iter()
                .position(|column| column == name)
                .unwrap_or_else(|| panic!("modes.csv has no column {name}"))
        });
    let modes = &rows[1..];
    for mode in modes {
        assert_eq!(
            mode.len(),
            header.len(),
            "the mode {mode:?} is not as long as the header"
        );
    }
    let keys: Vec<&str> = modes.iter().map(|mode| mode[key].as_str()).collect();
    assert_eq!(keys[..3], ["training_ground", "district", "district_route"]);
    for (at, mode) in keys.iter().enumerate() {
        assert!(!keys[..at].contains(mode), "the mode {mode} appears twice");
    }
    for mode in modes {
        for text_key in [&mode[title], &mode[description]] {
            assert!(
                texts.contains_key(text_key),
                "the mode {} names {text_key}, which has no text",
                mode[key]
            );
        }
    }

    // Every exercise file is in exactly one mode, found by listing the folder, so a new file is held to it too.
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let mut files = BTreeMap::new();
    for entry in std::fs::read_dir(data.join("exercises")).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() && path.extension().is_some_and(|ext| ext == "toml") {
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            files.insert(name, std::fs::read_to_string(&path).unwrap());
        }
    }
    let mut mode_of = BTreeMap::new();
    for mode in modes {
        let list: Vec<&str> = mode[exercises].split_whitespace().collect();
        assert!(
            list.contains(&mode[first].as_str()),
            "the mode {} starts in {}, which it does not list",
            mode[key],
            mode[first]
        );
        if !mode[world].is_empty() {
            let file = data.join(format!("worlds/{}.toml", mode[world]));
            assert!(
                file.is_file(),
                "the mode {} names the world {}, which has no file",
                mode[key],
                mode[world]
            );
        }
        for exercise in list {
            let text = files.get(exercise).unwrap_or_else(|| {
                panic!(
                    "the mode {} lists {exercise}, which has no file in data/exercises",
                    mode[key]
                )
            });
            if let Some(other) = mode_of.insert(exercise, &mode[key]) {
                panic!(
                    "the exercise {exercise} is in the modes {other} and {}",
                    mode[key]
                );
            }
            let traffic = traffic_of(text).unwrap_or_else(|e| panic!("{exercise}: {e}"));
            assert!(
                traffic == TrafficChoice::None || !mode[world].is_empty(),
                "the exercise {exercise} has other drivers, and its mode {} no road network",
                mode[key]
            );
        }
    }
    for exercise in files.keys() {
        assert!(
            mode_of.contains_key(exercise.as_str()),
            "no mode lists the exercise {exercise}"
        );
    }
    // The training ground's number keys stay as they were: 0 free driving, 1 to 6 the exercises.
    assert_eq!(
        modes[0][exercises],
        "free bay_forwards bay_reverse parallel slalom emergency_stop stop_line"
    );
}

/// T-2149: the menu's vehicle step shows each vehicle file's name, which is not in the texts file: every file in
/// `data/vehicles/` parses as the simulation parses it, and its name is not empty and makes no claim.
#[test]
fn every_vehicle_file_parses_and_names_no_claim() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/vehicles");
    let mut read = 0;
    for entry in std::fs::read_dir(&folder).unwrap() {
        let path = entry.unwrap().path();
        if !path.is_file() || path.extension().is_none_or(|ext| ext != "toml") {
            continue;
        }
        let params = VehicleParams::from_toml(&std::fs::read_to_string(&path).unwrap())
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(
            !params.name.trim().is_empty(),
            "{}: no name",
            path.display()
        );
        let lower = params.name.to_lowercase();
        for claim in CLAIMS {
            assert!(
                !lower.contains(claim),
                "{}: the name mentions {claim:?}",
                path.display()
            );
        }
        read += 1;
    }
    assert!(read >= 1, "no vehicle file in data/vehicles");
}

/// The texts every settings screen shows, whatever its rows (game/settings_menu.gd), and the store's messages
/// (game/settings.gd), each with the place the game fills in.
const SETTINGS_TEXTS: [(&str, &str); 15] = [
    ("settings.keys", ""),
    ("settings.defaults", ""),
    ("settings.defaults.what", ""),
    ("settings.switch.on", ""),
    ("settings.switch.off", ""),
    ("settings.volume.value", "{value}"),
    ("settings.sound.note", ""),
    ("settings.message.damaged", "{error}"),
    ("settings.message.empty", ""),
    ("settings.message.damaged_page", "{page}"),
    ("settings.message.not_backed_up", "{error}"),
    ("settings.message.newer", ""),
    ("settings.message.unsaved", "{error}"),
    ("settings.message.unreadable", "{error}"),
    ("language.name", ""),
];

/// The comment at the head of the data file `name` gives the provenance rule 8 asks of it: its source, its licence, its
/// date and its values' grade. The game's reader skips the comment's lines, and a double quote could open a quoted
/// field in one.
fn check_comment(name: &str, file: &str) {
    assert!(!file.contains('"'), "{name} holds a double quote");
    let comment: Vec<&str> = file
        .lines()
        .take_while(|line| line.starts_with('#'))
        .map(|line| line.trim_start_matches('#').trim())
        .collect();
    for label in ["Source:", "Licence:", "Date:"] {
        assert!(
            comment.iter().any(|line| line.starts_with(label)),
            "{name}'s comment has no {label}"
        );
    }
    assert!(
        comment
            .iter()
            .any(|line| line.starts_with("Grade:") || line.starts_with("Grades:")),
        "{name}'s comment has no Grade:"
    );
    let date = comment
        .iter()
        .find_map(|line| line.strip_prefix("Date:"))
        .unwrap()
        .trim();
    assert!(
        date.len() == 10
            && date.char_indices().all(|(at, c)| match at {
                4 | 7 => c == '-',
                _ => c.is_ascii_digit(),
            }),
        "{name}'s date is not written YYYY-MM-DD: {date}"
    );
}

/// T-2150: the settings' description (`data/settings/settings.csv`), read when the test runs, so that a missing file
/// fails this test and not the file's others. Its comment gives the provenance rule 8 asks of a data file; its rows
/// have the columns the game finds by name, the pages in their order and kinds the game knows, with defaults and
/// preset values among their values; every page, value and message has its text, and so has every setting but the
/// controls page's bindings, whose page shows the controls with texts of their own; and no text but the units' own
/// names writes a unit of speed, which a text writes as `{kmh:N}` for the game to show in the player's unit.
#[test]
fn the_settings_and_their_texts() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/settings/settings.csv");
    let description =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    check_comment("settings.csv", &description);

    let rows: Vec<Vec<&str>> = description
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| line.split(',').map(str::trim).collect())
        .collect();
    let header = &rows[0];
    let [page, key, kind, default, values, low, medium, high] = [
        "page", "key", "kind", "default", "values", "low", "medium", "high",
    ]
    .map(|name| {
        header
            .iter()
            .position(|column| *column == name)
            .unwrap_or_else(|| panic!("settings.csv has no column {name}"))
    });
    let settings = &rows[1..];
    let mut pages: Vec<&str> = Vec::new();
    let mut names = BTreeSet::new();
    for row in settings {
        assert_eq!(
            row.len(),
            header.len(),
            "the row {row:?} is not as long as the header"
        );
        if pages.last() != Some(&row[page]) {
            assert!(
                !pages.contains(&row[page]),
                "the page {} is split",
                row[page]
            );
            pages.push(row[page]);
        }
        assert!(
            names.insert((row[page], row[key])),
            "{}.{} appears twice",
            row[page],
            row[key]
        );
        // The screens' own rows on every page.
        assert!(
            !["defaults", "back"].contains(&row[key]),
            "{}.{} has a name the screens give their own rows",
            row[page],
            row[key]
        );
    }
    assert_eq!(pages, ["game", "graphics", "sound", "controls"]);

    let texts = texts();
    let has = |text_key: &str| {
        assert!(texts.contains_key(text_key), "no text for {text_key}");
    };
    for (text_key, place) in SETTINGS_TEXTS {
        has(text_key);
        assert!(texts[text_key].contains(place), "{text_key} has no {place}");
    }
    for name in &pages {
        has(&format!("settings.{name}"));
        has(&format!("settings.{name}.what"));
    }
    for name in &pages {
        let page_rows: Vec<&Vec<&str>> = settings.iter().filter(|row| row[page] == *name).collect();
        let preset_rows: Vec<&&Vec<&str>> = page_rows
            .iter()
            .filter(|row| row[kind] == "preset")
            .collect();
        assert!(preset_rows.len() <= 1, "the page {name} has two presets");
        for row in &page_rows {
            let setting = format!("settings.{name}.{}", row[key]);
            if row[kind] != "bindings" {
                has(&setting);
                has(&format!("{setting}.what"));
            }
            let choices: Vec<&str> = row[values].split_whitespace().collect();
            let set: Vec<&str> = [low, medium, high]
                .into_iter()
                .map(|column| row[column])
                .filter(|value| !value.is_empty())
                .collect();
            assert!(
                set.is_empty() || set.len() == 3,
                "{setting} has a value for some presets and not for all"
            );
            assert!(
                set.is_empty() || preset_rows.len() == 1,
                "{setting} has preset values on a page with no preset"
            );
            match row[kind] {
                "choice" => {
                    for value in set.iter().chain([&row[default]]) {
                        assert!(
                            choices.contains(value),
                            "{setting}: {value} is not one of {choices:?}"
                        );
                    }
                    for value in &choices {
                        has(&format!("{setting}.{value}"));
                    }
                }
                "switch" => {
                    for value in set.iter().chain([&row[default]]) {
                        assert!(
                            ["on", "off"].contains(value),
                            "{setting}: a switch reads on or off, not {value}"
                        );
                    }
                }
                "volume" => {
                    let level: u32 = row[default]
                        .parse()
                        .unwrap_or_else(|e| panic!("{setting}: {e}"));
                    assert!(
                        level <= 100 && level.is_multiple_of(10),
                        "{setting}: a volume is 0 to 100 in steps of 10, not {level}"
                    );
                }
                "preset" => {
                    assert_eq!(choices, ["low", "medium", "high"], "{setting}'s presets");
                    for value in choices.iter().chain(["custom"].iter()) {
                        has(&format!("{setting}.{value}"));
                    }
                    // The game opens on the preset its default names: the rows it sets hold that preset's values.
                    let named = [low, medium, high][choices
                        .iter()
                        .position(|value| *value == row[default])
                        .unwrap_or_else(|| panic!("{setting}: no preset {}", row[default]))];
                    let mut columns = Vec::new();
                    for column in [low, medium, high] {
                        let values: Vec<&str> = page_rows
                            .iter()
                            .filter(|other| !other[column].is_empty())
                            .map(|other| other[column])
                            .collect();
                        assert!(
                            !columns.contains(&values),
                            "{setting}: two presets set the same values"
                        );
                        columns.push(values);
                    }
                    for other in page_rows.iter().filter(|other| !other[named].is_empty()) {
                        assert_eq!(
                            other[default], other[named],
                            "{name}.{}'s default is not the {} preset's value",
                            other[key], row[default]
                        );
                    }
                }
                "language" => assert_eq!(row[default], "en", "{setting}'s default"),
                "bindings" => assert_eq!(row[default], "", "{setting}'s default"),
                other => panic!("{setting} has the kind {other}, which the game does not know"),
            }
        }
    }

    // A speed in a text is written {kmh:N}, N whole km/h, which the game shows in the unit the player chose; no
    // other text writes a unit of speed.
    for (text_key, text) in &texts {
        if ["settings.game.units.kmh", "settings.game.units.mph"].contains(&text_key.as_str()) {
            continue;
        }
        let lower = text.to_lowercase();
        assert!(
            !lower.contains("km/h")
                && !lower
                    .split(|c: char| !c.is_alphanumeric())
                    .any(|word| word == "mph"),
            "{text_key} writes a unit of speed; write {{kmh:N}}: {text}"
        );
        let mut rest = text.as_str();
        while let Some(at) = rest.find("{kmh:") {
            let after = &rest[at + "{kmh:".len()..];
            let end = after
                .find('}')
                .unwrap_or_else(|| panic!("{text_key}: a {{kmh: with no }}: {text}"));
            assert!(
                after[..end].parse::<u32>().is_ok(),
                "{text_key}: {{kmh:{}}} is not a whole number of km/h",
                &after[..end]
            );
            rest = &after[end..];
        }
    }
}

/// The gamepad's inputs by the names `controls.csv` uses, as `game/controls.gd` names them (part B of
/// `game/tests/controls.gd` holds its names to the engine's own range): the buttons, and the axes, each of which counts
/// both ways, + and -.
const PAD_BUTTONS: [&str; 26] = [
    "a",
    "b",
    "x",
    "y",
    "back",
    "guide",
    "start",
    "left_stick",
    "right_stick",
    "left_shoulder",
    "right_shoulder",
    "dpad_up",
    "dpad_down",
    "dpad_left",
    "dpad_right",
    "misc1",
    "paddle1",
    "paddle2",
    "paddle3",
    "paddle4",
    "touchpad",
    "misc2",
    "misc3",
    "misc4",
    "misc5",
    "misc6",
];
const PAD_AXES: [&str; 6] = [
    "left_x",
    "left_y",
    "right_x",
    "right_y",
    "trigger_left",
    "trigger_right",
];
/// The commands a player gives while the fault list is open (the declaration's `in_list`), by name: a command added to
/// the open list is added here too.
const LIST_COMMANDS: [&str; 6] = [
    "back",
    "fault_list",
    "play_replay",
    "reset",
    "save_replay",
    "take_over",
];
/// The engine's actions that move and choose in the open fault list (`LIST_MOVES` in `game/controls.gd`): the page says
/// what each does there when it refuses one's input to a command above.
const LIST_MOVES: [&str; 10] = [
    "ui_up",
    "ui_down",
    "ui_left",
    "ui_right",
    "ui_page_up",
    "ui_page_down",
    "ui_home",
    "ui_end",
    "ui_accept",
    "ui_select",
];
/// The Controls page's own texts (`game/controls_menu.gd`), each with the places the game fills in, in their order by
/// name.
const CONTROLS_TEXTS: [(&str, &[&str]); 10] = [
    ("settings.controls.keys", &[]),
    ("settings.controls.defaults.what", &[]),
    ("settings.controls.none", &[]),
    ("settings.controls.press", &[]),
    ("settings.controls.listening", &["action"]),
    ("settings.controls.listening_axis", &["action"]),
    ("settings.controls.held", &["action", "input"]),
    ("settings.controls.held_pair", &["action", "input", "pair"]),
    ("settings.controls.held_list", &["action", "input"]),
    ("settings.controls.unknown", &[]),
];

/// T-2231: the controls' declaration (`data/settings/controls.csv`), read when the test runs, as the settings' is. Its
/// comment gives the provenance rule 8 asks of a data file; its rows have the columns the game finds by name, each
/// action once, the groups in their order and none split, and kinds, pairs, gamepad inputs and reasons the game knows;
/// no two controls of the drive share a default input, and no command of the open fault list a button of the menu's;
/// and every control, group, reason, gamepad input and move in the list has its text, and the page the texts it shows.
#[test]
fn the_controls_and_their_texts() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/settings/controls.csv");
    let declaration =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    check_comment("controls.csv", &declaration);
    let rows: Vec<Vec<&str>> = declaration
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| line.split(',').map(str::trim).collect())
        .collect();
    let header = &rows[0];
    let [action, group, kind, keys, pad, pair, fixed, in_list] = [
        "action", "group", "kind", "keys", "pad", "pair", "fixed", "in_list",
    ]
    .map(|name| {
        header
            .iter()
            .position(|column| *column == name)
            .unwrap_or_else(|| panic!("controls.csv has no column {name}"))
    });
    let mut controls: BTreeMap<&str, &Vec<&str>> = BTreeMap::new();
    let mut groups: Vec<&str> = Vec::new();
    for row in &rows[1..] {
        assert_eq!(
            row.len(),
            header.len(),
            "the row {row:?} is not as long as the header"
        );
        let name = row[action];
        assert!(
            !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
            "the action {name:?} is not written in a to z and _"
        );
        assert!(
            controls.insert(name, row).is_none(),
            "the action {name} appears twice"
        );
        if groups.last() != Some(&row[group]) {
            assert!(
                !groups.contains(&row[group]),
                "the group {} is split",
                row[group]
            );
            groups.push(row[group]);
        }
    }
    assert_eq!(
        groups,
        ["driving", "gears", "lights", "looks", "drive", "menu"]
    );

    let texts = texts();
    let has = |text_key: &str| {
        assert!(texts.contains_key(text_key), "no text for {text_key}");
    };
    // The default inputs of the drive's controls; the engine's own actions, the menu's, act while the drive does not.
    let mut held: BTreeMap<String, &str> = BTreeMap::new();
    for (name, row) in &controls {
        assert!(
            ["axis", "button"].contains(&row[kind]),
            "{name} has the kind {}, which the game does not know",
            row[kind]
        );
        assert!(
            ["", "back", "menu", "number"].contains(&row[fixed]),
            "{name} is fixed by {}, which the game does not know",
            row[fixed]
        );
        let own_keys: Vec<&str> = row[keys].split(';').filter(|key| !key.is_empty()).collect();
        if name.starts_with("ui_") {
            assert!(
                row[fixed] == "menu" && own_keys.is_empty(),
                "{name} is the engine's own: it is fixed, and its keys are the engine's"
            );
        } else {
            assert!(
                row[fixed].is_empty() || !own_keys.is_empty(),
                "{name} is fixed and has no key"
            );
            let mut inputs: Vec<String> = own_keys
                .iter()
                .map(|key| format!("the key {key}"))
                .collect();
            if !row[pad].is_empty() {
                inputs.push(format!("the gamepad's {}", row[pad]));
            }
            for input in inputs {
                if let Some(other) = held.insert(input.clone(), name) {
                    panic!("{input} is the default of {other} and of {name}");
                }
            }
        }
        match row[pad].strip_suffix(['+', '-']) {
            Some(axis) => assert!(
                PAD_AXES.contains(&axis) && row[kind] == "axis",
                "{name}, of the kind {}, has the gamepad's {}",
                row[kind],
                row[pad]
            ),
            None => assert!(
                row[pad].is_empty() || PAD_BUTTONS.contains(&row[pad]),
                "{name} has the gamepad's {}, which the game does not know",
                row[pad]
            ),
        }
        if !row[pair].is_empty() {
            let other = controls
                .get(row[pair])
                .unwrap_or_else(|| panic!("{name}'s pair {} is no action", row[pair]));
            assert!(
                row[kind] == "axis" && other[kind] == "axis" && other[pair] == *name,
                "{name} and {} are not a pair of axis actions both ways",
                row[pair]
            );
            let [(axis, way), (other_axis, other_way)] =
                [row[pad], other[pad]].map(|input| input.split_at(input.len() - 1));
            assert!(
                axis == other_axis && way != other_way,
                "{name} and {} are not the two ways of one axis: {} and {}",
                row[pair],
                row[pad],
                other[pad]
            );
        }
        assert!(
            row[in_list].is_empty() || (row[in_list] == "yes" && row[kind] == "button"),
            "{name}, of the kind {}, has in_list {}",
            row[kind],
            row[in_list]
        );
        has(&format!("control.{name}"));
        if !row[fixed].is_empty() {
            has(&format!("control.fixed.{}", row[fixed]));
        }
    }
    let commands: Vec<&str> = controls
        .iter()
        .filter(|(_, row)| row[in_list] == "yes")
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(commands, LIST_COMMANDS);
    for (name, row) in &controls {
        assert!(
            !name.starts_with("ui_")
                || commands
                    .iter()
                    .all(|command| controls[command][pad] != row[pad]),
            "a command of the open fault list has the menu's {}",
            row[pad]
        );
    }

    for name in &groups {
        has(&format!("control.group.{name}"));
    }
    for name in PAD_BUTTONS {
        has(&format!("control.button.{name}"));
    }
    for name in PAD_AXES {
        has(&format!("control.axis.{name}.plus"));
        has(&format!("control.axis.{name}.minus"));
    }
    for name in LIST_MOVES {
        has(&format!("control.list.{name}"));
    }
    for (text_key, places) in CONTROLS_TEXTS {
        has(text_key);
        let found: BTreeSet<&str> = texts[text_key]
            .split('{')
            .skip(1)
            .map(|rest| rest.split('}').next().unwrap())
            .collect();
        assert_eq!(
            found.into_iter().collect::<Vec<_>>(),
            places,
            "the places the game fills in {text_key}"
        );
    }
}
