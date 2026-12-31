//! Display names, IDs, recognized ROMs, and classification predicates for
//! characters, stages, action states, items/weapons, teams, and Smash Remix settings.

use std::borrow::Cow;

/// Display language for lookup functions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Language {
    #[default]
    En,
    Ja,
}

/// Canonical `mupen64plus.ini` `GoodName` strings written to `ReplayHeader.good_name`.
#[derive(Debug, Clone, Copy)]
pub struct GoodName;

impl GoodName {
    pub const SMASH_REMIX_2_0_1: &'static str = "SmashRemix2.0.1";
    pub const SMASH_REMIX_2_0_0: &'static str = "SmashRemix2.0.0";
    pub const SMASH_REMIX_1_5_2: &'static str = "SmashRemix1.5.2";
    pub const SUPER_SMASH_BROS_U: &'static str = "Super Smash Bros. (U) [!]";
    pub const SUPER_SMASH_BROS_J: &'static str =
        "Nintendo All-Star! Dairantou Smash Brothers (J) [!]";
    /// 19XXTE 1.6 (NA).
    pub const TE_19XX_1_6: &'static str = "19XX TE 1.6";
    /// Prototype-only 19XXTE JP name accepted by readers (untested).
    pub const TE_19XXJ_1_1: &'static str = "19XXTEJ 1.1";
    #[deprecated(
        note = "No recorder recognizes a PAL build, so this value never appears in a file."
    )]
    pub const SUPER_SMASH_BROS_E: &'static str = "SuperSmashBros (E)";
}

/// A ROM build recognized by the RMG-K recorder (`docs/RMGR_SPEC.md` §5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RecognizedRom {
    /// Lowercase hex MD5 of the ROM file as keyed in `mupen64plus.ini`.
    pub md5: &'static str,
    /// The `GoodName` written to `ReplayHeader.good_name`.
    pub good_name: &'static str,
    /// Human-readable build description.
    pub description: &'static str,
}

/// The six ROM builds recognized by the RMG-K recorder by MD5.
pub const RECOGNIZED_ROMS: [RecognizedRom; 6] = [
    RecognizedRom {
        md5: "2b2d6b295106c54216b7fc7a2f14346e",
        good_name: GoodName::SMASH_REMIX_2_0_1,
        description: "Smash Remix 2.0.1",
    },
    RecognizedRom {
        md5: "43571020fa5ddb138bbd7f64a8c9c0d4",
        good_name: GoodName::SMASH_REMIX_2_0_0,
        description: "Smash Remix 2.0.0",
    },
    RecognizedRom {
        md5: "18ec45dd6c723aab1f2d6577c68164f2",
        good_name: GoodName::SMASH_REMIX_1_5_2,
        description: "Smash Remix 1.5.2",
    },
    RecognizedRom {
        md5: "f7c52568a31aadf26e14dc2b6416b2ed",
        good_name: GoodName::SUPER_SMASH_BROS_U,
        description: "Super Smash Bros. (vanilla NTSC-NA v1.0)",
    },
    RecognizedRom {
        md5: "66db457b130d31a286a23d6e4dd9726e",
        good_name: GoodName::SUPER_SMASH_BROS_J,
        description: "Nintendo All-Star! Dairantou Smash Brothers (vanilla NTSC-J)",
    },
    RecognizedRom {
        md5: "c963d69990f4d7755d83e052e8158330",
        good_name: GoodName::TE_19XX_1_6,
        description: "19XXTE 1.6 (NA)",
    },
];

/// Looks up a recognized ROM build by its MD5 hex digest (case-insensitive, trimmed).
#[must_use]
pub fn get_recognized_rom_by_md5(md5: &str) -> Option<&'static RecognizedRom> {
    let wanted = md5.trim();
    RECOGNIZED_ROMS
        .iter()
        .find(|rom| rom.md5.eq_ignore_ascii_case(wanted))
}

/// Looks up a recognized ROM build by `ReplayHeader.good_name`.
#[must_use]
pub fn get_recognized_rom_by_good_name(good_name: &str) -> Option<&'static RecognizedRom> {
    RECOGNIZED_ROMS
        .iter()
        .find(|rom| rom.good_name == good_name)
}

/// Character ID constants (`0x00..=0x60`).
#[derive(Debug, Clone, Copy)]
pub struct CharacterId;

impl CharacterId {
    // Vanilla (0x00-0x1C)
    pub const MARIO: u8 = 0x00;
    pub const FOX: u8 = 0x01;
    pub const DONKEY_KONG: u8 = 0x02;
    pub const SAMUS: u8 = 0x03;
    pub const LUIGI: u8 = 0x04;
    pub const LINK: u8 = 0x05;
    pub const YOSHI: u8 = 0x06;
    pub const CAPTAIN_FALCON: u8 = 0x07;
    pub const KIRBY: u8 = 0x08;
    pub const PIKACHU: u8 = 0x09;
    pub const JIGGLYPUFF: u8 = 0x0a;
    pub const NESS: u8 = 0x0b;
    pub const MASTER_HAND: u8 = 0x0c;
    pub const METAL_MARIO: u8 = 0x0d;
    pub const POLYGON_MARIO: u8 = 0x0e;
    pub const POLYGON_FOX: u8 = 0x0f;
    pub const POLYGON_DK: u8 = 0x10;
    pub const POLYGON_SAMUS: u8 = 0x11;
    pub const POLYGON_LUIGI: u8 = 0x12;
    pub const POLYGON_LINK: u8 = 0x13;
    pub const POLYGON_YOSHI: u8 = 0x14;
    pub const POLYGON_FALCON: u8 = 0x15;
    pub const POLYGON_KIRBY: u8 = 0x16;
    pub const POLYGON_PIKACHU: u8 = 0x17;
    pub const POLYGON_JIGGLYPUFF: u8 = 0x18;
    pub const POLYGON_NESS: u8 = 0x19;
    pub const GIANT_DK: u8 = 0x1a;
    pub const RANDOM: u8 = 0x1b;

    // Remix fighters (0x1D-0x4C)
    pub const FALCO: u8 = 0x1d;
    pub const GANONDORF: u8 = 0x1e;
    pub const YOUNG_LINK: u8 = 0x1f;
    pub const DR_MARIO: u8 = 0x20;
    pub const WARIO: u8 = 0x21;
    pub const DARK_SAMUS: u8 = 0x22;
    pub const LINK_EU: u8 = 0x23;
    pub const SAMUS_JP: u8 = 0x24;
    pub const NESS_JP: u8 = 0x25;
    pub const LUCAS: u8 = 0x26;
    pub const LINK_JP: u8 = 0x27;
    pub const FALCON_JP: u8 = 0x28;
    pub const FOX_JP: u8 = 0x29;
    pub const MARIO_JP: u8 = 0x2a;
    pub const LUIGI_JP: u8 = 0x2b;
    pub const DK_JP: u8 = 0x2c;
    pub const PIKACHU_EU: u8 = 0x2d;
    pub const JIGGLYPUFF_JP: u8 = 0x2e;
    pub const JIGGLYPUFF_EU: u8 = 0x2f;
    pub const KIRBY_JP: u8 = 0x30;
    pub const YOSHI_JP: u8 = 0x31;
    pub const PIKACHU_JP: u8 = 0x32;
    pub const SAMUS_EU: u8 = 0x33;
    pub const BOWSER: u8 = 0x34;
    pub const GIGA_BOWSER: u8 = 0x35;
    pub const PIANO: u8 = 0x36;
    pub const WOLF: u8 = 0x37;
    pub const CONKER: u8 = 0x38;
    pub const MEWTWO: u8 = 0x39;
    pub const MARTH: u8 = 0x3a;
    pub const SONIC: u8 = 0x3b;
    pub const SANDBAG: u8 = 0x3c;
    pub const SUPER_SONIC: u8 = 0x3d;
    pub const SHEIK: u8 = 0x3e;
    pub const MARINA: u8 = 0x3f;
    pub const KING_DEDEDE: u8 = 0x40;
    pub const GOEMON: u8 = 0x41;
    pub const PEPPY: u8 = 0x42;
    pub const SLIPPY: u8 = 0x43;
    pub const BANJO: u8 = 0x44;
    pub const METAL_LUIGI: u8 = 0x45;
    pub const EBISUMARU: u8 = 0x46;
    pub const DRAGON_KING: u8 = 0x47;
    pub const CRASH: u8 = 0x48;
    pub const PEACH: u8 = 0x49;
    pub const ROY: u8 = 0x4a;
    pub const DR_LUIGI: u8 = 0x4b;
    pub const LANKY_KONG: u8 = 0x4c;

    // Remix polygons (0x4D-0x60)
    pub const POLYGON_WARIO: u8 = 0x4d;
    pub const POLYGON_LUCAS: u8 = 0x4e;
    pub const POLYGON_BOWSER: u8 = 0x4f;
    pub const POLYGON_WOLF: u8 = 0x50;
    pub const POLYGON_DR_MARIO: u8 = 0x51;
    pub const POLYGON_SONIC: u8 = 0x52;
    pub const POLYGON_SHEIK: u8 = 0x53;
    pub const POLYGON_MARINA: u8 = 0x54;
    pub const POLYGON_FALCO: u8 = 0x55;
    pub const POLYGON_GANONDORF: u8 = 0x56;
    pub const POLYGON_DARK_SAMUS: u8 = 0x57;
    pub const POLYGON_MARTH: u8 = 0x58;
    pub const POLYGON_MEWTWO: u8 = 0x59;
    pub const POLYGON_DEDEDE: u8 = 0x5a;
    pub const POLYGON_YOUNG_LINK: u8 = 0x5b;
    pub const POLYGON_GOEMON: u8 = 0x5c;
    pub const POLYGON_CONKER: u8 = 0x5d;
    pub const POLYGON_BANJO: u8 = 0x5e;
    pub const POLYGON_PEACH: u8 = 0x5f;
    pub const POLYGON_CRASH: u8 = 0x60;
}

/// Character roster group (NA original 12, JP original 12, or Remix/extra).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum CharacterGroup {
    Na,
    Jp,
    Remix,
}

/// Original 12 character moveset families (`get_character_family`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum CharacterFamily {
    Mario,
    Luigi,
    Fox,
    DonkeyKong,
    Samus,
    Link,
    Yoshi,
    CaptainFalcon,
    Kirby,
    Pikachu,
    Jigglypuff,
    Ness,
}

/// The original 12 North America release character IDs (`0x00..=0x0B`).
pub const NA_ORIGINAL_12_IDS: [u8; 12] = [
    CharacterId::MARIO,
    CharacterId::FOX,
    CharacterId::DONKEY_KONG,
    CharacterId::SAMUS,
    CharacterId::LUIGI,
    CharacterId::LINK,
    CharacterId::YOSHI,
    CharacterId::CAPTAIN_FALCON,
    CharacterId::KIRBY,
    CharacterId::PIKACHU,
    CharacterId::JIGGLYPUFF,
    CharacterId::NESS,
];

/// The original 12 Japan release character IDs (`12 J` variants in Remix).
pub const JP_ORIGINAL_12_IDS: [u8; 12] = [
    CharacterId::MARIO_JP,
    CharacterId::FOX_JP,
    CharacterId::DK_JP,
    CharacterId::SAMUS_JP,
    CharacterId::LUIGI_JP,
    CharacterId::LINK_JP,
    CharacterId::YOSHI_JP,
    CharacterId::FALCON_JP,
    CharacterId::KIRBY_JP,
    CharacterId::PIKACHU_JP,
    CharacterId::JIGGLYPUFF_JP,
    CharacterId::NESS_JP,
];

/// English character name table (`(id, name)` pairs).
pub const CHARACTER_NAMES: &[(u8, &str)] = &[
    (0x00, "Mario"),
    (0x01, "Fox"),
    (0x02, "Donkey Kong"),
    (0x03, "Samus"),
    (0x04, "Luigi"),
    (0x05, "Link"),
    (0x06, "Yoshi"),
    (0x07, "Captain Falcon"),
    (0x08, "Kirby"),
    (0x09, "Pikachu"),
    (0x0a, "Jigglypuff"),
    (0x0b, "Ness"),
    (0x0c, "Master Hand"),
    (0x0d, "Metal Mario"),
    (0x0e, "Polygon Mario"),
    (0x0f, "Polygon Fox"),
    (0x10, "Polygon DK"),
    (0x11, "Polygon Samus"),
    (0x12, "Polygon Luigi"),
    (0x13, "Polygon Link"),
    (0x14, "Polygon Yoshi"),
    (0x15, "Polygon Falcon"),
    (0x16, "Polygon Kirby"),
    (0x17, "Polygon Pikachu"),
    (0x18, "Polygon Jigglypuff"),
    (0x19, "Polygon Ness"),
    (0x1a, "Giant DK"),
    (0x1b, "Random"),
    (0x1d, "Falco"),
    (0x1e, "Ganondorf"),
    (0x1f, "Young Link"),
    (0x20, "Dr. Mario"),
    (0x21, "Wario"),
    (0x22, "Dark Samus"),
    (0x23, "Link (EU)"),
    (0x24, "Samus (JP)"),
    (0x25, "Ness (JP)"),
    (0x26, "Lucas"),
    (0x27, "Link (JP)"),
    (0x28, "Falcon (JP)"),
    (0x29, "Fox (JP)"),
    (0x2a, "Mario (JP)"),
    (0x2b, "Luigi (JP)"),
    (0x2c, "DK (JP)"),
    (0x2d, "Pikachu (EU)"),
    (0x2e, "Jigglypuff (JP)"),
    (0x2f, "Jigglypuff (EU)"),
    (0x30, "Kirby (JP)"),
    (0x31, "Yoshi (JP)"),
    (0x32, "Pikachu (JP)"),
    (0x33, "Samus (EU)"),
    (0x34, "Bowser"),
    (0x35, "Giga Bowser"),
    (0x36, "Piano"),
    (0x37, "Wolf"),
    (0x38, "Conker"),
    (0x39, "Mewtwo"),
    (0x3a, "Marth"),
    (0x3b, "Sonic"),
    (0x3c, "Sandbag"),
    (0x3d, "Super Sonic"),
    (0x3e, "Sheik"),
    (0x3f, "Marina"),
    (0x40, "King Dedede"),
    (0x41, "Goemon"),
    (0x42, "Peppy"),
    (0x43, "Slippy"),
    (0x44, "Banjo"),
    (0x45, "Metal Luigi"),
    (0x46, "Ebisumaru"),
    (0x47, "Dragon King"),
    (0x48, "Crash"),
    (0x49, "Peach"),
    (0x4a, "Roy"),
    (0x4b, "Dr. Luigi"),
    (0x4c, "Lanky Kong"),
    (0x4d, "Polygon Wario"),
    (0x4e, "Polygon Lucas"),
    (0x4f, "Polygon Bowser"),
    (0x50, "Polygon Wolf"),
    (0x51, "Polygon Dr. Mario"),
    (0x52, "Polygon Sonic"),
    (0x53, "Polygon Sheik"),
    (0x54, "Polygon Marina"),
    (0x55, "Polygon Falco"),
    (0x56, "Polygon Ganondorf"),
    (0x57, "Polygon Dark Samus"),
    (0x58, "Polygon Marth"),
    (0x59, "Polygon Mewtwo"),
    (0x5a, "Polygon Dedede"),
    (0x5b, "Polygon Young Link"),
    (0x5c, "Polygon Goemon"),
    (0x5d, "Polygon Conker"),
    (0x5e, "Polygon Banjo"),
    (0x5f, "Polygon Peach"),
    (0x60, "Polygon Crash"),
];

