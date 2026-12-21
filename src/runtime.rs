// Laser Bridges & Doors: the pure beam model.
//
// This file is both the standalone Cargo library and the injected
// `crate::game::laserbridges` module; it must not name any game type.
//
// The behaviour is `ISourceBlock.generateBridge` (Laser Bridges & Doors 6.3,
// MIT): a powered source walks a line of cells away from itself and turns each
// one into its laser block until something solid stops it; unpowered, the same
// walk clears the laser blocks it finds. `length` and the step geometry are
// upstream's, including its truncated `(max_length / 15) * power` length and
// its exclusive bound (`i < length`).

/// `LaserBridgesConfig.max_length`, upstream's shipped default.
pub const MAX_LENGTH: i32 = 15;
/// A redstone signal is 0 to 15.
pub const FULL_POWER: u8 = 15;

/// `BlockStateProperties.ATTACH_FACE`: where the source is mounted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Floor,
    Wall,
    Ceiling,
}

impl Face {
    /// The state value, as the content file and the blockstate spell it.
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "floor" => Face::Floor,
            "wall" => Face::Wall,
            "ceiling" => Face::Ceiling,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Face::Floor => "floor",
            Face::Wall => "wall",
            Face::Ceiling => "ceiling",
        }
    }
}

/// `BlockStateProperties.HORIZONTAL_FACING`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    North,
    South,
    East,
    West,
}

impl Facing {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "north" => Facing::North,
            "south" => Facing::South,
            "east" => Facing::East,
            "west" => Facing::West,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Facing::North => "north",
            Facing::South => "south",
            Facing::East => "east",
            Facing::West => "west",
        }
    }

    /// The horizontal unit vector, minecraft's axes: east `+x`, south `+z`.
    pub fn vector(self) -> [i32; 3] {
        match self {
            Facing::North => [0, 0, -1],
            Facing::South => [0, 0, 1],
            Facing::East => [1, 0, 0],
            Facing::West => [-1, 0, 0],
        }
    }
}

/// A block's `face`, `facing` and `color`: what decides the beam's line and
/// which laser block it writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Beam {
    pub face: Face,
    pub facing: Facing,
    /// `ISourceBlock.COLOR`: a dye id, 0 to 15.
    pub colour: u8,
}

impl Beam {
    /// `generateBridge`'s offset for step `i`, from the source cell: a floor
    /// source goes up, a ceiling source down, a wall source along `facing`.
    pub fn offset(self, i: i32) -> [i32; 3] {
        match self.face {
            Face::Floor => [0, i, 0],
            Face::Ceiling => [0, -i, 0],
            Face::Wall => {
                let [x, y, z] = self.facing.vector();
                [x * i, y, z * i]
            }
        }
    }
}

/// `generateBridge`'s beam length: `max_length / 15 * power`, truncated.
///
/// The shipped `max_length` is 15, so the length is the signal strength; the
/// generator then places only while `i < length`, so a full signal of 15 fills
/// 14 cells and a signal of 1 fills none.
pub fn length(max_length: i32, power: u8) -> i32 {
    let min_length = max_length as f32 / FULL_POWER as f32;
    (min_length * f32::from(power)) as i32
}

/// `laserbridges:on`, the sound event a generation with a non-zero computed
/// length plays at the source.
pub const SOUND_ON: &str = "laserbridges:on";
/// `laserbridges:off`, the sound event a generation with a zero computed
/// length plays at the source.
pub const SOUND_OFF: &str = "laserbridges:off";

/// The sound `generateBridge` plays at the source for one generation: the
/// `on` event when the computed [`length`] is non-zero, the `off` event
/// otherwise (upstream plays one or the other on every generation).
pub fn bridge_sound(power: u8, max_length: i32) -> &'static str {
    if length(max_length, power) > 0 {
        SOUND_ON
    } else {
        SOUND_OFF
    }
}

/// `minecraft:block.metal.break`: the vanilla event a removed source plays
/// (`handleOnRemove`), at the source, BLOCKS source, 0.3 volume, 0.5 pitch.
pub const METAL_BREAK_SOUND: &str = "minecraft:block.metal.break";

/// The sound a cleared source makes on removal: `handleOnRemove` plays
/// [`METAL_BREAK_SOUND`] before generating with 0, so a job carrying a clear
/// plays it; anything else (a placement, an evaluation, a receiver) plays
/// nothing extra.
pub fn removal_sound(source_removed: bool) -> Option<&'static str> {
    source_removed.then_some(METAL_BREAK_SOUND)
}

/// The config file name upstream ships in `config/`.
pub const CONFIG_FILE: &str = "laserbridges.json";

/// `LaserBridgesConfig.blocks_cut_through_by_lasers`, upstream's shipped list:
/// the three airs (the walk passes through them) and the five plants a laser
/// cuts through.
pub const DEFAULT_CUT_THROUGH: [&str; 8] = [
    "minecraft:air",
    "minecraft:cave_air",
    "minecraft:void_air",
    "minecraft:short_grass",
    "minecraft:tall_grass",
    "minecraft:fern",
    "minecraft:large_fern",
    "minecraft:dead_bush",
];

