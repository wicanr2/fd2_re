//! HD 撞擊音效的清冊載入器（Go `modern_hd_physical_sfx.go`）。Go 在載入時解碼成 PCM；Rust 保存核對過的 Ogg 位元組
//! （KNOWN_DIFFERENCES `physical-sfx-encoded`），所以這裡驗標頭、時間上限、清冊契約與群組完整性。

use std::path::PathBuf;

use super::*;
use crate::test_support::temp_dir;

/// 單頁的假 Ogg：只有識別標頭，足夠通過載入器的標頭與長度檢查。
fn ogg(granule: u64, rate: u32, channels: u8, version: u32) -> Vec<u8> {
    let mut body = b"\x01vorbis".to_vec();
    body.extend_from_slice(&version.to_le_bytes());
    body.push(channels);
    body.extend_from_slice(&rate.to_le_bytes());
    body.resize(40, 0);
    let mut page = b"OggS".to_vec();
    page.extend_from_slice(&[0, 6]);
    page.extend_from_slice(&granule.to_le_bytes());
    page.extend_from_slice(&[0; 12]);
    page.push(1);
    page.push(body.len() as u8);
    page.extend_from_slice(&body);
    page
}

#[test]
fn impact_cues_and_digest_follow_the_catalog_contract() {
    for (bank, cue) in [(49, 1), (49, 3), (49, 4), (49, 5), (53, 2)] {
        assert!(modern_physical_impact_cue(bank, cue), "{bank}/{cue}");
    }
    for (bank, cue) in [(49, 0), (49, 2), (49, 6), (53, 1), (53, 3), (50, 1), (0, 0)] {
        assert!(!modern_physical_impact_cue(bank, cue), "{bank}/{cue}");
    }
    let raw = b"hello";
    assert!(modern_physical_sfx_digest(raw, &sha256_hex(raw)));
    assert!(!modern_physical_sfx_digest(raw, &sha256_hex(b"other")));
    assert!(!modern_physical_sfx_digest(raw, "abc"), "digest must be a full SHA-256");
}

#[test]
fn ogg_header_and_duration_are_checked_like_the_decoder() {
    let good = ogg(48000, 48000, 1, 0);
    assert_eq!(decode_modern_physical_sfx(&good, 48000, 1).unwrap(), good);
    // 2 秒是上限：44100 * 4 * 2 位元組。
    assert!(decode_modern_physical_sfx(&ogg(96000, 48000, 1, 0), 48000, 1).is_ok());
    for (what, raw, rate, channels) in [
        ("too long", ogg(96100, 48000, 1, 0), 48000, 1),
        ("no samples", ogg(0, 48000, 1, 0), 48000, 1),
        ("no valid granule", ogg(u64::MAX, 48000, 1, 0), 48000, 1),
        ("version", ogg(48000, 48000, 1, 1), 48000, 1),
        ("stream channels", ogg(48000, 48000, 2, 0), 48000, 1),
        ("stream rate", ogg(48000, 44100, 1, 0), 48000, 1),
        ("asset rate", ogg(48000, 44100, 1, 0), 44100, 1),
        ("asset channels", ogg(48000, 48000, 2, 0), 48000, 2),
        ("short", b"OggS".to_vec(), 48000, 1),
    ] {
        assert!(decode_modern_physical_sfx(&raw, rate, channels).is_err(), "{what}");
    }
    let mut not_ogg = ogg(48000, 48000, 1, 0);
    not_ogg[0] = b'X';
    assert!(decode_modern_physical_sfx(&not_ogg, 48000, 1).is_err());
    let mut no_identifier = ogg(48000, 48000, 1, 0);
    no_identifier[28] = 2; // \x01vorbis 變成 \x02vorbis
    assert!(decode_modern_physical_sfx(&no_identifier, 48000, 1).is_err());
    let mut trailing = ogg(48000, 48000, 1, 0);
    trailing.extend_from_slice(b"garbage after the last page");
    assert!(decode_modern_physical_sfx(&trailing, 48000, 1).is_err());
    let mut oversized = ogg(48000, 48000, 1, 0);
    oversized.resize((1 << 20) + 1, 0);
    assert!(decode_modern_physical_sfx(&oversized, 48000, 1).is_err());
}

struct SfxFixture {
    root: PathBuf,
    sfx_root: PathBuf,
}