/// Japanese character name table (`(id, name)` pairs).
pub const CHARACTER_NAMES_JA: &[(u8, &str)] = &[
    (0x00, "マリオ"),
    (0x01, "フォックス"),
    (0x02, "ドンキーコング"),
    (0x03, "サムス"),
    (0x04, "ルイージ"),
    (0x05, "リンク"),
    (0x06, "ヨッシー"),
    (0x07, "キャプテン・ファルコン"),
    (0x08, "カービィ"),
    (0x09, "ピカチュウ"),
    (0x0a, "プリン"),
    (0x0b, "ネス"),
    (0x0c, "マスターハンド"),
    (0x0d, "メタルマリオ"),
    (0x0e, "謎のザコ敵 (マリオ)"),
    (0x0f, "謎のザコ敵 (フォックス)"),
    (0x10, "謎のザコ敵 (DK)"),
    (0x11, "謎のザコ敵 (サムス)"),
    (0x12, "謎のザコ敵 (ルイージ)"),
    (0x13, "謎のザコ敵 (リンク)"),
    (0x14, "謎のザコ敵 (ヨッシー)"),
    (0x15, "謎のザコ敵 (ファルコン)"),
    (0x16, "謎のザコ敵 (カービィ)"),
    (0x17, "謎のザコ敵 (ピカチュウ)"),
    (0x18, "謎のザコ敵 (プリン)"),
    (0x19, "謎のザコ敵 (ネス)"),
    (0x1a, "巨大ドンキーコング"),
    (0x1b, "おまかせ"),
    (0x1d, "ファルコ"),
    (0x1e, "ガノンドロフ"),
    (0x1f, "こどもリンク"),
    (0x20, "ドクターマリオ"),
    (0x21, "ワリオ"),
    (0x22, "ダークサムス"),
    (0x23, "リンク (EU)"),
    (0x24, "サムス (JP)"),
    (0x25, "ネス (JP)"),
    (0x26, "リュカ"),
    (0x27, "リンク (JP)"),
    (0x28, "ファルコン (JP)"),
    (0x29, "フォックス (JP)"),
    (0x2a, "マリオ (JP)"),
    (0x2b, "ルイージ (JP)"),
    (0x2c, "DK (JP)"),
    (0x2d, "ピカチュウ (EU)"),
    (0x2e, "プリン (JP)"),
    (0x2f, "プリン (EU)"),
    (0x30, "カービィ (JP)"),
    (0x31, "ヨッシー (JP)"),
    (0x32, "ピカチュウ (JP)"),
    (0x33, "サムス (EU)"),
    (0x34, "クッパ"),
    (0x35, "ギガクッパ"),
    (0x36, "マッドピアノ"),
    (0x37, "ウルフ"),
    (0x38, "コンカー"),
    (0x39, "ミュウツー"),
    (0x3a, "マルス"),
    (0x3b, "ソニック"),
    (0x3c, "サンドバッグ"),
    (0x3d, "スーパーソニック"),
    (0x3e, "シーク"),
    (0x3f, "マリナ"),
    (0x40, "デデデ大王"),
    (0x41, "ゴエモン"),
    (0x42, "ペッピー"),
    (0x43, "スリッピー"),
    (0x44, "バンジョー"),
    (0x45, "メタルルイージ"),
    (0x46, "エビス丸"),
    (0x47, "竜王"),
    (0x48, "クラッシュ"),
    (0x49, "ピーチ"),
    (0x4a, "ロイ"),
    (0x4b, "ドクタールイージ"),
    (0x4c, "ランキーコング"),
    (0x4d, "ポリゴンワリオ"),
    (0x4e, "ポリゴンリュカ"),
    (0x4f, "ポリゴンクッパ"),
    (0x50, "ポリゴンウルフ"),
    (0x51, "ポリゴンドクターマリオ"),
    (0x52, "ポリゴンソニック"),
    (0x53, "ポリゴンシーク"),
    (0x54, "ポリゴンマリナ"),
    (0x55, "ポリゴンファルコ"),
    (0x56, "ポリゴンガノンドロフ"),
    (0x57, "ポリゴンダークサムス"),
    (0x58, "ポリゴンマルス"),
    (0x59, "ポリゴンミュウツー"),
    (0x5a, "ポリゴンデデデ"),
    (0x5b, "ポリゴンこどもリンク"),
    (0x5c, "ポリゴンゴエモン"),
    (0x5d, "ポリゴンコンカー"),
    (0x5e, "ポリゴンバンジョー"),
    (0x5f, "ポリゴンピーチ"),
    (0x60, "ポリゴンクラッシュ"),
];

/// Stage ID constants.
#[derive(Debug, Clone, Copy)]
pub struct StageId;

impl StageId {
    pub const PEACHS_CASTLE: u8 = 0x00;
    pub const SECTOR_Z: u8 = 0x01;
    pub const CONGO_JUNGLE: u8 = 0x02;
    pub const PLANET_ZEBES: u8 = 0x03;
    pub const HYRULE_CASTLE: u8 = 0x04;
    pub const YOSHIS_ISLAND: u8 = 0x05;
    pub const DREAM_LAND: u8 = 0x06;
    pub const SAFFRON_CITY: u8 = 0x07;
    pub const MUSHROOM_KINGDOM: u8 = 0x08;
    pub const DREAM_LAND_BETA_1: u8 = 0x09;
    pub const DREAM_LAND_BETA_2: u8 = 0x0a;
    pub const HOW_TO_PLAY: u8 = 0x0b;
    pub const MINI_YOSHIS_ISLAND: u8 = 0x0c;
    pub const META_CRYSTAL: u8 = 0x0d;
    pub const DUEL_ZONE: u8 = 0x0e;
    pub const RACE_TO_THE_FINISH: u8 = 0x0f;
    pub const FINAL_DESTINATION: u8 = 0x10;
    pub const BATTLEFIELD: u8 = 0x31;
    pub const FOUNTAIN_OF_DREAMS: u8 = 0x39;
}

/// English stage name table (`(id, name)` pairs) for Smash Remix 2.0.1 (`0x00..=0xD7`).
///
/// Custom stage names (`0x29..=0xD7`) and bonus stage labels (`0x11..=0x28`) are
/// sourced from Smash Remix `src/Stages.asm` (`~` rendered as `Ω`).
/// Use [`get_stage_name`] or [`GameDefinitions::get_stage_name`] for build-scoped
/// overrides (`19XX TE 1.6`, `SmashRemix2.0.0`, `SmashRemix1.5.2`).
pub const STAGE_NAMES: &[(u8, &str)] = &[
    (0x00, "Peach's Castle"),
    (0x01, "Sector Z"),
    (0x02, "Congo Jungle"),
    (0x03, "Planet Zebes"),
    (0x04, "Hyrule Castle"),
    (0x05, "Yoshi's Island"),
    (0x06, "Dream Land"),
    (0x07, "Saffron City"),
    (0x08, "Mushroom Kingdom"),
    (0x09, "Dream Land Beta 1"),
    (0x0a, "Dream Land Beta 2"),
    (0x0b, "How to Play"),
    (0x0c, "Mini Yoshi's Island"),
    (0x0d, "Meta Crystal"),
    (0x0e, "Duel Zone"),
    (0x0f, "Race to the Finish"),
    (0x10, "Final Destination"),
    (0x11, "Break the Targets"),
    (0x12, "Break the Targets"),
    (0x13, "Break the Targets"),
    (0x14, "Break the Targets"),
    (0x15, "Break the Targets"),
    (0x16, "Break the Targets"),
    (0x17, "Break the Targets"),
    (0x18, "Break the Targets"),
    (0x19, "Break the Targets"),
    (0x1a, "Break the Targets"),
    (0x1b, "Break the Targets"),
    (0x1c, "Break the Targets"),
    (0x1d, "Board the Platforms"),
    (0x1e, "Board the Platforms"),
    (0x1f, "Board the Platforms"),
    (0x20, "Board the Platforms"),
    (0x21, "Board the Platforms"),
    (0x22, "Board the Platforms"),
    (0x23, "Board the Platforms"),
    (0x24, "Board the Platforms"),
    (0x25, "Board the Platforms"),
    (0x26, "Board the Platforms"),
    (0x27, "Board the Platforms"),
    (0x28, "Board the Platforms"),
    (0x29, "Deku Tree"),
    (0x2a, "First Destination"),
    (0x2b, "Ganon's Tower"),
    (0x2c, "Gym Leader Castle"),
    (0x2d, "Pokemon Stadium"),
    (0x2e, "Tal Tal Heights"),
    (0x2f, "Glacial River"),
    (0x30, "WarioWare, Inc."),
    (0x31, "Battlefield"),
    (0x32, "Flat Zone"),
    (0x33, "Dr. Mario"),
    (0x34, "Cool Cool Mountain"),
    (0x35, "Dragon King"),
    (0x36, "Great Bay"),
    (0x37, "Fray's Stage"),
    (0x38, "Tower of Heaven"),
    (0x39, "Fountain of Dreams"),
    (0x3a, "Muda Kingdom"),
    (0x3b, "Mementos"),
    (0x3c, "Showdown"),
    (0x3d, "Spiral Mountain"),
    (0x3e, "N64"),
    (0x3f, "Mute City DL"),
    (0x40, "Mad Monster Mansion"),
    (0x41, "Mushroom Kingdom DL"),
    (0x42, "Mushroom Kingdom Ω"),
    (0x43, "Bowser's Stadium"),
    (0x44, "Peach's Castle II"),
    (0x45, "Delfino Plaza"),
    (0x46, "Corneria"),
    (0x47, "Kitchen Island"),
    (0x48, "Big Blue"),
    (0x49, "Onett"),
    (0x4a, "Crateria"),
    (0x4b, "Frosty Village"),
    (0x4c, "Smashville"),
    (0x4d, "Break the Targets"),
    (0x4e, "Break the Targets"),
    (0x4f, "Break the Targets"),
    (0x50, "Battlefield DL"),
    (0x51, "Break the Targets"),
    (0x52, "Break the Targets"),
    (0x53, "Break the Targets"),
    (0x54, "Break the Targets"),
    (0x55, "Hyrule Temple"),
    (0x56, "Break the Targets"),
    (0x57, "Board the Platforms"),
    (0x58, "New Pork City"),
    (0x59, "Board the Platforms"),
    (0x5a, "Smashketball"),
    (0x5b, "Board the Platforms"),
    (0x5c, "Norfair"),
    (0x5d, "Raid Blue"),
    (0x5e, "Congo Falls"),
    (0x5f, "Pigmask Fortress"),
    (0x60, "Yoshi's Story"),
    (0x61, "World 1-1"),
    (0x62, "Flat Zone II"),
    (0x63, "Gerudo Valley"),
    (0x64, "Board the Platforms"),
    (0x65, "Board the Platforms"),
    (0x66, "Board the Platforms"),
    (0x67, "Hyrule Castle DL"),
    (0x68, "Hyrule Castle Ω"),
    (0x69, "Congo Jungle DL"),
    (0x6a, "Congo Jungle Ω"),
    (0x6b, "Peach's Castle DL"),
    (0x6c, "Peach's Castle Ω"),
    (0x6d, "Board the Platforms"),
    (0x6e, "Fray's Stage - Night"),
    (0x6f, "Goomba Road"),
    (0x70, "Board the Platforms"),
    (0x71, "Sector Z DL"),
    (0x72, "Saffron City DL"),
    (0x73, "Yoshi's Island DL"),
    (0x74, "Planet Zebes DL"),
    (0x75, "Sector Z Ω"),
    (0x76, "Saffron City Ω"),
    (0x77, "Yoshi's Island Ω"),
    (0x78, "Dream Land Ω"),
    (0x79, "Planet Zebes Ω"),
    (0x7a, "Break the Targets"),
    (0x7b, "Board the Platforms"),
    (0x7c, "Bowser's Keep"),
    (0x7d, "Rith Essa"),
    (0x7e, "Venom"),
    (0x7f, "Break the Targets"),
    (0x80, "Board the Platforms"),
    (0x81, "Break the Targets"),
    (0x82, "Board the Platforms"),
    (0x83, "Windy"),
    (0x84, "dataDyne Central"),
    (0x85, "Planet Clancer"),
    (0x86, "Jungle Japes"),
    (0x87, "Break the Targets"),
    (0x88, "Game Boy Land"),
    (0x89, "Break the Targets"),
    (0x8a, "Board the Platforms"),
    (0x8b, "Allstar Rest Area"),
    (0x8c, "Board the Platforms"),
    (0x8d, "Castle Siege"),
    (0x8e, "Yoshi's Island II"),
    (0x8f, "Final Destination DL"),
    (0x90, "Final Tentination"),
    (0x91, "Cool Cool Mountain SR"),
    (0x92, "Duel Zone DL"),
    (0x93, "Cool Cool Mountain DL"),
    (0x94, "Meta Crystal DL"),
    (0x95, "Dream Greens"),
    (0x96, "Peach's Castle Beta"),
    (0x97, "Hyrule Castle SR"),
    (0x98, "Sector Z SR"),
    (0x99, "Mute City"),
    (0x9a, "Home Run Contest"),
    (0x9b, "Mushroom Kingdom SR"),
    (0x9c, "Green Hill Zone"),
    (0x9d, "Subcon"),
    (0x9e, "Pirate Land"),
    (0x9f, "Casino Night Zone"),
    (0xa0, "Break the Targets"),
    (0xa1, "Board the Platforms"),
    (0xa2, "Metallic Madness"),
    (0xa3, "Rainbow Road"),
    (0xa4, "Pokemon Stadium 2"),
    (0xa5, "Norfair Remix"),
    (0xa6, "Toad's Turnpike"),
    (0xa7, "Tal Tal Heights Remix"),
    (0xa8, "Board the Platforms"),
    (0xa9, "Winter Dream Land"),
    (0xaa, "Break the Targets"),
    (0xab, "Glacial River Remix"),
    (0xac, "Break the Targets"),
    (0xad, "Dragon King Remix"),
    (0xae, "Board the Platforms"),
    (0xaf, "Break the Targets"),
    (0xb0, "Dracula's Castle"),
    (0xb1, "Reverse Castle"),
    (0xb2, "Board the Platforms"),
    (0xb3, "Mt. Dedede"),
    (0xb4, "Edo Town"),
    (0xb5, "Deku Tree DL"),
    (0xb6, "Crateria DL"),
    (0xb7, "Break the Targets"),
    (0xb8, "First Destination Remix"),
    (0xb9, "Board the Platforms"),
    (0xba, "Twilight City"),
    (0xbb, "Melrode"),
    (0xbc, "Meta Crystent"),
    (0xbd, "Remix 1p Race to the Finish"),
    (0xbe, "Grim Reaper's Cavern"),
    (0xbf, "Scuttle Town"),
    (0xc0, "Big Boo's Haunt"),
    (0xc1, "Dinosaur Land"),
    (0xc2, "Break the Targets"),
    (0xc3, "Spawned Fear"),
    (0xc4, "Smashville Remix"),
    (0xc5, "Board the Platforms"),
    (0xc6, "Poke Floats"),
    (0xc7, "Big Snowman"),
    (0xc8, "Dream Land Beta DL"),
    (0xc9, "LMAO Castle"),
    (0xca, "Discovery Falls"),
    (0xcb, "Break the Targets"),
    (0xcc, "Discovery Falls Remix"),
    (0xcd, "N64 Remix"),
    (0xce, "Board The Platforms"),
    (0xcf, "Break the Targets"),
    (0xd0, "Board The Platforms"),
    (0xd1, "Soccer"),
    (0xd2, "Time Twister"),
    (0xd3, "Time Twister"),
    (0xd4, "N. Sanity Beach"),
    (0xd5, "Snow Go"),
    (0xd6, "Future Frenzy"),
    (0xd7, "Autumn How to Play"),
];