/// `LaserBridgesConfig`: the two settings `config/laserbridges.json` carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    /// `max_length`: the walk bound and the length mapping's maximum.
    pub max_length: i32,
    /// `blocks_cut_through_by_lasers`: the block ids a beam passes through.
    pub cut_through: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            max_length: MAX_LENGTH,
            cut_through: DEFAULT_CUT_THROUGH
                .iter()
                .map(|id| (*id).to_owned())
                .collect(),
        }
    }
}

/// The config `laserbridges.json`'s text parses to. Each field falls back to
/// its shipped default when the text carries no usable value for it, so a
/// missing or broken file behaves exactly as the compiled constants did.
pub fn parse_config(text: &str) -> Config {
    let mut config = Config::default();
    if let Some(value) = json_int(text, "max_length") {
        config.max_length = value;
    }
    if let Some(list) = json_string_list(text, "blocks_cut_through_by_lasers") {
        config.cut_through = list;
    }
    config
}

/// The integer `key` maps to in a flat JSON object, or `None` when the key is
/// absent or its value is not a plain integer.
fn json_int(text: &str, key: &str) -> Option<i32> {
    let rest = text.split(&format!("\"{key}\"")).nth(1)?;
    let rest = rest.trim_start().strip_prefix(':')?.trim_start();
    let end = rest
        .char_indices()
        .find(|(_, c)| !(c.is_ascii_digit() || *c == '-'))
        .map_or(rest.len(), |(index, _)| index);
    let token = &rest[..end];
    if token.is_empty() || token == "-" {
        return None;
    }
    match rest[end..].chars().next() {
        None | Some(',' | '}' | ']' | ' ' | '\t' | '\n' | '\r') => token.parse().ok(),
        Some(_) => None,
    }
}

/// The string array `key` maps to in a flat JSON object, or `None` when the
/// key is absent, its value is not an array of strings, or the array never
/// closes.
fn json_string_list(text: &str, key: &str) -> Option<Vec<String>> {
    let rest = text.split(&format!("\"{key}\"")).nth(1)?;
    let rest = rest.trim_start().strip_prefix(':')?.trim_start();
    let mut chars = rest.chars().peekable();
    if chars.next()? != '[' {
        return None;
    }
    let mut items = Vec::new();
    loop {
        match chars.next()? {
            ']' => return Some(items),
            ',' | ' ' | '\t' | '\n' | '\r' => {}
            '"' => {
                let mut item = String::new();
                loop {
                    match chars.next()? {
                        '"' => break,
                        '\\' => item.push(chars.next()?),
                        c => item.push(c),
                    }
                }
                items.push(item);
            }
            _ => return None,
        }
    }
}

/// The JSON text registered as the config's default: what the game writes to
/// `config/laserbridges.json` when the file is missing.
pub fn format_config(config: &Config) -> String {
    let items = config
        .cut_through
        .iter()
        .map(|id| format!("    \"{id}\""))
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        "{{\n  \"max_length\": {},\n  \"blocks_cut_through_by_lasers\": [\n{items}\n  ]\n}}\n",
        config.max_length
    )
}

/// What the generator finds in one cell of the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    /// The laser block this beam would write, in exactly the state it wants.
    Same,
    /// Air (or cave/void air): nothing to cut, nothing to stop.
    Air,
    /// A block `blocks_cut_through_by_lasers` names: the beam cuts it.
    Cuttable,
    /// Anything else, including a laser block of another state: upstream's
    /// exact-state test fails, so the line stops before it.
    Solid,
}

/// What the generator finds in a cell holding block `name`, under the
/// configured cut-through list: an air in the list is passable air, a listed
/// block is cuttable, anything else stops the line (upstream's list test,
/// airs included).
pub fn cell_for_name(name: &str, cut_through: &[String]) -> Cell {
    if !cut_through.iter().any(|id| id == name) {
        return Cell::Solid;
    }
    match name {
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" => Cell::Air,
        _ => Cell::Cuttable,
    }
}

/// One write the generator asks for, at step `at` from the source cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Write {
    /// `Level.destroyBlock(pos, true)`: the cut block drops as a player's break
    /// would.
    Cut { at: i32 },
    /// `Level.setBlock(pos, beam, 3)`.
    Place { at: i32 },
    /// `Level.setBlock(pos, air, 3)`: this beam's block was there.
    Clear { at: i32 },
}