fn sfx_fixture() -> SfxFixture {
    let base = temp_dir("battle-physical-sfx");
    let (root, sfx_root) = (base.join("hd"), base.join("sfx"));
    std::fs::create_dir_all(&root).unwrap();
    for bank in [49, 53] {
        let dir = sfx_root.join(format!("FDOTHER_{bank:03}"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("resource.json"), format!("{{\"bank\":{bank}}}")).unwrap();
    }
    SfxFixture { root, sfx_root }
}

fn sfx_asset(f: &SfxFixture, bank: i64, cues: &[i64], name: &str) -> ModernBattleThemeAsset {
    let raw = ogg(24000 + bank as u64, 48000, 1, 0);
    std::fs::write(f.root.join(name), &raw).unwrap();
    ModernBattleThemeAsset {
        role: MODERN_PHYSICAL_SFX_ROLE.into(),
        status: "runtime_candidate".into(),
        consumer_contract: "physical_impact_ogg_v1".into(),
        source_archive: "FDOTHER.DAT".into(),
        source_resource: bank,
        source_metadata_sha256: sha256_hex(format!("{{\"bank\":{bank}}}").as_bytes()),
        cue_ids: cues.to_vec(),
        file: name.into(),
        sha256: sha256_hex(&raw),
        sample_rate: 48000,
        channels: 1,
        ..Default::default()
    }
}

#[test]
fn impact_group_needs_all_five_cues_and_rejects_bad_contracts() {
    let f = sfx_fixture();
    let blade = sfx_asset(&f, 49, &[1, 3, 4, 5], "blade.ogg");
    let thud = sfx_asset(&f, 53, &[2], "thud.ogg");
    let mut set = BTreeMap::new();
    load_modern_physical_sfx_from(&mut set, &blade, &f.root, &f.sfx_root).unwrap();
    assert_eq!(set.len(), 4);
    assert!(validate_modern_physical_sfx_group(&set).is_err(), "four of five cues accepted");
    load_modern_physical_sfx_from(&mut set, &thud, &f.root, &f.sfx_root).unwrap();
    validate_modern_physical_sfx_group(&set).unwrap();
    assert_eq!(set.len(), 5);
    assert!(validate_modern_physical_sfx_group(&BTreeMap::new()).is_ok(), "no sounds is the faithful theme");
    // 重複的 cue 與清冊以外的 cue。
    let before = set.clone();
    assert!(load_modern_physical_sfx_from(&mut set, &blade, &f.root, &f.sfx_root).is_err());
    assert_eq!(set, before);
    for kind in [
        "role",
        "status",
        "contract",
        "archive",
        "no-cues",
        "extension",
        "path",
        "unsupported-cue",
        "repeated-cue",
        "metadata",
        "file-digest",
        "format",
        "rate",
    ] {
        let mut bad = sfx_asset(&f, 53, &[2], "thud2.ogg");
        match kind {
            "role" => bad.role = "battle_hud_panel".into(),
            "status" => bad.status = "draft".into(),
            "contract" => bad.consumer_contract = "physical_impact_ogg_v2".into(),
            "archive" => bad.source_archive = "FIGANI.DAT".into(),
            "no-cues" => bad.cue_ids.clear(),
            "extension" => bad.file = "thud2.wav".into(),
            "path" => bad.file = "../thud2.ogg".into(),
            "unsupported-cue" => bad.cue_ids = vec![3],
            "repeated-cue" => bad.cue_ids = vec![2, 2],
            "metadata" => bad.source_metadata_sha256 = sha256_hex(b"other"),
            "file-digest" => bad.sha256 = sha256_hex(b"other"),
            "format" => {
                let raw = b"RIFF not an ogg file at all, long enough to pass the size gate........".to_vec();
                std::fs::write(f.root.join("thud2.ogg"), &raw).unwrap();
                bad.sha256 = sha256_hex(&raw);
            }
            _ => bad.sample_rate = 44100,
        }
        let mut fresh = BTreeMap::new();
        assert!(
            load_modern_physical_sfx_from(&mut fresh, &bad, &f.root, &f.sfx_root).is_err(),
            "{kind}: invalid sound accepted"
        );
        assert!(fresh.is_empty(), "{kind}: partial sound published");
    }
}

#[test]
fn physical_sound_prefers_the_registered_hd_sound_and_keeps_the_original_otherwise() {
    let f = sfx_fixture();
    let mut set = ModernStoryPortraitSet::default();
    load_modern_physical_sfx_from(
        &mut set.physical_sfx,
        &sfx_asset(&f, 49, &[1, 3, 4, 5], "blade.ogg"),
        &f.root,
        &f.sfx_root,
    )
    .unwrap();
    let hd = set.physical_sfx[&[49, 1]].clone();
    assert!(!hd.is_empty());
    let original = vec![1u8, 2, 3];
    let mut g = Game::default();
    assert_eq!(g.modern_physical_sound(49, 1, &original), original, "faithful theme keeps the original sound");
    g.modern_story_portraits = Some(set);
    assert_eq!(g.modern_physical_sound(49, 1, &original), hd);
    assert_eq!(g.modern_physical_sound(49, 2, &original), original, "cue without an HD sound");
    assert_eq!(g.modern_physical_sound(53, 2, &original), original, "bank without an HD sound");
    assert!(g.modern_physical_sound(49, 1, &[]).is_empty(), "no original sound means no sound");
}