/// Japanese stage name table (`(id, name)` pairs).
pub const STAGE_NAMES_JA: &[(u8, &str)] = &[
    (0x00, "ピーチ城上空"),
    (0x01, "セクターZ"),
    (0x02, "コンゴジャングル"),
    (0x03, "惑星ゼーベス"),
    (0x04, "ハイラル城"),
    (0x05, "ヨッシーアイランド"),
    (0x06, "プププランド"),
    (0x07, "ヤマブキシティ"),
    (0x08, "いにしえの王国"),
    (0x09, "プププランド ベータ1"),
    (0x0a, "プププランド ベータ2"),
    (0x0b, "あそびかた"),
    (0x0c, "ミニヨッシーアイランド"),
    (0x0d, "メタクリスタル"),
    (0x0e, "デュエルゾーン"),
    (0x0f, "ゴールをめざせ"),
    (0x10, "終点"),
    (0x31, "戦場"),
    (0x39, "夢の泉"),
];

/// `MatchSettings.port_team` English names (`0..=3`: Red, Blue, Green, Yellow).
pub const TEAM_NAMES: [&str; 4] = ["Red", "Blue", "Green", "Yellow"];

/// `MatchSettings.port_team` Japanese names (`0..=3`).
pub const TEAM_NAMES_JA: [&str; 4] = ["赤", "青", "緑", "黄"];

/// `MatchSettings.team_color` English names (`0..=4`: Red, Blue, Yellow, Green, Grey).
pub const TEAM_COLOR_NAMES: [&str; 5] = ["Red", "Blue", "Yellow", "Green", "Grey"];

/// `MatchSettings.team_color` Japanese names (`0..=4`).
pub const TEAM_COLOR_NAMES_JA: [&str; 5] = ["赤", "青", "黄", "緑", "グレー"];

/// Maps a team ID (`0..=3`) in a team battle to its display `team_color` (`0, 1, 3, 2`).
#[must_use]
pub const fn team_color_for_team(team: u8) -> Option<u8> {
    match team {
        0 => Some(0),
        1 => Some(1),
        2 => Some(3),
        3 => Some(2),
        _ => None,
    }
}

/// Shared action state ID constants (`0x000..=0x0DB`).
#[derive(Debug, Clone, Copy)]
pub struct ActionStateId;

impl ActionStateId {
    pub const DEAD_D: u16 = 0x000;
    pub const DEAD_S: u16 = 0x001;
    pub const DEAD_U: u16 = 0x002;
    pub const SCREEN_KO: u16 = 0x003;
    pub const SCREEN_KO_WAIT: u16 = 0x004;
    pub const ENTRY: u16 = 0x005;
    pub const REVIVE_1: u16 = 0x007;
    pub const REVIVE_2: u16 = 0x008;
    pub const REVIVE_WAIT: u16 = 0x009;
    pub const IDLE: u16 = 0x00a;
    pub const WALK_1: u16 = 0x00b;
    pub const WALK_2: u16 = 0x00c;
    pub const WALK_3: u16 = 0x00d;
    pub const DASH: u16 = 0x00f;
    pub const RUN: u16 = 0x010;
    pub const RUN_BRAKE: u16 = 0x011;
    pub const TURN: u16 = 0x012;
    pub const TURN_RUN: u16 = 0x013;
    pub const JUMP_SQUAT: u16 = 0x014;
    pub const SHIELD_JUMP_SQUAT: u16 = 0x015;
    pub const JUMP_F: u16 = 0x016;
    pub const JUMP_B: u16 = 0x017;
    pub const JUMP_AERIAL_F: u16 = 0x018;
    pub const JUMP_AERIAL_B: u16 = 0x019;
    pub const FALL: u16 = 0x01a;
    pub const FALL_AERIAL: u16 = 0x01b;
    pub const CROUCH: u16 = 0x01c;
    pub const CROUCH_IDLE: u16 = 0x01d;
    pub const CROUCH_END: u16 = 0x01e;
    pub const LANDING_LIGHT: u16 = 0x01f;
    pub const LANDING_HEAVY: u16 = 0x020;
    pub const PASS: u16 = 0x021;
    pub const SHIELD_DROP: u16 = 0x022;
    pub const TEETER: u16 = 0x023;
    pub const TEETER_START: u16 = 0x024;
    pub const DAMAGE_HIGH_1: u16 = 0x025;
    pub const DAMAGE_HIGH_2: u16 = 0x026;
    pub const DAMAGE_HIGH_3: u16 = 0x027;
    pub const DAMAGE_MID_1: u16 = 0x028;
    pub const DAMAGE_MID_2: u16 = 0x029;
    pub const DAMAGE_MID_3: u16 = 0x02a;
    pub const DAMAGE_LOW_1: u16 = 0x02b;
    pub const DAMAGE_LOW_2: u16 = 0x02c;
    pub const DAMAGE_LOW_3: u16 = 0x02d;
    pub const DAMAGE_AIR_1: u16 = 0x02e;
    pub const DAMAGE_AIR_2: u16 = 0x02f;
    pub const DAMAGE_AIR_3: u16 = 0x030;
    pub const DAMAGE_ELEC_1: u16 = 0x031;
    pub const DAMAGE_ELEC_2: u16 = 0x032;
    pub const DAMAGE_FLY_HIGH: u16 = 0x033;
    pub const DAMAGE_FLY_MID: u16 = 0x034;
    pub const DAMAGE_FLY_LOW: u16 = 0x035;
    pub const DAMAGE_FLY_TOP: u16 = 0x036;
    pub const DAMAGE_FLY_ROLL: u16 = 0x037;
    pub const WALL_BOUNCE: u16 = 0x038;
    pub const TUMBLE: u16 = 0x039;
    pub const FALL_SPECIAL: u16 = 0x03a;
    pub const LANDING_SPECIAL: u16 = 0x03b;
    pub const TORNADO: u16 = 0x03c;
    pub const BARREL: u16 = 0x03d;
    pub const CEILING_BONK: u16 = 0x042;
    pub const DOWN_BOUND_D: u16 = 0x043;
    pub const DOWN_BOUND_U: u16 = 0x044;
    pub const DOWN_WAIT_D: u16 = 0x045;
    pub const DOWN_WAIT_U: u16 = 0x046;
    pub const DOWN_STAND_D: u16 = 0x047;
    pub const DOWN_STAND_U: u16 = 0x048;
    pub const TECH_F: u16 = 0x049;
    pub const TECH_B: u16 = 0x04a;
    pub const DOWN_FORWARD_D: u16 = 0x04b;
    pub const DOWN_FORWARD_U: u16 = 0x04c;
    pub const DOWN_BACK_D: u16 = 0x04d;
    pub const DOWN_BACK_U: u16 = 0x04e;
    pub const DOWN_ATTACK_D: u16 = 0x04f;
    pub const DOWN_ATTACK_U: u16 = 0x050;
    pub const TECH: u16 = 0x051;
    pub const CLANG: u16 = 0x052;
    pub const CLANG_RECOIL: u16 = 0x053;
    pub const CLIFF_CATCH: u16 = 0x054;
    pub const CLIFF_WAIT: u16 = 0x055;
    pub const CLIFF_QUICK: u16 = 0x056;
    pub const CLIFF_CLIMB_QUICK_2: u16 = 0x057;
    pub const CLIFF_CLIMB_QUICK_3: u16 = 0x058;
    pub const CLIFF_SLOW: u16 = 0x059;
    pub const CLIFF_CLIMB_SLOW_2: u16 = 0x05a;
    pub const CLIFF_CLIMB_SLOW_3: u16 = 0x05b;
    pub const CLIFF_ATTACK_QUICK: u16 = 0x05c;
    pub const CLIFF_ATTACK_QUICK_2: u16 = 0x05d;
    pub const CLIFF_ATTACK_SLOW: u16 = 0x05e;
    pub const CLIFF_ATTACK_SLOW_2: u16 = 0x0f5 - 0x96; // 0x05F
    pub const CLIFF_ESCAPE_QUICK: u16 = 0x060;
    pub const CLIFF_ESCAPE_QUICK_2: u16 = 0x061;
    pub const CLIFF_ESCAPE_SLOW: u16 = 0x062;
    pub const CLIFF_ESCAPE_SLOW_2: u16 = 0x063;
    pub const SHIELD_ON: u16 = 0x098;
    pub const SHIELD: u16 = 0x099;
    pub const SHIELD_OFF: u16 = 0x09a;
    pub const SHIELD_STUN: u16 = 0x09b;
    pub const ROLL_F: u16 = 0x09c;
    pub const ROLL_B: u16 = 0x09d;
    pub const SHIELD_BREAK_FLY: u16 = 0x09e;
    pub const SHIELD_BREAK_FALL: u16 = 0x09f;
    pub const SHIELD_BREAK_DOWN_BOUND: u16 = 0x0a0;
    pub const SHIELD_BREAK_STAND: u16 = 0x0a1;
    pub const FURA_FURA: u16 = 0x0a2;
    pub const STUN: u16 = 0x0a4;
    pub const SLEEP: u16 = 0x0a5;
    pub const GRAB: u16 = 0x0a6;
    pub const GRAB_PULL: u16 = 0x0a7;
    pub const GRAB_WAIT: u16 = 0x0a8;
    pub const THROW_F: u16 = 0x0a9;
    pub const THROW_B: u16 = 0x0aa;
    pub const CAPTURE_PULLED: u16 = 0x0ab;
    pub const CAPTURE_WAIT: u16 = 0x0ac;
    pub const CAPTURE_EGG: u16 = 0x0b2;
    pub const TAUNT: u16 = 0x0bd;
    pub const JAB_1: u16 = 0x0be;
    pub const JAB_2: u16 = 0x0bf;
    pub const DASH_ATTACK: u16 = 0x0c0;
    pub const FTILT_1: u16 = 0x0c1;
    pub const FTILT_2: u16 = 0x0c2;
    pub const FTILT_3: u16 = 0x0c3;
    pub const FTILT_4: u16 = 0x0c4;
    pub const FTILT_5: u16 = 0x0c5;
    pub const UTILT: u16 = 0x0c7;
    pub const DTILT: u16 = 0x0c9;
    pub const FSMASH_1: u16 = 0x0ca;
    pub const FSMASH_2: u16 = 0x0cb;
    pub const FSMASH_3: u16 = 0x0cc;
    pub const FSMASH_4: u16 = 0x0cd;
    pub const FSMASH_5: u16 = 0x0ce;
    pub const USMASH: u16 = 0x0cf;
    pub const DSMASH: u16 = 0x0d0;
    pub const NAIR: u16 = 0x0d1;
    pub const FAIR: u16 = 0x0d2;
    pub const BAIR: u16 = 0x0d3;
    pub const UAIR: u16 = 0x0d4;
    pub const DAIR: u16 = 0x0d5;
    pub const LANDING_AIR_N: u16 = 0x0d6;
    pub const LANDING_AIR_F: u16 = 0x0d7;
    pub const LANDING_AIR_B: u16 = 0x0d8;
    pub const LANDING_AIR_HI: u16 = 0x0d9;
    pub const LANDING_AIR_LW: u16 = 0x0da;
    pub const LANDING_AIR_X: u16 = 0x0db;
}