/// The writes `generateBridge` would make along the line, in order.
///
/// `look` answers what is in the cell at step `i` (`1..max_length`). Upstream
/// walks every step while the cell is the beam's own state or cuttable, so an
/// unpowered beam clears itself all the way to the first solid block, and a
/// shorter one clears its tail.
pub fn plan(
    _beam: Beam,
    power: u8,
    max_length: i32,
    mut look: impl FnMut(i32) -> Cell,
) -> Vec<Write> {
    let length = length(max_length, power);
    let mut writes = Vec::new();
    let mut ended = false;
    // `for (int i = 1; i < LaserBridgesConfig.max_length; i++)`.
    for at in 1..max_length {
        let cell = look(at);
        let cuttable = cell == Cell::Cuttable;
        if cell == Cell::Solid {
            break;
        }
        if cuttable && power != 0 {
            writes.push(Write::Cut { at });
        }
        if !ended && at < length {
            writes.push(Write::Place { at });
        } else {
            ended = true;
            if cell == Cell::Same {
                writes.push(Write::Clear { at });
            }
        }
    }
    writes
}

/// One side of a cell: the six directions a receiver is asked about, and the six its
/// `face`/`facing` resolve to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Down,
    Up,
    North,
    South,
    East,
    West,
}

impl Side {
    pub fn opposite(self) -> Side {
        match self {
            Side::Down => Side::Up,
            Side::Up => Side::Down,
            Side::North => Side::South,
            Side::South => Side::North,
            Side::East => Side::West,
            Side::West => Side::East,
        }
    }

    /// The unit vector, minecraft's axes: east `+x`, south `+z`, up `+y`.
    pub fn vector(self) -> [i32; 3] {
        match self {
            Side::Down => [0, -1, 0],
            Side::Up => [0, 1, 0],
            Side::North => [0, 0, -1],
            Side::South => [0, 0, 1],
            Side::East => [1, 0, 0],
            Side::West => [-1, 0, 0],
        }
    }
}

impl Facing {
    /// The [`Side`] of the same name.
    pub fn side(self) -> Side {
        match self {
            Facing::North => Side::North,
            Facing::South => Side::South,
            Facing::East => Side::East,
            Facing::West => Side::West,
        }
    }
}

/// The cell a mount looks into: `IReceiverBlock.updateState`'s `dir` — up from a
/// floor mount, down from a ceiling one, along `facing` for a wall one.
pub fn look(face: Face, facing: Facing) -> Side {
    match face {
        Face::Floor => Side::Up,
        Face::Ceiling => Side::Down,
        Face::Wall => facing.side(),
    }
}

/// What a receiver finds in the cell it looks into, as far as its rule cares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front {
    /// A laser block (`AbstractLaserBlock`), whatever its colour.
    Laser { colour: u8 },
    /// A source with its `powered` state set.
    PoweredSource { colour: u8 },
    /// Anything else, including an unpowered source.
    Other,
}

/// The `(powered, color)` a receiver should carry for what it sees: powered by a
/// laser or a powered source, carrying that block's colour; otherwise unpowered and
/// keeping the colour it already had (upstream only assigns `color` inside its match).
pub fn receiver_state(powered: bool, colour: u8, front: Front) -> (bool, u8) {
    let _ = powered;
    match front {
        Front::Laser { colour } | Front::PoweredSource { colour } => (true, colour),
        // Upstream never clears `color` when the laser leaves: it writes
        // `POWERED=false` with the colour the state already had.
        Front::Other => (false, colour),
    }
}

/// The state write a receiver needs, or `None` when it already carries that state:
/// `IReceiverBlock.updateState` writes only when `POWERED` moves.
pub fn receiver_update(powered: bool, colour: u8, front: Front) -> Option<(bool, u8)> {
    let next = receiver_state(powered, colour, front);
    (next != (powered, colour)).then_some(next)
}

/// `IReceiverBlock.handleGetSignal` and `getDirectSignal`: a powered receiver gives 15,
/// except on the face it hangs from (a normal signal) and everywhere but the face it
/// looks into (a direct one).
pub fn receiver_signal(
    powered: bool,
    face: Face,
    facing: Facing,
    asked: Side,
    direct: bool,
) -> i32 {
    if !powered {
        return 0;
    }
    if direct && asked != look(face, facing) {
        return 0;
    }
    if asked == facing.side().opposite() {
        return 0;
    }
    i32::from(FULL_POWER)
}

/// The `COLOR` id a dye item sets: `DyeItem.getDyeColor().getId()`, white
/// (`minecraft:white_dye`) 0 through black 15.
pub fn dye_colour(item_id: &str) -> Option<u8> {
    Some(match item_id {
        "minecraft:white_dye" => 0,
        "minecraft:orange_dye" => 1,
        "minecraft:magenta_dye" => 2,
        "minecraft:light_blue_dye" => 3,
        "minecraft:yellow_dye" => 4,
        "minecraft:lime_dye" => 5,
        "minecraft:pink_dye" => 6,
        "minecraft:gray_dye" => 7,
        "minecraft:light_gray_dye" => 8,
        "minecraft:cyan_dye" => 9,
        "minecraft:purple_dye" => 10,
        "minecraft:blue_dye" => 11,
        "minecraft:brown_dye" => 12,
        "minecraft:green_dye" => 13,
        "minecraft:red_dye" => 14,
        "minecraft:black_dye" => 15,
        _ => return None,
    })
}