/// Shared action state English name table (`(id, name)` pairs).
pub const ACTION_STATE_NAMES: &[(u16, &str)] = &[
    (0x000, "DeadD"),
    (0x001, "DeadS"),
    (0x002, "DeadU"),
    (0x003, "ScreenKO"),
    (0x004, "ScreenKOWait"),
    (0x005, "Entry"),
    (0x007, "Revive1"),
    (0x008, "Revive2"),
    (0x009, "ReviveWait"),
    (0x00a, "Idle"),
    (0x00b, "Walk1"),
    (0x00c, "Walk2"),
    (0x00d, "Walk3"),
    (0x00f, "Dash"),
    (0x010, "Run"),
    (0x011, "RunBrake"),
    (0x012, "Turn"),
    (0x013, "TurnRun"),
    (0x014, "JumpSquat"),
    (0x015, "ShieldJumpSquat"),
    (0x016, "JumpF"),
    (0x017, "JumpB"),
    (0x018, "JumpAerialF"),
    (0x019, "JumpAerialB"),
    (0x01a, "Fall"),
    (0x01b, "FallAerial"),
    (0x01c, "Crouch"),
    (0x01d, "CrouchIdle"),
    (0x01e, "CrouchEnd"),
    (0x01f, "LandingLight"),
    (0x020, "LandingHeavy"),
    (0x021, "Pass"),
    (0x022, "ShieldDrop"),
    (0x023, "Teeter"),
    (0x024, "TeeterStart"),
    (0x025, "DamageHigh1"),
    (0x026, "DamageHigh2"),
    (0x027, "DamageHigh3"),
    (0x028, "DamageMid1"),
    (0x029, "DamageMid2"),
    (0x02a, "DamageMid3"),
    (0x02b, "DamageLow1"),
    (0x02c, "DamageLow2"),
    (0x02d, "DamageLow3"),
    (0x02e, "DamageAir1"),
    (0x02f, "DamageAir2"),
    (0x030, "DamageAir3"),
    (0x031, "DamageElec1"),
    (0x032, "DamageElec2"),
    (0x033, "DamageFlyHigh"),
    (0x034, "DamageFlyMid"),
    (0x035, "DamageFlyLow"),
    (0x036, "DamageFlyTop"),
    (0x037, "DamageFlyRoll"),
    (0x038, "WallBounce"),
    (0x039, "Tumble"),
    (0x03a, "FallSpecial"),
    (0x03b, "LandingSpecial"),
    (0x03c, "Tornado"),
    (0x03d, "Barrel"),
    (0x042, "CeilingBonk"),
    (0x043, "DownBoundD"),
    (0x044, "DownBoundU"),
    (0x045, "DownWaitD (Missed Tech)"),
    (0x046, "DownWaitU (Missed Tech)"),
    (0x047, "DownStandD"),
    (0x048, "DownStandU"),
    (0x049, "TechF"),
    (0x04a, "TechB"),
    (0x04b, "DownForwardD"),
    (0x04c, "DownForwardU"),
    (0x04d, "DownBackD"),
    (0x04e, "DownBackU"),
    (0x04f, "DownAttackD"),
    (0x050, "DownAttackU"),
    (0x051, "Tech"),
    (0x052, "Clang"),
    (0x053, "ClangRecoil"),
    (0x054, "CliffCatch"),
    (0x055, "CliffWait"),
    (0x056, "CliffQuick"),
    (0x057, "CliffClimbQuick2"),
    (0x058, "CliffClimbQuick3"),
    (0x059, "CliffSlow"),
    (0x05a, "CliffClimbSlow2"),
    (0x05b, "CliffClimbSlow3"),
    (0x05c, "CliffAttackQuick"),
    (0x05d, "CliffAttackQuick2"),
    (0x05e, "CliffAttackSlow"),
    (0x05f, "CliffAttackSlow2"),
    (0x060, "CliffEscapeQuick"),
    (0x061, "CliffEscapeQuick2"),
    (0x062, "CliffEscapeSlow"),
    (0x063, "CliffEscapeSlow2"),
    (0x098, "ShieldOn"),
    (0x099, "Shield"),
    (0x09a, "ShieldOff"),
    (0x09b, "ShieldStun"),
    (0x09c, "RollF"),
    (0x09d, "RollB"),
    (0x09e, "ShieldBreakFly"),
    (0x09f, "ShieldBreakFall"),
    (0x0a0, "ShieldBreakDownBound"),
    (0x0a1, "ShieldBreakStand"),
    (0x0a2, "FuraFura"),
    (0x0a4, "Stun"),
    (0x0a5, "Sleep"),
    (0x0a6, "Grab"),
    (0x0a7, "GrabPull"),
    (0x0a8, "GrabWait"),
    (0x0a9, "ThrowF"),
    (0x0aa, "ThrowB"),
    (0x0ab, "CapturePulled"),
    (0x0ac, "CaptureWait"),
    (0x0b2, "CaptureEgg"),
    (0x0bd, "Taunt"),
    (0x0be, "Jab1"),
    (0x0bf, "Jab2"),
    (0x0c0, "DashAttack"),
    (0x0c7, "UTilt"),
    (0x0c9, "DTilt"),
    (0x0cf, "USmash"),
    (0x0d0, "DSmash"),
    (0x0d1, "Nair"),
    (0x0d2, "Fair"),
    (0x0d3, "Bair"),
    (0x0d4, "Uair"),
    (0x0d5, "Dair"),
    (0x0d6, "LandingAirN"),
    (0x0d7, "LandingAirF"),
    (0x0d8, "LandingAirB"),
    (0x0d9, "LandingAirHi"),
    (0x0da, "LandingAirLw"),
    (0x0db, "LandingAirX"),
];

/// Shared action state Japanese name table (`(id, name)` pairs).
pub const ACTION_STATE_NAMES_JA: &[(u16, &str)] = &[
    (0x000, "撃墜 (下)"),
    (0x001, "撃墜 (横)"),
    (0x002, "撃墜 (上)"),
    (0x003, "画面撃墜"),
    (0x004, "画面撃墜待機"),
    (0x005, "登場"),
    (0x007, "復活1"),
    (0x008, "復活2"),
    (0x009, "復活台待機"),
    (0x00a, "待機"),
    (0x00b, "歩き1"),
    (0x00c, "歩き2"),
    (0x00d, "歩き3"),
    (0x00f, "ダッシュ"),
    (0x010, "走行"),
    (0x011, "ブレーキ"),
    (0x012, "反転"),
    (0x013, "ターン"),
    (0x014, "踏切"),
    (0x015, "シールド踏切"),
    (0x016, "前ジャンプ"),
    (0x017, "後ジャンプ"),
    (0x018, "空中前ジャンプ"),
    (0x019, "空中後ジャンプ"),
    (0x01a, "落下"),
    (0x01b, "空中落下"),
    (0x01c, "しゃがみ"),
    (0x01d, "しゃがみ待機"),
    (0x01e, "しゃがみ解除"),
    (0x01f, "着地"),
    (0x020, "着地 (硬直)"),
    (0x021, "すり抜け"),
    (0x022, "シールド解除"),
    (0x023, "崖立ち"),
    (0x024, "崖立ち開始"),
    (0x025, "被弾 (強1)"),
    (0x026, "被弾 (強2)"),
    (0x027, "被弾 (強3)"),
    (0x028, "被弾 (中1)"),
    (0x029, "被弾 (中2)"),
    (0x02a, "被弾 (中3)"),
    (0x02b, "被弾 (弱1)"),
    (0x02c, "被弾 (弱2)"),
    (0x02d, "被弾 (弱3)"),
    (0x02e, "空中被弾1"),
    (0x02f, "空中被弾2"),
    (0x030, "空中被弾3"),
    (0x031, "電撃被弾1"),
    (0x032, "電撃被弾2"),
    (0x033, "ふっとび (強)"),
    (0x034, "ふっとび (中)"),
    (0x035, "ふっとび (弱)"),
    (0x036, "ふっとび (上)"),
    (0x037, "きりもみふっとび"),
    (0x038, "壁バウンド"),
    (0x039, "倒れ"),
    (0x03a, "しりもち落下"),
    (0x03b, "着地硬直"),
    (0x03c, "竜巻"),
    (0x03d, "タル大砲"),
    (0x042, "天井激突"),
    (0x043, "ダウンバウンド (うつ伏せ)"),
    (0x044, "ダウンバウンド (仰向け)"),
    (0x045, "倒れ待機 (うつ伏せ / 受け身失敗)"),
    (0x046, "倒れ待機 (仰向け / 受け身失敗)"),
    (0x047, "起き上がり (うつ伏せ)"),
    (0x048, "起き上がり (仰向け)"),
    (0x049, "前受け身"),
    (0x04a, "後受け身"),
    (0x04b, "起き上がり前転 (うつ伏せ)"),
    (0x04c, "起き上がり前転 (仰向け)"),
    (0x04d, "起き上がり後転 (うつ伏せ)"),
    (0x04e, "起き上がり後転 (仰向け)"),
    (0x04f, "起き上がり攻撃 (うつ伏せ)"),
    (0x050, "起き上がり攻撃 (仰向け)"),
    (0x051, "受け身"),
    (0x052, "相殺"),
    (0x053, "相殺反動"),
    (0x054, "崖つかまり"),
    (0x055, "崖待機"),
    (0x056, "崖登り (早)"),
    (0x057, "崖登り動作2 (早)"),
    (0x058, "崖登り動作3 (早)"),
    (0x059, "崖登り (遅)"),
    (0x05a, "崖登り動作2 (遅)"),
    (0x05b, "崖登り動作3 (遅)"),
    (0x05c, "崖攻撃 (早)"),
    (0x05d, "崖攻撃動作2 (早)"),
    (0x05e, "崖攻撃 (遅)"),
    (0x05f, "崖攻撃動作2 (遅)"),
    (0x060, "崖回避 (早)"),
    (0x061, "崖回避動作2 (早)"),
    (0x062, "崖回避 (遅)"),
    (0x063, "崖回避動作2 (遅)"),
    (0x098, "ガード開始"),
    (0x099, "ガード"),
    (0x09a, "ガード解除"),
    (0x09b, "ガード硬直"),
    (0x09c, "前緊急回避"),
    (0x09d, "後緊急回避"),
    (0x09e, "ガード割れふっとび"),
    (0x09f, "ガード割れ落下"),
    (0x0a0, "ガード割れダウン"),
    (0x0a1, "ガード割れ起き上がり"),
    (0x0a2, "ふらふら"),
    (0x0a4, "気絶"),
    (0x0a5, "眠り"),
    (0x0a6, "つかみ"),
    (0x0a7, "つかみ引き"),
    (0x0a8, "つかみ維持"),
    (0x0a9, "前投げ"),
    (0x0aa, "後投げ"),
    (0x0ab, "被つかみ"),
    (0x0ac, "つかまれ待機"),
    (0x0b2, "タマゴ"),
    (0x0bd, "アピール"),
    (0x0be, "弱1"),
    (0x0bf, "弱2"),
    (0x0c0, "ダッシュ攻撃"),
    (0x0c7, "上強"),
    (0x0c9, "下強"),
    (0x0cf, "上スマ"),
    (0x0d0, "下スマ"),
    (0x0d1, "空N"),
    (0x0d2, "空前"),
    (0x0d3, "空後"),
    (0x0d4, "空上"),
    (0x0d5, "空下"),
    (0x0d6, "空N着地隙"),
    (0x0d7, "空前着地隙"),
    (0x0d8, "空後着地隙"),
    (0x0d9, "空上着地隙"),
    (0x0da, "空下着地隙"),
    (0x0db, "着地隙"),
];

const MARIO_LUIGI_ACTION_STATE_NAMES: &[(u16, &str)] = &[
    (0x0dc, "Attack13"),
    (0x0dd, "AppearR"),
    (0x0de, "AppearL"),
    (0x0df, "SpecialN"),
    (0x0e0, "SpecialAirN"),
    (0x0e1, "SpecialHi"),
    (0x0e2, "SpecialAirHi"),
    (0x0e3, "SpecialLw"),
    (0x0e4, "SpecialAirLw"),
];

const FOX_ACTION_STATE_NAMES: &[(u16, &str)] = &[
    (0x0dc, "Attack100Start"),
    (0x0dd, "Attack100Loop"),
    (0x0de, "Attack100End"),
    (0x0df, "AppearR"),
    (0x0e0, "AppearL"),
    (0x0e1, "SpecialN"),
    (0x0e2, "SpecialAirN"),
    (0x0e3, "SpecialHiStart"),
    (0x0e4, "SpecialAirHiStart"),
    (0x0e5, "SpecialHiHold"),
    (0x0e6, "SpecialAirHiHold"),
    (0x0e7, "SpecialHi"),
    (0x0e8, "SpecialAirHi"),
    (0x0e9, "SpecialHiEnd"),
    (0x0ea, "SpecialAirHiEnd"),
    (0x0eb, "SpecialAirHiBound"),
    (0x0ec, "SpecialLwStart"),
    (0x0ed, "SpecialLwHit"),
    (0x0ee, "SpecialLwEnd"),
    (0x0ef, "SpecialLwLoop"),
    (0x0f0, "SpecialLwTurn"),
    (0x0f1, "SpecialAirLwStart"),
    (0x0f2, "SpecialAirLwHit"),
    (0x0f3, "SpecialAirLwEnd"),
    (0x0f4, "SpecialAirLwLoop"),
    (0x0f5, "SpecialAirLwTurn"),
];

const DONKEY_KONG_ACTION_STATE_NAMES: &[(u16, &str)] = &[
    (0x0dc, "AppearR"),
    (0x0dd, "AppearL"),
    (0x0de, "SpecialNStart"),
    (0x0df, "SpecialAirNStart"),
    (0x0e0, "SpecialNLoop"),
    (0x0e1, "SpecialAirNLoop"),
    (0x0e2, "SpecialNEnd"),
    (0x0e3, "SpecialAirNEnd"),
    (0x0e4, "SpecialNFull"),
    (0x0e5, "SpecialAirNFull"),
    (0x0e6, "SpecialHi"),
    (0x0e7, "SpecialAirHi"),
    (0x0e8, "SpecialLwStart"),
    (0x0e9, "SpecialLwLoop"),
    (0x0ea, "SpecialLwEnd"),
    (0x0eb, "ThrowFWait"),
    (0x0ec, "ThrowFWalkSlow"),
    (0x0ed, "ThrowFWalkMiddle"),
    (0x0ee, "ThrowFWalkFast"),
    (0x0ef, "ThrowFTurn"),
    (0x0f0, "ThrowFKneeBend"),
    (0x0f1, "ThrowFFall"),
    (0x0f2, "ThrowFLanding"),
    (0x0f3, "ThrowFDamage"),
    (0x0f4, "ThrowFF"),
    (0x0f5, "ThrowAirFF"),
    (0x0f6, "HeavyThrowF"),
    (0x0f7, "HeavyThrowB"),
    (0x0f8, "HeavyThrowF4"),
    (0x0f9, "HeavyThrowB4"),
];

const SAMUS_ACTION_STATE_NAMES: &[(u16, &str)] = &[
    (0x0dc, "AppearR"),
    (0x0dd, "AppearL"),
    (0x0de, "SpecialNStart"),
    (0x0df, "SpecialNLoop"),
    (0x0e0, "SpecialNEnd"),
    (0x0e1, "SpecialAirNStart"),
    (0x0e2, "SpecialAirNEnd"),
    (0x0e3, "SpecialHi"),
    (0x0e4, "SpecialAirHi"),
    (0x0e5, "SpecialLw"),
    (0x0e6, "SpecialAirLw"),
];

const LINK_ACTION_STATE_NAMES: &[(u16, &str)] = &[
    (0x0dc, "Attack13"),
    (0x0dd, "Attack100Start"),
    (0x0de, "Attack100Loop"),
    (0x0df, "Attack100End"),
    (0x0e0, "AppearR"),
    (0x0e1, "AppearL"),
    (0x0e2, "SpecialHi"),
    (0x0e3, "SpecialHiEnd"),
    (0x0e4, "SpecialAirHi"),
    (0x0e5, "SpecialN"),
    (0x0e6, "SpecialNGet"),
    (0x0e7, "SpecialNEmpty"),
    (0x0e8, "SpecialAirN"),
    (0x0e9, "SpecialAirNReturn"),
    (0x0ea, "SpecialAirNEmpty"),
    (0x0eb, "SpecialLw"),
    (0x0ec, "SpecialAirLw"),
];

const YOSHI_ACTION_STATE_NAMES: &[(u16, &str)] = &[
    (0x0dc, "AppearR"),
    (0x0dd, "AppearL"),
    (0x0de, "SpecialHi"),
    (0x0df, "SpecialAirHi"),
    (0x0e0, "SpecialLwStart"),
    (0x0e1, "SpecialLwLanding"),
    (0x0e2, "SpecialAirLwStart"),
    (0x0e3, "SpecialAirLwLoop"),
    (0x0e4, "SpecialN"),
    (0x0e5, "SpecialNCatch"),
    (0x0e6, "SpecialNRelease"),
    (0x0e7, "SpecialAirN"),
    (0x0e8, "SpecialAirNCatch"),
    (0x0e9, "SpecialAirNRelease"),
];

const CAPTAIN_FALCON_ACTION_STATE_NAMES: &[(u16, &str)] = &[
    (0x0dc, "Attack13"),
    (0x0dd, "Attack100Start"),
    (0x0de, "Attack100Loop"),
    (0x0df, "Attack100End"),
    (0x0e0, "AppearRStart"),
    (0x0e1, "AppearLStart"),
    (0x0e2, "AppearREnd"),
    (0x0e3, "AppearLEnd"),
    (0x0e4, "SpecialN"),
    (0x0e5, "SpecialAirN"),
    (0x0e6, "SpecialLw"),
    (0x0e7, "SpecialLwAir"),
    (0x0e8, "SpecialLwLanding"),
    (0x0e9, "SpecialAirLw"),
    (0x0ea, "SpecialLwBound"),
    (0x0eb, "SpecialHi"),
    (0x0ec, "SpecialHiCatch"),
    (0x0ed, "SpecialHiThrow"),
    (0x0ee, "SpecialAirHi"),
];

const PIKACHU_ACTION_STATE_NAMES: &[(u16, &str)] = &[
    (0x0dc, "AppearR"),
    (0x0dd, "AppearL"),
    (0x0de, "SpecialN"),
    (0x0df, "SpecialAirN"),
    (0x0e0, "SpecialLwStart"),
    (0x0e1, "SpecialLwLoop"),
    (0x0e2, "SpecialLwHit"),
    (0x0e3, "SpecialLwEnd"),
    (0x0e4, "SpecialAirLwStart"),
    (0x0e5, "SpecialAirLwLoop"),
    (0x0e6, "SpecialAirLwHit"),
    (0x0e7, "SpecialAirLwEnd"),
    (0x0e8, "SpecialHiStart"),
    (0x0e9, "SpecialHi"),
    (0x0ea, "SpecialHiEnd"),
    (0x0eb, "SpecialAirHiStart"),
    (0x0ec, "SpecialAirHi"),
    (0x0ed, "SpecialAirHiEnd"),
];

const JIGGLYPUFF_ACTION_STATE_NAMES: &[(u16, &str)] = &[
    (0x0dc, "Attack100Start"),
    (0x0dd, "Attack100Loop"),
    (0x0de, "Attack100End"),
    (0x0df, "JumpAerialF1"),
    (0x0e0, "JumpAerialF2"),
    (0x0e1, "JumpAerialF3"),
    (0x0e2, "JumpAerialF4"),
    (0x0e3, "JumpAerialF5"),
    (0x0e4, "AppearR"),
    (0x0e5, "AppearL"),
    (0x0e6, "SpecialN"),
    (0x0e7, "SpecialAirN"),
    (0x0e8, "SpecialHi"),
    (0x0e9, "SpecialAirHi"),
    (0x0ea, "SpecialLw"),
    (0x0eb, "SpecialAirLw"),
];

const NESS_ACTION_STATE_NAMES: &[(u16, &str)] = &[
    (0x0dc, "Attack13"),
    (0x0dd, "AppearRStart"),
    (0x0de, "AppearLStart"),
    (0x0df, "AppearWait"),
    (0x0e0, "AppearREnd"),
    (0x0e1, "AppearLEnd"),
    (0x0e2, "SpecialN"),
    (0x0e3, "SpecialAirN"),
    (0x0e4, "SpecialHiStart"),
    (0x0e5, "SpecialHiHold"),
    (0x0e6, "SpecialHiEnd"),
    (0x0e7, "SpecialHiJibaku"),
    (0x0e8, "SpecialAirHiStart"),
    (0x0e9, "SpecialAirHiHold"),
    (0x0ea, "SpecialAirHiEnd"),
    (0x0eb, "SpecialAirHiBound"),
    (0x0ec, "SpecialAirHiJibaku"),
    (0x0ed, "SpecialLwStart"),
    (0x0ee, "SpecialLwHold"),
    (0x0ef, "SpecialLwHit"),
    (0x0f0, "SpecialLwEnd"),
    (0x0f1, "SpecialAirLwStart"),
    (0x0f2, "SpecialAirLwHold"),
    (0x0f3, "SpecialAirLwHit"),
    (0x0f4, "SpecialAirLwEnd"),
];

const KIRBY_ACTION_STATE_NAMES: &[(u16, &str)] = &[
    (0x0dc, "Attack100Start"),
    (0x0dd, "Attack100Loop"),
    (0x0de, "Attack100End"),
    (0x0df, "JumpAerialF1"),
    (0x0e0, "JumpAerialF2"),
    (0x0e1, "JumpAerialF3"),
    (0x0e2, "JumpAerialF4"),
    (0x0e3, "JumpAerialF5"),
    (0x0e4, "ThrowF"),
    (0x0e5, "ThrowFFall"),
    (0x0e6, "ThrowFLanding"),
    (0x0e7, "CopyMarioSpecialN"),
    (0x0e8, "CopyMarioSpecialAirN"),
    (0x0e9, "CopyLuigiSpecialN"),
    (0x0ea, "CopyLuigiSpecialAirN"),
    (0x0eb, "CopyFoxSpecialN"),
    (0x0ec, "CopyFoxSpecialAirN"),
    (0x0ed, "CopySamusSpecialNStart"),
    (0x0ee, "CopySamusSpecialNLoop"),
    (0x0ef, "CopySamusSpecialNEnd"),
    (0x0f0, "CopySamusSpecialAirNStart"),
    (0x0f1, "CopySamusSpecialAirNEnd"),
    (0x0f2, "CopyDonkeySpecialNStart"),
    (0x0f3, "CopyDonkeySpecialAirNStart"),
    (0x0f4, "CopyDonkeySpecialNLoop"),
    (0x0f5, "CopyDonkeySpecialAirNLoop"),
    (0x0f6, "CopyDonkeySpecialNEnd"),
    (0x0f7, "CopyDonkeySpecialAirNEnd"),
    (0x0f8, "CopyDonkeySpecialNFull"),
    (0x0f9, "CopyDonkeySpecialAirNFull"),
    (0x0fa, "AppearR"),
    (0x0fb, "AppearL"),
    (0x0fc, "CopyPikachuSpecialN"),
    (0x0fd, "CopyPikachuSpecialAirN"),
    (0x0fe, "CopyNessSpecialN"),
    (0x0ff, "CopyNessSpecialAirN"),
    (0x100, "SpecialHi"),
    (0x101, "SpecialHiLanding"),
    (0x102, "SpecialAirHi"),
    (0x103, "SpecialAirHiFall"),
    (0x104, "SpecialLwStart"),
    (0x105, "SpecialLwUnk"),
    (0x106, "SpecialLwHold"),
    (0x107, "SpecialLwEnd"),
    (0x108, "SpecialAirLwStart"),
    (0x109, "SpecialAirLwHold"),
    (0x10a, "SpecialAirLwLanding"),
    (0x10b, "SpecialAirLwFall"),
    (0x10c, "SpecialAirLwEnd"),
    (0x10d, "SpecialNStart"),
    (0x10e, "SpecialNLoop"),
    (0x10f, "SpecialNEnd"),
    (0x110, "SpecialNCatch"),
    (0x111, "SpecialNEat"),
    (0x112, "SpecialNThrow"),
    (0x113, "SpecialNWait"),
    (0x114, "SpecialNTurn"),
    (0x115, "SpecialNCopy"),
    (0x116, "SpecialAirNStart"),
    (0x117, "SpecialAirNLoop"),
    (0x118, "SpecialAirNEnd"),
    (0x119, "SpecialAirNCatch"),
    (0x11a, "SpecialAirNEat"),
    (0x11b, "SpecialAirNThrow"),
    (0x11c, "SpecialAirNWait"),
    (0x11d, "SpecialAirNTurn"),
    (0x11e, "SpecialAirNCopy"),
    (0x11f, "CopyLinkSpecialN"),
    (0x120, "CopyLinkSpecialNGet"),
    (0x121, "CopyLinkSpecialNEmpty"),
    (0x122, "CopyLinkSpecialAirN"),
    (0x123, "CopyLinkSpecialAirNReturn"),
    (0x124, "CopyLinkSpecialAirNEmpty"),
    (0x125, "CopyPurinSpecialN"),
    (0x126, "CopyPurinSpecialAirN"),
    (0x127, "CopyCaptainSpecialN"),
    (0x128, "CopyCaptainSpecialAirN"),
    (0x129, "CopyYoshiSpecialN"),
    (0x12a, "CopyYoshiSpecialNCatch"),
    (0x12b, "CopyYoshiSpecialNRelease"),
    (0x12c, "CopyYoshiSpecialAirN"),
    (0x12d, "CopyYoshiSpecialAirNCatch"),
    (0x12e, "CopyYoshiSpecialAirNRelease"),
];

// --- Character predicates & grouping ---

#[must_use]
pub const fn is_na_original_12(id: u8) -> bool {
    id <= 0x0b
}

#[must_use]
pub const fn is_jp_original_12(id: u8) -> bool {
    matches!(
        id,
        CharacterId::MARIO_JP
            | CharacterId::FOX_JP
            | CharacterId::DK_JP
            | CharacterId::SAMUS_JP
            | CharacterId::LUIGI_JP
            | CharacterId::LINK_JP
            | CharacterId::YOSHI_JP
            | CharacterId::FALCON_JP
            | CharacterId::KIRBY_JP
            | CharacterId::PIKACHU_JP
            | CharacterId::JIGGLYPUFF_JP
            | CharacterId::NESS_JP
    )
}

#[must_use]
pub const fn get_character_group(id: u8) -> CharacterGroup {
    if is_na_original_12(id) {
        CharacterGroup::Na
    } else if is_jp_original_12(id) {
        CharacterGroup::Jp
    } else {
        CharacterGroup::Remix
    }
}

#[must_use]
pub const fn is_mario_character(id: u8) -> bool {
    matches!(
        id,
        CharacterId::MARIO | CharacterId::POLYGON_MARIO | CharacterId::MARIO_JP
    )
}

#[must_use]
pub const fn is_luigi_character(id: u8) -> bool {
    matches!(
        id,
        CharacterId::LUIGI | CharacterId::POLYGON_LUIGI | CharacterId::LUIGI_JP
    )
}

#[must_use]
pub const fn is_fox_character(id: u8) -> bool {
    matches!(
        id,
        CharacterId::FOX | CharacterId::POLYGON_FOX | CharacterId::FOX_JP
    )
}