/// Which hand a dye click takes its dye from: upstream tries the main hand
/// first and the off hand second, so a main-hand dye wins over an off-hand
/// one when both are held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DyeHand {
    Main,
    Off,
}

/// The hand whose dye a click on a source or receiver uses, given both
/// hands' held item ids (`""` for an empty hand): the main hand's dye if it
/// holds one, else the off hand's, else `None` (the click does not dye).
pub fn dye_hand(main_item: &str, off_item: &str) -> Option<DyeHand> {
    if dye_colour(main_item).is_some() {
        Some(DyeHand::Main)
    } else if dye_colour(off_item).is_some() {
        Some(DyeHand::Off)
    } else {
        None
    }
}

/// `DyeColor.byId(colour).getTextureDiffuseColor()` as opaque ARGB: upstream's
/// block tint for every block carrying a `color` state.
pub fn dye_tint_argb(colour: u8) -> u32 {
    /// `DyeColor.getTextureDiffuseColor` by id, white to black, opaque.
    const TEXTURE_DIFFUSE: [u32; 16] = [
        0xFFF9FFFE, 0xFFF9801D, 0xFFC74EBD, 0xFF3AB3DA, 0xFFFED83D, 0xFF80C71F, 0xFFF38BAA,
        0xFF474F52, 0xFF9D9D97, 0xFF169C9C, 0xFF8932B8, 0xFF3C44AA, 0xFF835432, 0xFF5E7C16,
        0xFFB02E26, 0xFF1D1D21,
    ];
    TEXTURE_DIFFUSE
        .get(usize::from(colour))
        .copied()
        .unwrap_or(TEXTURE_DIFFUSE[0])
}

/// One property of a serialized block state (`laserbridges:x[face=wall,powered=true]`).
///
/// A block part's signal moment is handed a `BlockState` and a level, but no metadata
/// service, so the state's own `level.state_string(..)` is the only way to read
/// `powered`/`face`/`facing` there. Pure, so the parse is tested without a game.
pub fn state_property<'a>(state: &'a str, name: &str) -> Option<&'a str> {
    let (_, properties) = state.split_once('[')?;
    let properties = properties.strip_suffix(']')?;
    properties.split(',').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        (key == name).then_some(value)
    })
}

/// The face a player clicked to place a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clicked {
    Up,
    Down,
    North,
    South,
    East,
    West,
}

/// `AbstractSourceBlock.getStateForPlacement`: the nearest looking direction is
/// the clicked face's opposite, so a vertical click mounts the source on the
/// floor or ceiling and a horizontal one on the wall, emitting away from it.
pub fn placement(clicked: Clicked, yaw: f32) -> (Face, Facing) {
    match clicked {
        Clicked::Up => (Face::Floor, horizontal(yaw)),
        Clicked::Down => (Face::Ceiling, horizontal(yaw)),
        Clicked::North => (Face::Wall, Facing::South),
        Clicked::South => (Face::Wall, Facing::North),
        Clicked::East => (Face::Wall, Facing::West),
        Clicked::West => (Face::Wall, Facing::East),
    }
}