#[must_use]
pub const fn is_donkey_kong_character(id: u8) -> bool {
    matches!(
        id,
        CharacterId::DONKEY_KONG | CharacterId::POLYGON_DK | CharacterId::DK_JP
    )
}

#[must_use]
pub const fn is_samus_character(id: u8) -> bool {
    matches!(
        id,
        CharacterId::SAMUS
            | CharacterId::POLYGON_SAMUS
            | CharacterId::SAMUS_JP
            | CharacterId::SAMUS_EU
    )
}

#[must_use]
pub const fn is_link_character(id: u8) -> bool {
    matches!(
        id,
        CharacterId::LINK | CharacterId::POLYGON_LINK | CharacterId::LINK_JP | CharacterId::LINK_EU
    )
}

#[must_use]
pub const fn is_yoshi_character(id: u8) -> bool {
    matches!(
        id,
        CharacterId::YOSHI | CharacterId::POLYGON_YOSHI | CharacterId::YOSHI_JP
    )
}

#[must_use]
pub const fn is_captain_falcon_character(id: u8) -> bool {
    matches!(
        id,
        CharacterId::CAPTAIN_FALCON | CharacterId::POLYGON_FALCON | CharacterId::FALCON_JP
    )
}

#[must_use]
pub const fn is_kirby_character(id: u8) -> bool {
    matches!(
        id,
        CharacterId::KIRBY | CharacterId::POLYGON_KIRBY | CharacterId::KIRBY_JP
    )
}

#[must_use]
pub const fn is_pikachu_character(id: u8) -> bool {
    matches!(
        id,
        CharacterId::PIKACHU
            | CharacterId::POLYGON_PIKACHU
            | CharacterId::PIKACHU_JP
            | CharacterId::PIKACHU_EU
    )
}

#[must_use]
pub const fn is_jigglypuff_character(id: u8) -> bool {
    matches!(
        id,
        CharacterId::JIGGLYPUFF
            | CharacterId::POLYGON_JIGGLYPUFF
            | CharacterId::JIGGLYPUFF_JP
            | CharacterId::JIGGLYPUFF_EU
    )
}

#[must_use]
pub const fn is_ness_character(id: u8) -> bool {
    matches!(
        id,
        CharacterId::NESS | CharacterId::POLYGON_NESS | CharacterId::NESS_JP
    )
}

/// Maps any character ID to one of the original 12 moveset families, or `None`
/// for Remix-added unique characters (`Dr. Mario`, `Bowser`, `Giant DK`, etc.).
#[must_use]
pub const fn get_character_family(id: u8) -> Option<CharacterFamily> {
    if is_mario_character(id) {
        Some(CharacterFamily::Mario)
    } else if is_luigi_character(id) {
        Some(CharacterFamily::Luigi)
    } else if is_fox_character(id) {
        Some(CharacterFamily::Fox)
    } else if is_donkey_kong_character(id) {
        Some(CharacterFamily::DonkeyKong)
    } else if is_samus_character(id) {
        Some(CharacterFamily::Samus)
    } else if is_link_character(id) {
        Some(CharacterFamily::Link)
    } else if is_yoshi_character(id) {
        Some(CharacterFamily::Yoshi)
    } else if is_captain_falcon_character(id) {
        Some(CharacterFamily::CaptainFalcon)
    } else if is_kirby_character(id) {
        Some(CharacterFamily::Kirby)
    } else if is_pikachu_character(id) {
        Some(CharacterFamily::Pikachu)
    } else if is_jigglypuff_character(id) {
        Some(CharacterFamily::Jigglypuff)
    } else if is_ness_character(id) {
        Some(CharacterFamily::Ness)
    } else {
        None
    }
}

/// Returns the verified character-specific (`>= 0x0DC`) action state name table
/// for one of the original 12 movesets (including Polygon/JP/EU variants), or `None`.
#[must_use]
pub const fn get_character_action_state_names(
    character_id: u8,
) -> Option<&'static [(u16, &'static str)]> {
    match get_character_family(character_id) {
        Some(CharacterFamily::Mario | CharacterFamily::Luigi) => {
            Some(MARIO_LUIGI_ACTION_STATE_NAMES)
        }
        Some(CharacterFamily::Fox) => Some(FOX_ACTION_STATE_NAMES),
        Some(CharacterFamily::DonkeyKong) => Some(DONKEY_KONG_ACTION_STATE_NAMES),
        Some(CharacterFamily::Samus) => Some(SAMUS_ACTION_STATE_NAMES),
        Some(CharacterFamily::Link) => Some(LINK_ACTION_STATE_NAMES),
        Some(CharacterFamily::Yoshi) => Some(YOSHI_ACTION_STATE_NAMES),
        Some(CharacterFamily::CaptainFalcon) => Some(CAPTAIN_FALCON_ACTION_STATE_NAMES),
        Some(CharacterFamily::Kirby) => Some(KIRBY_ACTION_STATE_NAMES),
        Some(CharacterFamily::Pikachu) => Some(PIKACHU_ACTION_STATE_NAMES),
        Some(CharacterFamily::Jigglypuff) => Some(JIGGLYPUFF_ACTION_STATE_NAMES),
        Some(CharacterFamily::Ness) => Some(NESS_ACTION_STATE_NAMES),
        None => None,
    }
}

fn lookup_u8(table: &[(u8, &'static str)], id: u8) -> Option<&'static str> {
    table
        .binary_search_by_key(&id, |&(k, _)| k)
        .ok()
        .map(|idx| table[idx].1)
}

fn lookup_u16(table: &[(u16, &'static str)], id: u16) -> Option<&'static str> {
    table
        .binary_search_by_key(&id, |&(k, _)| k)
        .ok()
        .map(|idx| table[idx].1)
}

/// Returns the display name for `character_id` in `lang` (falling back to `"Character 0x..."`).
///
/// Uses the Smash Remix 2.0.0/2.0.1 numbering. For `SmashRemix1.5.2`, where polygon IDs
/// `0x48..=0x59` are shifted five earlier than 2.0.x (`docs/RMGR_SPEC.md` §8.1), use
/// [`get_character_name_for_rom`] or [`GameDefinitions::get_character_name`].
#[must_use]
pub fn get_character_name(id: u8, lang: Language) -> Cow<'static, str> {
    let table = match lang {
        Language::En => CHARACTER_NAMES,
        Language::Ja => CHARACTER_NAMES_JA,
    };
    if let Some(name) = lookup_u8(table, id) {
        Cow::Borrowed(name)
    } else {
        unknown_character_name(id, lang)
    }
}

fn unknown_character_name(id: u8, lang: Language) -> Cow<'static, str> {
    match lang {
        Language::En => Cow::Owned(format!("Character 0x{id:x}")),
        Language::Ja => Cow::Owned(format!("キャラクター 0x{id:x}")),
    }
}

/// Returns the display name for `character_id` in `lang`, applying the `SmashRemix1.5.2`
/// character numbering (`0x48..=0x59` mapped to `0x4D..=0x5E`, `0x5A..=0x60` unknown;
/// `docs/RMGR_SPEC.md` §8.1) when `good_name` is `Some(GoodName::SMASH_REMIX_1_5_2)`.
#[must_use]
pub fn get_character_name_for_rom(
    id: u8,
    lang: Language,
    good_name: Option<&str>,
) -> Cow<'static, str> {
    if good_name == Some(GoodName::SMASH_REMIX_1_5_2) {
        if id >= 0x5a {
            return unknown_character_name(id, lang);
        }
        if id >= 0x48 {
            return get_character_name(id + 5, lang);
        }
    }
    get_character_name(id, lang)
}

fn is_te_good_name(good_name: Option<&str>) -> bool {
    matches!(
        good_name,
        Some(GoodName::TE_19XX_1_6 | GoodName::TE_19XXJ_1_1)
    )
}

fn lookup_stage_name_en(id: u8, good_name: Option<&str>) -> Option<&'static str> {
    if id == StageId::DUEL_ZONE && is_te_good_name(good_name) {
        return Some("Battlefield");
    }
    if good_name == Some(GoodName::SMASH_REMIX_1_5_2) {
        if id >= 0xc8 {
            return None;
        }
        match id {
            0x5d => return Some("Corneria City"),
            0x5f => return Some("Osohe Castle"),
            0x74 => return Some("Zebes DL"),
            0x79 => return Some("Zebes Ω"),
            _ => {}
        }
    } else if good_name == Some(GoodName::SMASH_REMIX_2_0_0) && id >= 0xd7 {
        return None;
    }
    lookup_u8(STAGE_NAMES, id)
}

/// Returns the display name for `stage_id` in `lang`, scoped to `good_name`.
///
/// Applies build-specific stage overrides verified against Smash Remix `src/Stages.asm`:
/// - `19XX TE 1.6` / `19XXTEJ 1.1`: stage `0x0E` is `"Battlefield"` / `"戦場"`.
/// - `SmashRemix2.0.0`: stage `0xD7` (`"Autumn How to Play"`, added in 2.0.1) is unknown.
/// - `SmashRemix1.5.2`: stages `0xC8..=0xD7` (added in 2.0.0+) are unknown, and stages
///   `0x5D` (`"Corneria City"`), `0x5F` (`"Osohe Castle"`), `0x74` (`"Zebes DL"`), and
///   `0x79` (`"Zebes Ω"`) use their 1.5.2 display names.
///
/// For [`Language::Ja`], returns the Japanese translation when available, falling back
/// to the build-scoped English stage name before `"ステージ 0x..."` for unknown IDs.
#[must_use]
pub fn get_stage_name(id: u8, lang: Language, good_name: Option<&str>) -> Cow<'static, str> {
    if id == StageId::DUEL_ZONE && is_te_good_name(good_name) {
        return Cow::Borrowed(match lang {
            Language::En => "Battlefield",
            Language::Ja => "戦場",
        });
    }
    match lang {
        Language::En => {
            if let Some(name) = lookup_stage_name_en(id, good_name) {
                Cow::Borrowed(name)
            } else {
                Cow::Owned(format!("Stage 0x{id:x}"))
            }
        }
        Language::Ja => {
            if let Some(en_name) = lookup_stage_name_en(id, good_name) {
                if let Some(ja_name) = lookup_u8(STAGE_NAMES_JA, id) {
                    Cow::Borrowed(ja_name)
                } else {
                    Cow::Borrowed(en_name)
                }
            } else {
                Cow::Owned(format!("ステージ 0x{id:x}"))
            }
        }
    }
}

/// Returns the display name for `action_state_id` in `lang`.
///
/// When `id >= 0x0DC` and `character_id` maps to one of the original 12 moveset
/// families, resolves the character-specific English state name if known.
#[must_use]
pub fn get_action_state_name(
    id: u16,
    lang: Language,
    character_id: Option<u8>,
) -> Cow<'static, str> {
    if id >= 0x0dc {
        if let Some(cid) = character_id {
            if let Some(table) = get_character_action_state_names(cid) {
                if let Some(name) = lookup_u16(table, id) {
                    return Cow::Borrowed(name);
                }
            }
        }
    }

    let table = match lang {
        Language::En => ACTION_STATE_NAMES,
        Language::Ja => ACTION_STATE_NAMES_JA,
    };
    if let Some(name) = lookup_u16(table, id) {
        return Cow::Borrowed(name);
    }
    if (ActionStateId::FTILT_1..=ActionStateId::FTILT_5).contains(&id) {
        return Cow::Borrowed(match lang {
            Language::En => "FTilt",
            Language::Ja => "横強",
        });
    }
    if (ActionStateId::FSMASH_1..=ActionStateId::FSMASH_5).contains(&id) {
        return Cow::Borrowed(match lang {
            Language::En => "FSmash",
            Language::Ja => "横スマ",
        });
    }
    if id >= 0x0dc {
        return match lang {
            Language::En => Cow::Owned(format!("Special 0x{id:x}")),
            Language::Ja => Cow::Owned(format!("必殺技 0x{id:x}")),
        };
    }
    match lang {
        Language::En => Cow::Owned(format!("State 0x{id:x}")),
        Language::Ja => Cow::Owned(format!("状態 0x{id:x}")),
    }
}

// --- Action state classification predicates ---

const fn is_multi_jump_character_state_name(name: &str) -> bool {
    matches!(
        name.as_bytes(),
        b"JumpAerialF1" | b"JumpAerialF2" | b"JumpAerialF3" | b"JumpAerialF4" | b"JumpAerialF5"
    )
}

const fn is_non_attack_character_state_name(name: &str) -> bool {
    matches!(
        name.as_bytes(),
        b"AppearR"
            | b"AppearL"
            | b"AppearRStart"
            | b"AppearLStart"
            | b"AppearWait"
            | b"AppearREnd"
            | b"AppearLEnd"
            | b"JumpAerialF1"
            | b"JumpAerialF2"
            | b"JumpAerialF3"
            | b"JumpAerialF4"
            | b"JumpAerialF5"
    )
}

/// True for blast-zone KO and screen-KO states (`0x000..=0x004`).
#[must_use]
pub const fn is_dead_state(id: u16) -> bool {
    matches!(
        id,
        ActionStateId::DEAD_D
            | ActionStateId::DEAD_S
            | ActionStateId::DEAD_U
            | ActionStateId::SCREEN_KO
            | ActionStateId::SCREEN_KO_WAIT
    )
}

/// True for match-entry and revival-platform states (`0x005`, `0x007..=0x009`).
#[must_use]
pub const fn is_respawn_state(id: u16) -> bool {
    matches!(
        id,
        ActionStateId::ENTRY
            | ActionStateId::REVIVE_1
            | ActionStateId::REVIVE_2
            | ActionStateId::REVIVE_WAIT
    )
}

/// True if `id` is either a dead/KO state or a spawn/respawn state.
#[must_use]
pub const fn is_dead_or_respawning_state(id: u16) -> bool {
    is_dead_state(id) || is_respawn_state(id)
}

/// True for crouching states (`0x01C..=0x01E`).
#[must_use]
pub const fn is_crouch_state(id: u16) -> bool {
    matches!(
        id,
        ActionStateId::CROUCH | ActionStateId::CROUCH_IDLE | ActionStateId::CROUCH_END
    )
}

/// True for grounded jump-squat states (`0x014..=0x015`).
#[must_use]
pub const fn is_jump_squat_state(id: u16) -> bool {
    matches!(
        id,
        ActionStateId::JUMP_SQUAT | ActionStateId::SHIELD_JUMP_SQUAT
    )
}

/// True for jump-squat and jump states (`0x014..=0x019`), plus Kirby and
/// Jigglypuff midair multi-jumps (`0x0DF..=0x0E3`) when `character_id` is given.
#[must_use]
pub fn is_jump_state(id: u16, character_id: Option<u8>) -> bool {
    if matches!(
        id,
        ActionStateId::JUMP_SQUAT
            | ActionStateId::SHIELD_JUMP_SQUAT
            | ActionStateId::JUMP_F
            | ActionStateId::JUMP_B
            | ActionStateId::JUMP_AERIAL_F
            | ActionStateId::JUMP_AERIAL_B
    ) {
        return true;
    }
    if id >= 0x0dc {
        if let Some(cid) = character_id {
            if let Some(table) = get_character_action_state_names(cid) {
                if let Some(name) = lookup_u16(table, id) {
                    return is_multi_jump_character_state_name(name);
                }
            }
        }
    }
    false
}

/// True for standard ground/aerial attacks (`0x0BE..=0x0D5`), grabs
/// (`0x0A6..=0x0A8`), and character-specific states (`>= 0x0DC`), excluding
/// verified non-attack `>= 0x0DC` states (`Appear*` and Kirby/Jigglypuff
/// `JumpAerialF1..5`) when `character_id` is provided.
#[must_use]
pub fn is_attack_state(id: u16, character_id: Option<u8>) -> bool {
    if (ActionStateId::JAB_1..=ActionStateId::DAIR).contains(&id) {
        return true;
    }
    if is_grab_state(id) {
        return true;
    }
    if id >= 0x0dc {
        if let Some(cid) = character_id {
            if let Some(table) = get_character_action_state_names(cid) {
                if let Some(name) = lookup_u16(table, id) {
                    if is_non_attack_character_state_name(name) {
                        return false;
                    }
                }
            }
        }
        return true;
    }
    false
}

/// True for all landing states (`0x01F`, `0x020`, `0x03B`, `0x0D6..=0x0DB`).
#[must_use]
pub const fn is_landing_state(id: u16) -> bool {
    id == ActionStateId::LANDING_LIGHT || is_heavy_landing_state(id)
}

/// True for heavy/special/aerial landing-lag states (`0x020`, `0x03B`, `0x0D6..=0x0DB`).
#[must_use]
pub const fn is_heavy_landing_state(id: u16) -> bool {
    id == ActionStateId::LANDING_HEAVY
        || id == ActionStateId::LANDING_SPECIAL
        || (id >= ActionStateId::LANDING_AIR_N && id <= ActionStateId::LANDING_AIR_X)
}

/// True for hitstun/damage/tumble states (`0x025..=0x039`).
#[must_use]
pub const fn is_damage_state(id: u16) -> bool {
    id >= ActionStateId::DAMAGE_HIGH_1 && id <= ActionStateId::TUMBLE
}

/// True for electric damage states (`0x031..=0x032`).
#[must_use]
pub const fn is_electric_hit_state(id: u16) -> bool {
    matches!(
        id,
        ActionStateId::DAMAGE_ELEC_1 | ActionStateId::DAMAGE_ELEC_2
    )
}

/// True for knockback-fly and tumble states (`0x033..=0x037`, `0x039`).
#[must_use]
pub const fn is_tumble_state(id: u16) -> bool {
    (id >= ActionStateId::DAMAGE_FLY_HIGH && id <= ActionStateId::DAMAGE_FLY_ROLL)
        || id == ActionStateId::TUMBLE
}

/// True for hard surface-bounce states (`DownBoundD`, `DownBoundU`,
/// `ShieldBreakDownBound`, `WallBounce`, `CeilingBonk`).
#[must_use]
pub const fn is_down_bound_state(id: u16) -> bool {
    matches!(
        id,
        ActionStateId::DOWN_BOUND_D
            | ActionStateId::DOWN_BOUND_U
            | ActionStateId::SHIELD_BREAK_DOWN_BOUND
            | ActionStateId::WALL_BOUNCE
            | ActionStateId::CEILING_BONK
    )
}

/// True for knocked-down ground-bounce and prone-wait states (`0x043..=0x046`).
#[must_use]
pub const fn is_prone_state(id: u16) -> bool {
    matches!(
        id,
        ActionStateId::DOWN_BOUND_D
            | ActionStateId::DOWN_BOUND_U
            | ActionStateId::DOWN_WAIT_D
            | ActionStateId::DOWN_WAIT_U
    )
}

/// True for all knockdown, missed-tech, neutral getup, getup roll, and getup
/// attack states (`0x043..=0x048`, `0x04B..=0x050`), excluding tech states.
#[must_use]
pub const fn is_down_state(id: u16) -> bool {
    (id >= ActionStateId::DOWN_BOUND_D && id <= ActionStateId::DOWN_STAND_U)
        || (id >= ActionStateId::DOWN_FORWARD_D && id <= ActionStateId::DOWN_ATTACK_U)
}

/// True for directional tech rolls (`0x049..=0x04A`: `TechF`, `TechB`).
#[must_use]
pub const fn is_tech_roll_state(id: u16) -> bool {
    matches!(id, ActionStateId::TECH_F | ActionStateId::TECH_B)
}

/// True for all ground tech states (`0x049`, `0x04A`, `0x051`).
#[must_use]
pub const fn is_tech_state(id: u16) -> bool {
    matches!(
        id,
        ActionStateId::TECH_F | ActionStateId::TECH_B | ActionStateId::TECH
    )
}

/// True for knockdown getup attack states (`0x04F..=0x050`).
#[must_use]
pub const fn is_get_up_attack_state(id: u16) -> bool {
    matches!(
        id,
        ActionStateId::DOWN_ATTACK_D | ActionStateId::DOWN_ATTACK_U
    )
}

/// True for shield rolls (`0x09C..=0x09D`), tech rolls (`0x049..=0x04A`),
/// knockdown getup rolls (`0x04B..=0x04E`), and ledge escape rolls (`0x060..=0x063`).
#[must_use]
pub const fn is_roll_state(id: u16) -> bool {
    matches!(
        id,
        ActionStateId::ROLL_F
            | ActionStateId::ROLL_B
            | ActionStateId::TECH_F
            | ActionStateId::TECH_B
    ) || (id >= ActionStateId::DOWN_FORWARD_D && id <= ActionStateId::DOWN_BACK_U)
        || (id >= ActionStateId::CLIFF_ESCAPE_QUICK && id <= ActionStateId::CLIFF_ESCAPE_SLOW_2)
}

/// True for forward-moving rolls (`RollF`, `TechF`, `DownForwardD/U`, and `CliffEscape*`).
#[must_use]
pub const fn is_roll_forward_state(id: u16) -> bool {
    matches!(
        id,
        ActionStateId::ROLL_F
            | ActionStateId::TECH_F
            | ActionStateId::DOWN_FORWARD_D
            | ActionStateId::DOWN_FORWARD_U
    ) || (id >= ActionStateId::CLIFF_ESCAPE_QUICK && id <= ActionStateId::CLIFF_ESCAPE_SLOW_2)
}

/// True for ledge catch and hang-wait states (`0x054..=0x055`).
#[must_use]
pub const fn is_ledge_grab_state(id: u16) -> bool {
    matches!(id, ActionStateId::CLIFF_CATCH | ActionStateId::CLIFF_WAIT)
}

/// True for the captured/held/egg-encased/thrown state range (`0x0AB..=0x0BC`).
#[must_use]
pub const fn is_capture_state(id: u16) -> bool {
    id >= ActionStateId::CAPTURE_PULLED && id <= 0x0bc
}

/// True for active shield states (`0x098..=0x09B`).
#[must_use]
pub const fn is_shield_state(id: u16) -> bool {
    matches!(
        id,
        ActionStateId::SHIELD_ON
            | ActionStateId::SHIELD
            | ActionStateId::SHIELD_OFF
            | ActionStateId::SHIELD_STUN
    )
}

/// True for shield stun (`0x09B`).
#[must_use]
pub const fn is_shield_stun_state(id: u16) -> bool {
    id == ActionStateId::SHIELD_STUN
}

/// True for shield-break and dizzy states (`0x09E..=0x0A2`).
#[must_use]
pub const fn is_shield_break_state(id: u16) -> bool {
    matches!(
        id,
        ActionStateId::SHIELD_BREAK_FLY
            | ActionStateId::SHIELD_BREAK_FALL
            | ActionStateId::SHIELD_BREAK_DOWN_BOUND
            | ActionStateId::SHIELD_BREAK_STAND
            | ActionStateId::FURA_FURA
    )
}

/// True for grab attempt/hold states (`0x0A6..=0x0A8`).
#[must_use]
pub const fn is_grab_state(id: u16) -> bool {
    matches!(
        id,
        ActionStateId::GRAB | ActionStateId::GRAB_PULL | ActionStateId::GRAB_WAIT
    )
}

/// True for all ledge/cliff states (`0x054..=0x063`).
#[must_use]
pub const fn is_ledge_state(id: u16) -> bool {
    id >= 0x054 && id <= 0x063
}

/// `GoodName`-scoped definitions bundle matching `getGameDefinitions` in `rmgr-ts`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameDefinitions {
    pub good_name: String,
    te_stage_names: bool,
}

impl GameDefinitions {
    /// Returns character name in `lang`, reflecting `SmashRemix1.5.2`'s shifted polygon IDs (`0x48..=0x59`).
    #[must_use]
    pub fn get_character_name(&self, id: u8, lang: Language) -> Cow<'static, str> {
        get_character_name_for_rom(id, lang, Some(&self.good_name))
    }

    /// Returns stage name in `lang`, scoped to `self.good_name` (19XXTE `0x0E`
    /// `"Battlefield"` override and `SmashRemix2.0.0` / `SmashRemix1.5.2` stage differences).
    #[must_use]
    pub fn get_stage_name(&self, id: u8, lang: Language) -> Cow<'static, str> {
        get_stage_name(id, lang, Some(&self.good_name))
    }

    /// Returns action state name in `lang`, optionally resolving character-specific `>= 0x0DC` states.
    #[must_use]
    pub fn get_action_state_name(
        &self,
        id: u16,
        lang: Language,
        character_id: Option<u8>,
    ) -> Cow<'static, str> {
        get_action_state_name(id, lang, character_id)
    }

    /// Returns whether this build uses 19XXTE's Battlefield stage override at `0x0E`.
    #[must_use]
    pub const fn uses_19xxte_stage_names(&self) -> bool {
        self.te_stage_names
    }
}

/// Returns [`GameDefinitions`] scoped to `good_name` (defaulting to `SmashRemix2.0.1`).
#[must_use]
pub fn get_game_definitions(good_name: Option<&str>) -> GameDefinitions {
    let name = match good_name {
        Some(s) if !s.trim().is_empty() => s.to_string(),
        _ => GoodName::SMASH_REMIX_2_0_1.to_string(),
    };
    let te_stage_names = is_te_good_name(Some(&name));
    GameDefinitions {
        good_name: name,
        te_stage_names,
    }
}

// --- Item / Weapon kinds (`docs/RMGR_SPEC.md` §8.6) ---

/// `ItemUpdate.link_id` wire values.
#[derive(Debug, Clone, Copy)]
pub struct ItemLinkId;

impl ItemLinkId {
    pub const ITEM: u8 = 4;
    pub const WEAPON: u8 = 5;
}

/// Free-flying character special-move projectile kinds (`ItemUpdate.link_id == ItemLinkId::WEAPON`).
#[derive(Debug, Clone, Copy)]
pub struct WPKind;

impl WPKind {
    pub const FIREBALL: i32 = 0x00;
    pub const BLASTER: i32 = 0x01;
    pub const CHARGE_SHOT: i32 = 0x02;
    pub const SAMUS_BOMB: i32 = 0x03;
    pub const CUTTER: i32 = 0x04;
    pub const EGG_THROW: i32 = 0x05;
    pub const YOSHI_STAR: i32 = 0x06;
    pub const BOOMERANG: i32 = 0x07;
    pub const SPIN_ATTACK: i32 = 0x08;
    pub const THUNDER_JOLT_AIR: i32 = 0x09;
    pub const THUNDER_JOLT_GROUND: i32 = 0x0a;
    pub const THUNDER_HEAD: i32 = 0x0b;
    pub const THUNDER_TRAIL: i32 = 0x0c;
    pub const PK_FIRE: i32 = 0x0d;
    pub const PK_THUNDER_HEAD: i32 = 0x0e;
    pub const PK_THUNDER_TRAIL: i32 = 0x0f;
    pub const BULLET_NORMAL: i32 = 0x10;
    pub const BULLET_HARD: i32 = 0x11;
    pub const ARWING_LASER_2D: i32 = 0x12;
    pub const ARWING_LASER_3D: i32 = 0x13;
    pub const L_GUN_AMMO: i32 = 0x14;
    pub const F_FLOWER_FLAME: i32 = 0x15;
    pub const STAR_ROD_STAR: i32 = 0x16;
}

/// Thrown/spawned items, stage hazard objects, and fighter-held items (`ItemUpdate.link_id == ItemLinkId::ITEM`).
#[derive(Debug, Clone, Copy)]
pub struct ITKind;