/// `Direction.fromYRot`: the direction the player is looking.
pub fn horizontal(yaw: f32) -> Facing {
    let quarter = ((f64::from(yaw) / 90.0 + 0.5).floor() as i64 & 3) as u8;
    match quarter {
        0 => Facing::South,
        1 => Facing::West,
        2 => Facing::North,
        _ => Facing::East,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line reader over `cells`, indexed by step; missing steps are air.
    fn line(cells: &[Cell]) -> impl FnMut(i32) -> Cell + '_ {
        move |i| cells.get(i as usize).copied().unwrap_or(Cell::Air)
    }

    fn wall(facing: Facing) -> Beam {
        Beam {
            face: Face::Wall,
            facing,
            colour: 0,
        }
    }

    fn places(first: i32, last: i32) -> Vec<Write> {
        (first..=last).map(|at| Write::Place { at }).collect()
    }

    #[test]
    fn length_is_the_signal_strength_at_the_default_maximum() {
        assert_eq!(length(MAX_LENGTH, 0), 0);
        assert_eq!(length(MAX_LENGTH, 1), 1);
        assert_eq!(length(MAX_LENGTH, 7), 7);
        assert_eq!(length(MAX_LENGTH, 15), 15);
    }

    #[test]
    fn length_scales_with_a_configured_maximum_and_truncates() {
        assert_eq!(length(30, 15), 30);
        assert_eq!(length(30, 7), 14);
        assert_eq!(length(16, 7), 7);
    }

    #[test]
    fn a_nonzero_computed_length_plays_the_on_sound() {
        // A signal of 1 computes length 1 at the default maximum, so it plays
        // `on` even though it fills no cell (`i < length` places nothing).
        assert_eq!(bridge_sound(15, MAX_LENGTH), "laserbridges:on");
        assert_eq!(bridge_sound(1, MAX_LENGTH), "laserbridges:on");
        assert_eq!(bridge_sound(7, MAX_LENGTH), "laserbridges:on");
        assert_eq!(bridge_sound(1, 30), "laserbridges:on");
    }

    #[test]
    fn a_zero_computed_length_plays_the_off_sound() {
        assert_eq!(bridge_sound(0, MAX_LENGTH), "laserbridges:off");
        assert_eq!(bridge_sound(0, 30), "laserbridges:off");
        // The choice is by computed length, not by power: at a maximum of 10 a
        // signal of 1 truncates to length 0, so the generation plays `off`.
        assert_eq!(bridge_sound(1, 10), "laserbridges:off");
    }

    #[test]
    fn a_removed_source_plays_the_metal_break_sound() {
        assert_eq!(
            removal_sound(true),
            Some("minecraft:block.metal.break"),
            "handleOnRemove plays SoundEvents.METAL_BREAK at the source"
        );
    }

    #[test]
    fn a_source_that_stays_plays_no_break_sound() {
        assert_eq!(removal_sound(false), None);
    }

    #[test]
    fn the_default_config_is_upstreams_shipped_one() {
        let config = Config::default();
        assert_eq!(config.max_length, 15);
        assert_eq!(
            config.cut_through,
            [
                "minecraft:air",
                "minecraft:cave_air",
                "minecraft:void_air",
                "minecraft:short_grass",
                "minecraft:tall_grass",
                "minecraft:fern",
                "minecraft:large_fern",
                "minecraft:dead_bush",
            ]
        );
        assert_eq!(CONFIG_FILE, "laserbridges.json");
    }

    #[test]
    fn a_config_file_supplies_max_length_and_the_cut_list() {
        let text = "{\n  \"max_length\": 5,\n  \"blocks_cut_through_by_lasers\": [\n    \
                    \"minecraft:air\", \"minecraft:cave_air\", \"minecraft:void_air\",\n    \
                    \"minecraft:tall_grass\", \"minecraft:fern\", \"minecraft:large_fern\", \
                    \"minecraft:dead_bush\"\n  ]\n}";
        let config = parse_config(text);
        assert_eq!(config.max_length, 5);
        assert_eq!(config.cut_through.len(), 7);
        assert!(
            !config
                .cut_through
                .contains(&"minecraft:short_grass".to_owned()),
            "short_grass was removed from the list: {:?}",
            config.cut_through
        );
        assert!(config.cut_through.contains(&"minecraft:fern".to_owned()));
    }

    #[test]
    fn a_missing_or_malformed_field_keeps_its_default() {
        assert_eq!(parse_config("{}"), Config::default());
        assert_eq!(parse_config("not json at all"), Config::default());
        assert_eq!(
            parse_config("{\"max_length\": \"five\"}").max_length,
            MAX_LENGTH,
            "a non-numeric max_length keeps the default"
        );
        assert_eq!(
            parse_config("{\"max_length\": 7}").cut_through,
            Config::default().cut_through,
            "a missing list keeps the default list"
        );
        assert_eq!(
            parse_config("{\"blocks_cut_through_by_lasers\": [\"minecraft:fern\"}").cut_through,
            Config::default().cut_through,
            "an unterminated list keeps the default list"
        );
    }

    #[test]
    fn the_registered_default_text_round_trips() {
        let text = format_config(&Config::default());
        assert!(text.contains("\"max_length\": 15"), "default text: {text}");
        assert!(
            text.contains("\"minecraft:short_grass\""),
            "default text: {text}"
        );
        assert_eq!(parse_config(&text), Config::default());
        let custom = Config {
            max_length: 5,
            cut_through: vec!["minecraft:air".to_owned()],
        };
        assert_eq!(parse_config(&format_config(&custom)), custom);
    }

    #[test]
    fn cell_for_name_follows_the_configured_list() {
        let list: Vec<String> = Config::default().cut_through;
        assert_eq!(cell_for_name("minecraft:air", &list), Cell::Air);
        assert_eq!(cell_for_name("minecraft:cave_air", &list), Cell::Air);
        assert_eq!(
            cell_for_name("minecraft:short_grass", &list),
            Cell::Cuttable
        );
        assert_eq!(cell_for_name("minecraft:stone", &list), Cell::Solid);
        // Removing an entry removes its pass: short_grass stops the line, and
        // so does an air the list no longer names (upstream's list test).
        let without_grass: Vec<String> = list
            .iter()
            .filter(|id| id.as_str() != "minecraft:short_grass")
            .cloned()
            .collect();
        assert_eq!(
            cell_for_name("minecraft:short_grass", &without_grass),
            Cell::Solid
        );
        let without_air: Vec<String> = list
            .iter()
            .filter(|id| id.as_str() != "minecraft:air")
            .cloned()
            .collect();
        assert_eq!(cell_for_name("minecraft:air", &without_air), Cell::Solid);
        assert_eq!(cell_for_name("minecraft:cave_air", &without_air), Cell::Air);
    }

    #[test]
    fn a_floor_source_beams_up_and_a_ceiling_source_down() {
        let floor = Beam {
            face: Face::Floor,
            facing: Facing::South,
            colour: 0,
        };
        assert_eq!(floor.offset(1), [0, 1, 0]);
        assert_eq!(floor.offset(4), [0, 4, 0]);
        let ceiling = Beam {
            face: Face::Ceiling,
            facing: Facing::North,
            colour: 0,
        };
        assert_eq!(ceiling.offset(3), [0, -3, 0]);
    }

    #[test]
    fn a_wall_source_beams_along_its_facing() {
        assert_eq!(wall(Facing::East).offset(2), [2, 0, 0]);
        assert_eq!(wall(Facing::West).offset(2), [-2, 0, 0]);
        assert_eq!(wall(Facing::South).offset(2), [0, 0, 2]);
        assert_eq!(wall(Facing::North).offset(2), [0, 0, -2]);
    }

    #[test]
    fn a_full_signal_fills_every_cell_but_the_last() {
        // `i < length` with length 15 places steps 1..=14, upstream's bound.
        assert_eq!(
            plan(wall(Facing::East), 15, MAX_LENGTH, line(&[])),
            places(1, 14)
        );
    }

    #[test]
    fn a_partial_signal_stops_at_its_length() {
        assert_eq!(
            plan(wall(Facing::East), 7, MAX_LENGTH, line(&[])),
            places(1, 6)
        );
    }

    #[test]
    fn a_signal_of_one_fills_nothing() {
        assert!(plan(wall(Facing::East), 1, MAX_LENGTH, line(&[])).is_empty());
        assert!(plan(wall(Facing::East), 0, MAX_LENGTH, line(&[])).is_empty());
    }

    #[test]
    fn a_solid_block_stops_the_line() {
        let cells = [Cell::Air, Cell::Air, Cell::Air, Cell::Solid];
        assert_eq!(
            plan(wall(Facing::East), 15, MAX_LENGTH, line(&cells)),
            places(1, 2)
        );
    }

    #[test]
    fn a_cuttable_block_is_cut_and_beamed_over_when_powered() {
        let cells = [Cell::Air, Cell::Air, Cell::Cuttable];
        let mut expected = vec![
            Write::Place { at: 1 },
            Write::Cut { at: 2 },
            Write::Place { at: 2 },
        ];
        expected.extend(places(3, 14));
        assert_eq!(
            plan(wall(Facing::East), 15, MAX_LENGTH, line(&cells)),
            expected
        );
    }

    #[test]
    fn unpowered_the_beam_clears_itself_up_to_the_first_solid_block() {
        let cells = [
            Cell::Air,
            Cell::Same,
            Cell::Same,
            Cell::Same,
            Cell::Solid,
            Cell::Same,
        ];
        assert_eq!(
            plan(wall(Facing::East), 0, MAX_LENGTH, line(&cells)),
            vec![
                Write::Clear { at: 1 },
                Write::Clear { at: 2 },
                Write::Clear { at: 3 },
            ]
        );
    }

    #[test]
    fn unpowered_a_cuttable_block_is_left_alone_but_the_line_continues() {
        let cells = [Cell::Air, Cell::Cuttable, Cell::Same];
        assert_eq!(
            plan(wall(Facing::East), 0, MAX_LENGTH, line(&cells)),
            vec![Write::Clear { at: 2 }]
        );
    }

    #[test]
    fn a_shorter_signal_clears_the_tail_it_no_longer_fills() {
        let cells = [
            Cell::Air,
            Cell::Same,
            Cell::Same,
            Cell::Same,
            Cell::Same,
            Cell::Same,
            Cell::Same,
            Cell::Same,
            Cell::Same,
        ];
        let mut expected = places(1, 3);
        expected.extend((4..=8).map(|at| Write::Clear { at }));
        assert_eq!(
            plan(wall(Facing::East), 4, MAX_LENGTH, line(&cells)),
            expected
        );
    }

    #[test]
    fn another_laser_state_is_solid_to_the_line() {
        // A laser block carrying another colour is not `equals(bs)`, so the
        // walk stops there and never reaches the `clear` branch.
        let cells = [Cell::Air, Cell::Air, Cell::Solid, Cell::Same];
        assert_eq!(
            plan(wall(Facing::East), 0, MAX_LENGTH, line(&cells)),
            Vec::new()
        );
    }

    #[test]
    fn a_horizontal_yaw_gives_the_direction_the_player_faces() {
        assert_eq!(horizontal(0.0), Facing::South);
        assert_eq!(horizontal(90.0), Facing::West);
        assert_eq!(horizontal(180.0), Facing::North);
        assert_eq!(horizontal(270.0), Facing::East);
        assert_eq!(horizontal(-90.0), Facing::East);
    }

    #[test]
    fn a_vertical_click_mounts_on_floor_or_ceiling_and_a_wall_click_on_the_wall() {
        assert_eq!(placement(Clicked::Up, 0.0), (Face::Floor, Facing::South));
        assert_eq!(
            placement(Clicked::Down, 90.0),
            (Face::Ceiling, Facing::West)
        );
        assert_eq!(placement(Clicked::North, 0.0), (Face::Wall, Facing::South));
        assert_eq!(placement(Clicked::South, 0.0), (Face::Wall, Facing::North));
        assert_eq!(placement(Clicked::East, 0.0), (Face::Wall, Facing::West));
        assert_eq!(placement(Clicked::West, 0.0), (Face::Wall, Facing::East));
    }

    #[test]
    fn a_floor_receiver_looks_up_and_a_ceiling_one_down() {
        assert_eq!(look(Face::Floor, Facing::North), Side::Up);
        assert_eq!(look(Face::Ceiling, Facing::East), Side::Down);
    }

    #[test]
    fn a_wall_receiver_looks_along_its_facing() {
        assert_eq!(look(Face::Wall, Facing::North), Side::North);
        assert_eq!(look(Face::Wall, Facing::South), Side::South);
        assert_eq!(look(Face::Wall, Facing::East), Side::East);
        assert_eq!(look(Face::Wall, Facing::West), Side::West);
    }

    #[test]
    fn every_side_has_an_opposite_and_a_unit_vector() {
        for side in [
            Side::Down,
            Side::Up,
            Side::North,
            Side::South,
            Side::East,
            Side::West,
        ] {
            assert_eq!(side.opposite().opposite(), side, "{side:?}");
            let [x, y, z] = side.vector();
            let [ox, oy, oz] = side.opposite().vector();
            assert_eq!([x + ox, y + oy, z + oz], [0, 0, 0], "{side:?}");
        }
        assert_eq!(Side::Up.vector(), [0, 1, 0]);
        assert_eq!(Side::South.vector(), [0, 0, 1]);
    }

    #[test]
    fn a_receiver_powers_on_a_laser_and_copies_its_colour() {
        assert_eq!(
            receiver_state(false, 0, Front::Laser { colour: 7 }),
            (true, 7)
        );
        assert_eq!(
            receiver_update(false, 0, Front::Laser { colour: 7 }),
            Some((true, 7))
        );
    }

    #[test]
    fn a_powered_source_in_front_powers_a_receiver_but_an_unpowered_one_does_not() {
        assert_eq!(
            receiver_state(false, 0, Front::PoweredSource { colour: 3 }),
            (true, 3)
        );
        assert_eq!(receiver_state(false, 0, Front::Other), (false, 0));
    }

    #[test]
    fn a_receiver_that_already_carries_the_state_is_not_written() {
        assert_eq!(receiver_update(true, 7, Front::Laser { colour: 7 }), None);
        assert_eq!(receiver_update(false, 0, Front::Other), None);
    }

    #[test]
    fn a_colour_change_on_a_powered_receiver_is_copied() {
        // Upstream's own write is gated on POWERED moving, so a colour change
        // under a powered receiver used to be lost; the port recomputes the pair.
        assert_eq!(
            receiver_update(true, 3, Front::Laser { colour: 9 }),
            Some((true, 9))
        );
    }

    #[test]
    fn an_unpowered_receiver_keeps_the_last_colour_it_copied() {
        assert_eq!(receiver_state(false, 5, Front::Other), (false, 5));
        assert_eq!(receiver_update(false, 5, Front::Other), None);
    }

    #[test]
    fn a_receiver_powers_down_when_the_laser_goes_away() {
        assert_eq!(receiver_update(true, 5, Front::Other), Some((false, 5)));
        assert_eq!(
            receiver_update(true, 5, Front::PoweredSource { colour: 2 }),
            Some((true, 2))
        );
    }

    #[test]
    fn a_powered_receiver_gives_15_on_every_face_but_the_one_it_hangs_from() {
        // A wall receiver facing west hangs on its east face; upstream's
        // `getSignal` answers 0 there and 15 everywhere else.
        let powered = receiver_signal(true, Face::Wall, Facing::West, Side::West, false);
        assert_eq!(powered, 15);
        assert_eq!(
            receiver_signal(true, Face::Wall, Facing::West, Side::Up, false),
            15
        );
        assert_eq!(
            receiver_signal(true, Face::Wall, Facing::West, Side::East, false),
            0,
            "the face it hangs from gives nothing"
        );
    }

    #[test]
    fn a_receiver_gives_a_direct_signal_only_on_the_face_it_looks_into() {
        assert_eq!(
            receiver_signal(true, Face::Wall, Facing::West, Side::West, true),
            15
        );
        assert_eq!(
            receiver_signal(true, Face::Wall, Facing::West, Side::Up, true),
            0
        );
        assert_eq!(
            receiver_signal(true, Face::Floor, Facing::North, Side::Up, true),
            15
        );
        assert_eq!(
            receiver_signal(true, Face::Floor, Facing::North, Side::North, true),
            0
        );
    }

    #[test]
    fn an_unpowered_receiver_gives_no_signal_on_any_face() {
        for side in [
            Side::Down,
            Side::Up,
            Side::North,
            Side::South,
            Side::East,
            Side::West,
        ] {
            assert_eq!(
                receiver_signal(false, Face::Wall, Facing::West, side, false),
                0,
                "{side:?}"
            );
            assert_eq!(
                receiver_signal(false, Face::Wall, Facing::West, side, true),
                0,
                "{side:?}"
            );
        }
    }

    #[test]
    fn every_vanilla_dye_sets_its_dye_id_and_nothing_else_does() {
        let dyes = [
            ("minecraft:white_dye", 0),
            ("minecraft:orange_dye", 1),
            ("minecraft:magenta_dye", 2),
            ("minecraft:light_blue_dye", 3),
            ("minecraft:yellow_dye", 4),
            ("minecraft:lime_dye", 5),
            ("minecraft:pink_dye", 6),
            ("minecraft:gray_dye", 7),
            ("minecraft:light_gray_dye", 8),
            ("minecraft:cyan_dye", 9),
            ("minecraft:purple_dye", 10),
            ("minecraft:blue_dye", 11),
            ("minecraft:brown_dye", 12),
            ("minecraft:green_dye", 13),
            ("minecraft:red_dye", 14),
            ("minecraft:black_dye", 15),
        ];
        for (item, colour) in dyes {
            assert_eq!(dye_colour(item), Some(colour), "{item}");
        }
        assert_eq!(dye_colour("minecraft:stick"), None);
        assert_eq!(dye_colour("laserbridges:laser_source_block"), None);
        assert_eq!(
            dye_colour("red_dye"),
            None,
            "the namespace is part of the id"
        );
    }

    #[test]
    fn a_main_hand_dye_wins_over_an_off_hand_dye() {
        assert_eq!(
            dye_hand("minecraft:red_dye", "minecraft:blue_dye"),
            Some(DyeHand::Main),
            "upstream tries the main hand first"
        );
        assert_eq!(dye_hand("minecraft:red_dye", ""), Some(DyeHand::Main));
    }

    #[test]
    fn an_off_hand_dye_is_the_second_try() {
        assert_eq!(
            dye_hand("minecraft:stick", "minecraft:red_dye"),
            Some(DyeHand::Off)
        );
        assert_eq!(dye_hand("", "minecraft:lime_dye"), Some(DyeHand::Off));
    }

    #[test]
    fn no_dye_in_either_hand_does_not_dye() {
        assert_eq!(dye_hand("minecraft:stick", "minecraft:stone"), None);
        assert_eq!(dye_hand("", ""), None);
        assert_eq!(dye_hand("minecraft:stick", ""), None);
    }

    #[test]
    fn the_tint_is_the_dyes_texture_diffuse_colour() {
        // `DyeColor.getTextureDiffuseColor`, white to black, as opaque ARGB.
        let expected = [
            0xFFF9FFFE, 0xFFF9801D, 0xFFC74EBD, 0xFF3AB3DA, 0xFFFED83D, 0xFF80C71F, 0xFFF38BAA,
            0xFF474F52, 0xFF9D9D97, 0xFF169C9C, 0xFF8932B8, 0xFF3C44AA, 0xFF835432, 0xFF5E7C16,
            0xFFB02E26, 0xFF1D1D21,
        ];
        for (colour, argb) in expected.iter().enumerate() {
            assert_eq!(dye_tint_argb(colour as u8), *argb, "colour {colour}");
        }
        assert_eq!(
            dye_tint_argb(200),
            0xFFF9FFFE,
            "out of range falls back to white"
        );
    }

    #[test]
    fn a_serialized_state_gives_its_properties() {
        let state =
            "laserbridges:laser_attached_receiver[color=0,face=wall,facing=west,powered=true]";
        assert_eq!(state_property(state, "face"), Some("wall"));
        assert_eq!(state_property(state, "facing"), Some("west"));
        assert_eq!(state_property(state, "powered"), Some("true"));
        assert_eq!(state_property(state, "color"), Some("0"));
        assert_eq!(state_property(state, "missing"), None);
        assert_eq!(state_property("minecraft:stone", "face"), None);
        assert_eq!(
            state_property("minecraft:x[facex=north,face=north]", "face"),
            Some("north"),
            "a longer key must not answer for the one asked"
        );
    }
}