impl ITKind {
    pub const CRATE: i32 = 0x00;
    pub const BARREL: i32 = 0x01;
    pub const CAPSULE: i32 = 0x02;
    pub const EGG: i32 = 0x03;
    pub const MAXIM_TOMATO: i32 = 0x04;
    pub const HEART: i32 = 0x05;
    pub const STAR: i32 = 0x06;
    pub const BEAM_SWORD: i32 = 0x07;
    pub const HOME_RUN_BAT: i32 = 0x08;
    pub const FAN: i32 = 0x09;
    pub const STAR_ROD: i32 = 0x0a;
    pub const RAY_GUN: i32 = 0x0b;
    pub const FIRE_FLOWER: i32 = 0x0c;
    pub const HAMMER: i32 = 0x0d;
    pub const MOTION_SENSOR_BOMB: i32 = 0x0e;
    pub const BOB_OMB: i32 = 0x0f;
    pub const BUMPER: i32 = 0x10;
    pub const GREEN_SHELL: i32 = 0x11;
    pub const RED_SHELL: i32 = 0x12;
    pub const POKEBALL: i32 = 0x13;
    pub const PK_FIRE_PILLAR: i32 = 0x14;
    pub const BOMB: i32 = 0x15;
    pub const POW_BLOCK: i32 = 0x16;
    pub const STAGE_BUMPER: i32 = 0x17;
    pub const PIRANHA_PLANT: i32 = 0x18;
    pub const TARGET: i32 = 0x19;
    pub const RTTF_BOMB: i32 = 0x1a;
    pub const STAGE_CHANSEY: i32 = 0x1b;
    pub const ELECTRODE: i32 = 0x1c;
    pub const CHARMANDER: i32 = 0x1d;
    pub const VENUSAUR: i32 = 0x1e;
    pub const PORYGON: i32 = 0x1f;
    pub const ONIX: i32 = 0x20;
    pub const SNORLAX: i32 = 0x21;
    pub const GOLDEEN: i32 = 0x22;
    pub const MEOWTH: i32 = 0x23;
    pub const CHARIZARD: i32 = 0x24;
    pub const BEEDRILL: i32 = 0x25;
    pub const BLASTOISE: i32 = 0x26;
    pub const CHANSEY: i32 = 0x27;
    pub const STARMIE: i32 = 0x28;
    pub const HITMONLEE: i32 = 0x29;
    pub const KOFFING: i32 = 0x2a;
    pub const CLEFAIRY: i32 = 0x2b;
    pub const MEW: i32 = 0x2c;
    /// Bowser's Castle stadium bomb.
    pub const BOWSER_BOMB: i32 = 0x011a;
}

/// English weapon kind names (`(kind, name)` pairs).
pub const WP_KIND_NAMES: &[(i32, &str)] = &[
    (0x00, "Fireball"),
    (0x01, "Blaster"),
    (0x02, "ChargeShot"),
    (0x03, "SamusBomb"),
    (0x04, "Cutter"),
    (0x05, "EggThrow"),
    (0x06, "YoshiStar"),
    (0x07, "Boomerang"),
    (0x08, "SpinAttack"),
    (0x09, "ThunderJoltAir"),
    (0x0a, "ThunderJoltGround"),
    (0x0b, "ThunderHead"),
    (0x0c, "ThunderTrail"),
    (0x0d, "PKFire"),
    (0x0e, "PKThunderHead"),
    (0x0f, "PKThunderTrail"),
    (0x10, "BulletNormal"),
    (0x11, "BulletHard"),
    (0x12, "ArwingLaser2D"),
    (0x13, "ArwingLaser3D"),
    (0x14, "LGunAmmo"),
    (0x15, "FFlowerFlame"),
    (0x16, "StarRodStar"),
];

/// English item kind names (`(kind, name)` pairs).
pub const IT_KIND_NAMES: &[(i32, &str)] = &[
    (0x00, "Crate"),
    (0x01, "Barrel"),
    (0x02, "Capsule"),
    (0x03, "Egg"),
    (0x04, "MaximTomato"),
    (0x05, "Heart"),
    (0x06, "Star"),
    (0x07, "BeamSword"),
    (0x08, "HomeRunBat"),
    (0x09, "Fan"),
    (0x0a, "StarRod"),
    (0x0b, "RayGun"),
    (0x0c, "FireFlower"),
    (0x0d, "Hammer"),
    (0x0e, "MotionSensorBomb"),
    (0x0f, "BobOmb"),
    (0x10, "Bumper"),
    (0x11, "GreenShell"),
    (0x12, "RedShell"),
    (0x13, "Pokeball"),
    (0x14, "PKFirePillar"),
    (0x15, "Bomb"),
    (0x16, "PowBlock"),
    (0x17, "StageBumper"),
    (0x18, "PiranhaPlant"),
    (0x19, "Target"),
    (0x1a, "RTTFBomb"),
    (0x1b, "StageChansey"),
    (0x1c, "Electrode"),
    (0x1d, "Charmander"),
    (0x1e, "Venusaur"),
    (0x1f, "Porygon"),
    (0x20, "Onix"),
    (0x21, "Snorlax"),
    (0x22, "Goldeen"),
    (0x23, "Meowth"),
    (0x24, "Charizard"),
    (0x25, "Beedrill"),
    (0x26, "Blastoise"),
    (0x27, "Chansey"),
    (0x28, "Starmie"),
    (0x29, "Hitmonlee"),
    (0x2a, "Koffing"),
    (0x2b, "Clefairy"),
    (0x2c, "Mew"),
    (0x011a, "BowserBomb"),
];

/// Returns the human-readable name for an `ItemUpdate`'s `(link_id, kind)` pair.
#[must_use]
pub fn get_item_kind_name(link_id: u8, kind: i32) -> Cow<'static, str> {
    if link_id == ItemLinkId::WEAPON {
        if let Ok(idx) = WP_KIND_NAMES.binary_search_by_key(&kind, |&(k, _)| k) {
            return Cow::Borrowed(WP_KIND_NAMES[idx].1);
        }
        return Cow::Owned(format!("Weapon 0x{kind:x}"));
    }
    if link_id == ItemLinkId::ITEM {
        if let Ok(idx) = IT_KIND_NAMES.binary_search_by_key(&kind, |&(k, _)| k) {
            return Cow::Borrowed(IT_KIND_NAMES[idx].1);
        }
        return Cow::Owned(format!("Item 0x{kind:x}"));
    }
    Cow::Owned(format!("Unknown (linkId 0x{link_id:x}, kind 0x{kind:x})"))
}

// --- Smash Remix Toggles.asm Gameplay/Stage Setting value names ---

fn remix_setting_value_slice(field: &str) -> Option<&'static [&'static str]> {
    match field {
        "hitstun" => Some(&["Normal", "Melee"]),
        "hitlag" => Some(&["Normal", "Japanese", "Melee", "Ultimate", "None"]),
        "di" => Some(&["Normal", "Japanese", "Ultimate"]),
        "japanese_sounds" | "japaneseSounds" => Some(&["Default", "Always", "Never"]),
        "japanese_stun_sleep" | "japaneseStunSleep" => Some(&["Off", "On"]),
        "momentum_slide" | "momentumSlide" => Some(&["Off", "On"]),
        "shield_stun" | "shieldStun" => {
            Some(&["Default", "Japanese", "Melee", "Brawl", "Ultimate"])
        }
        "z_cancel" | "zCancel" => Some(&[
            "Default",
            "Disabled",
            "Melee (7 frames)",
            "Auto",
            "Glide Mode",
        ]),
        "punish_failed_z_cancel" | "punishFailedZCancel" => Some(&[
            "Off",
            "7% Damage",
            "Lava Floor",
            "Shield-Break",
            "Instant K.O.",
            "Force Taunt",
            "Bury",
            "Laugh Track",
            "Egg",
            "Sleep",
            "Trip",
            "Random",
        ]),
        "improved_ai" | "improvedAI" => Some(&["Off", "On"]),
        "tripping" => Some(&["Off", "Low", "High", "\"Brawl\""]),
        "rage" => Some(&["Off", "Ultimate", "Smash 4", "Berserk", "Fatigue"]),
        "footstool_jumping" | "footstoolJumping" => Some(&["Off", "On"]),
        "air_dodging" | "airDodging" => Some(&["Off", "Melee", "Ultimate", "Air Dash"]),
        "jab_locking" | "jabLocking" => Some(&["Off", "On"]),
        "edge_c_jumping" | "edgeCJumping" => Some(&["Off", "On"]),
        "perfect_shielding" | "perfectShielding" => Some(&["Off", "On"]),
        "parrying" => Some(&["Off", "On"]),
        "spot_dodging" | "spotDodging" => Some(&["Off", "On"]),
        "fast_fall_aerials" | "fastFallAerials" => Some(&["Off", "On"]),
        "ledge_trumping" | "ledgeTrumping" => Some(&["Off", "On"]),
        "wall_teching" | "wallTeching" => Some(&["Off", "On"]),
        "charge_smashes" | "chargeSmashes" => Some(&["Off", "On", "Unlimited Charge"]),
        "item_containers" | "itemContainers" => {
            Some(&["Default", "Off", "Never Explode", "Always Explode"])
        }
        "game_speed" | "gameSpeed" => Some(&[
            "1/1", "1.2x", "1.3x", "1.5x", "1.75x", "2.0x", "3.0x", "1/8", "1/4", "1/3", "1/2",
            "2/3", "3/4",
        ]),
        "special_zoom" | "specialZoom" => Some(&["Off", "Match End", "Any KO"]),
        "blastzone_warp" | "blastzoneWarp" => Some(&["Off", "Left/Right", "Top/Bottom", "All"]),
        "single_button_mode" | "singleButtonMode" => Some(&[
            "Off",
            "\"A\"",
            "\"B\"",
            "\"R\"",
            "\"A\"+\"C\"",
            "\"B\"+\"C\"",
            "\"R\"+\"C\"",
        ]),
        "all_items_r_drop_aerial" | "allItemsRDropAerial" => Some(&["Off", "On"]),
        "move_staling" | "moveStaling" => Some(&[
            "Default",
            "Disabled",
            "Lenient",
            "Strict",
            "Wait For It",
            "Reverse",
            "Cheap Shot",
        ]),
        "stopwatch_item" | "stopwatchItem" => Some(&[
            "Default",
            "Slow Always",
            "Fast Always",
            "Backfire Always",
            "Backfire Never",
        ]),
        "stage_select_layout" | "stageSelectLayout" => Some(&["Normal", "Tournament"]),
        "hazard_mode" | "hazardMode" => Some(&["Normal", "Hazards Off", "Movement Off", "All Off"]),
        "whispy_mode" | "whispyMode" => Some(&["Normal", "Japanese", "Super", "Hyper"]),
        "saffron_pokemon_rate" | "saffronPokemonRate" => {
            Some(&["Normal", "Super", "Hyper", "Quick Attack"])
        }
        "pokemon_announcer" | "pokemonAnnouncer" => Some(&["Stadium", "All Stages", "Off"]),
        "dragon_king_hud" | "dragonKingHUD" => Some(&["Dragon King", "All Stages", "Off"]),
        "camera_mode" | "cameraMode" => Some(&["Normal", "Bonus", "Fixed", "Scene"]),
        "yoshi_island_cloud_anims" | "yoshiIslandCloudAnims" => Some(&["Off", "On"]),
        _ => None,
    }
}

fn remix_setting_value_slice_for_rom(
    field: &str,
    good_name: Option<&str>,
) -> Option<&'static [&'static str]> {
    if good_name == Some(GoodName::SMASH_REMIX_2_0_0) {
        match field {
            "japanese_stun_sleep" | "japaneseStunSleep" => return Some(&["Off"]),
            "punish_failed_z_cancel" | "punishFailedZCancel" => {
                return Some(&[
                    "Off",
                    "7% Damage",
                    "Lava Floor",
                    "Shield-Break",
                    "Instant K.O.",
                    "Force Taunt",
                    "Bury",
                    "Laugh Track",
                    "Egg",
                    "Random",
                ]);
            }
            _ => {}
        }
    } else if good_name == Some(GoodName::SMASH_REMIX_1_5_2) {
        match field {
            "hitlag" => return Some(&["Normal", "Japanese", "Melee", "None"]),
            "di" => return Some(&["Normal", "Japanese"]),
            "shield_stun" | "shieldStun" => return Some(&["Default", "Japanese"]),
            "punish_failed_z_cancel" | "punishFailedZCancel" => {
                return Some(&[
                    "Off",
                    "7% Damage",
                    "Lava Floor",
                    "Shield-Break",
                    "Instant K.O.",
                    "Force Taunt",
                    "Bury",
                    "Laugh Track",
                    "Egg",
                    "Random",
                ]);
            }
            "charge_smashes" | "chargeSmashes" => return Some(&["Off", "On"]),
            // Settings absent in 1.5.2 (always 0 in real files; spec §5.1.1)
            "japanese_stun_sleep"
            | "japaneseStunSleep"
            | "rage"
            | "parrying"
            | "special_zoom"
            | "specialZoom"
            | "single_button_mode"
            | "singleButtonMode"
            | "all_items_r_drop_aerial"
            | "allItemsRDropAerial" => return Some(&["Off"]),
            "game_speed" | "gameSpeed" => return Some(&["1/1"]),
            "move_staling" | "moveStaling" | "stopwatch_item" | "stopwatchItem" => {
                return Some(&["Default"]);
            }
            _ => {}
        }
    }
    remix_setting_value_slice(field)
}

/// Returns the human-readable name for a `SmashRemix2.0.1` Gameplay/Stage setting value
/// (accepting both Rust snake_case and spec camelCase field names).
///
/// For `SmashRemix2.0.0` or `SmashRemix1.5.2`, where some option values differ
/// (`docs/RMGR_SPEC.md` §5.1.1), use [`get_remix_setting_value_name_for_rom`].
#[must_use]
pub fn get_remix_setting_value_name(field: &str, value: u32) -> Cow<'static, str> {
    get_remix_setting_value_name_for_rom(field, value, None)
}

/// Returns the human-readable name for a Remix Gameplay/Stage setting value scoped to
/// `good_name` (accepting both Rust snake_case and spec camelCase field names;
/// `docs/RMGR_SPEC.md` §5.1.1).
#[must_use]
pub fn get_remix_setting_value_name_for_rom(
    field: &str,
    value: u32,
    good_name: Option<&str>,
) -> Cow<'static, str> {
    if let Some(names) = remix_setting_value_slice_for_rom(field, good_name) {
        if let Ok(idx) = usize::try_from(value) {
            if let Some(&name) = names.get(idx) {
                return Cow::Borrowed(name);
            }
        }
    }
    Cow::Owned(format!("{field} {value}"))
}
