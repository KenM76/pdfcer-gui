//! `checks::model_lamp_tiles` — **listing lamps per tile draws the picture
//! every lamp draws**
//!
//! Places `fixtures/floor-lamp-grid.prc` (64 dim lamps just above a floor,
//! each reaching about half a unit) and opens it with *View…*, once as
//! shipped and once with `PDFCER_3D_LAMP_TILES=0`, which leaves the shader
//! visiting every lamp.
//!
//! Oracles, from the `model-view-rendered` line: the shipped picture is
//! drawn on the card with `lamp-tiles` above 0 and no tile listing every
//! lamp (`lamp-tile-most` below 64), so tiles are in use and do cut the
//! work; the forced picture has `lamp-tiles=0`; both light something
//! (`luma` above 0); and the `hash`es are equal, the engine's byte-for-byte
//! contract, wherever the two launches drew the same thing. The view redraws as
//! its window settles and as the bounced light arrives, and a launch can stop at
//! any of those stages, so pictures are paired by size and bounce state. A tile table bound to the wrong unit, read from
//! the wrong scale or carrying the wrong count drops lamps from some tiles
//! and changes the picture.
//!
//! What this cannot see: a lamp's reach ends where its light falls below
//! half an 8-bit level, so its visible spot is far inside its listed reach,
//! and an origin off by a tile or two drops nothing visible. A wrong tile
//! size, an unbound table or a wrong count does.

use crate::checks::driving::repo_fixture;
use crate::checks::model_shadow_sun::open;
use crate::checks::model_view_window::launch_with_model_env;
use crate::checks::{Check, CheckContext};
use crate::error::{Error, Result};
use crate::report::CheckReport;

const MODEL: &str = "floor-lamp-grid.prc";
const METHOD: &str = "Rebuild it with `python fixtures/floor-box.PROVENANCE.py <pdfcer.exe> grid`.";
const LAMPS: usize = 64;
const FIELDS: [&str; 9] = [
    "gpu",
    "gpu-declined",
    "lamp-tiles",
    "lamp-tile-most",
    "luma",
    "hash",
    "w",
    "h",
    "gpu-bounce",
];

/// One picture line's [`FIELDS`]; an absent one reads `-`.
type Picture = [String; FIELDS.len()];

/// See the module documentation.
pub struct LampTilesDrawEveryLamp;

impl Check for LampTilesDrawEveryLamp {
    fn name(&self) -> &'static str {
        "lamp_tiles_draw_every_lamp"
    }

    fn defect(&self) -> &'static str {
        "the 3D viewer's per-tile lamp lists change the picture, or are never used on a model \
         with many short-reach lamps"
    }

    fn run(&self, ctx: &CheckContext) -> CheckReport {
        CheckReport::conclude(self.name(), self.defect(), |report| assess(ctx, report))
    }
}

fn assess(ctx: &CheckContext, report: &mut CheckReport) -> Result<Option<String>> {
    let shipped = match pictures(ctx, report, "lamp-tiles", &[])? {
        Err(failure) => return Ok(Some(failure)),
        Ok(pictures) => pictures,
    };
    let tiled = &shipped[shipped.len() - 1];
    report.note(format!("as shipped {FIELDS:?}: {tiled:?}"));
    let count = |s: &str| s.parse::<usize>().unwrap_or(0);
    if tiled[..2] != ["1", "-"] {
        return Ok(Some(format!(
            "the viewer drew gpu={} declined={}; expected the card.",
            tiled[0], tiled[1]
        )));
    }
    if count(&tiled[2]) == 0 || count(&tiled[3]) >= LAMPS {
        return Ok(Some(format!(
            "★★ {LAMPS} short-reach lamps drew with lamp-tiles={} lamp-tile-most={}: the \
             lamps were not listed per tile.",
            tiled[2], tiled[3]
        )));
    }
    let forced = [("PDFCER_3D_LAMP_TILES", "0".to_owned())];
    let unlisted = match pictures(ctx, report, "lamp-tiles-off", &forced)? {
        Err(failure) => return Ok(Some(failure)),
        Ok(pictures) => pictures,
    };
    let every = &unlisted[unlisted.len() - 1];
    report.note(format!("tiles off {FIELDS:?}: {every:?}"));
    if every[..3] != ["1", "-", "0"] {
        return Ok(Some(format!(
            "`PDFCER_3D_LAMP_TILES=0` drew gpu={} declined={} lamp-tiles={}.",
            every[0], every[1], every[2]
        )));
    }
    let lit = |s: &str| s.parse::<f64>().unwrap_or(0.0) > 0.0;
    if !lit(&every[4]) || !lit(&tiled[4]) {
        return Ok(Some(format!(
            "a picture is black (luma {} tiled, {} every lamp): the lamps light nothing to \
             compare.",
            tiled[4], every[4]
        )));
    }
    let (compared, differing) = compare(&shipped, &unlisted);
    report.note(format!("{compared} matching stage(s) compared"));
    if compared == 0 {
        return Err(Error::new(
            "the two launches never drew the same stage, so there is no pair of pictures to \
             compare.",
        ));
    }
    Ok(differing.map(|(a, b)| {
        format!(
            "★★★ at {}x{} the tiled picture (hash {}, luma {}) is not the picture every lamp \
             draws (hash {}, luma {}).",
            a[6], a[7], a[5], a[4], b[5], b[4]
        )
    }))
}

/// How many of `a`'s pictures have a twin in `b` of the same size and bounce
/// state, and the first pair whose hashes differ.
fn compare<'a>(a: &'a [Picture], b: &'a [Picture]) -> (usize, Option<(&'a Picture, &'a Picture)>) {
    let pairs: Vec<_> = a
        .iter()
        .filter_map(|x| b.iter().find(|y| x[6..] == y[6..]).map(|y| (x, y)))
        .collect();
    let differing = pairs.iter().copied().find(|(x, y)| x[5] != y[5]);
    (pairs.len(), differing)
}

/// Every picture one launch drew, in order and never empty, or why there is none.
fn pictures(
    ctx: &CheckContext,
    report: &mut CheckReport,
    stem: &str,
    env: &[(&str, String)],
) -> Result<std::result::Result<Vec<Picture>, String>> {
    let model = repo_fixture(MODEL, METHOD)?;
    let (session, pointer) =
        launch_with_model_env(ctx, report, stem, &model.to_string_lossy(), env)?;
    if let Some(failure) = open(ctx, &session, &pointer)? {
        return Ok(Err(failure));
    }
    let drawn: Vec<Picture> = session
        .trace()?
        .events("model-view-rendered")
        .map(|l| FIELDS.map(|k| l.get(k).unwrap_or("-").to_owned()))
        .collect();
    Ok(if drawn.is_empty() {
        Err("the viewer drew no picture line.".to_owned())
    } else {
        Ok(drawn)
    })
}

#[cfg(test)]
mod tests {
    use super::{Picture, compare};

    fn drew(hash: &str, h: &str, bounce: &str) -> Picture {
        ["1", "-", "0", "20", "1.9", hash, "502", h, bounce].map(str::to_owned)
    }

    #[test]
    fn launches_that_stop_at_different_stages_still_compare() {
        let a = [drew("aa", "331", "waiting"), drew("bb", "301", "waiting")];
        let b = [
            drew("aa", "331", "waiting"),
            drew("bb", "301", "waiting"),
            drew("cc", "301", "3388"),
        ];
        assert_eq!(compare(&a, &b), (2, None));
    }

    #[test]
    fn a_changed_picture_at_one_stage_is_found() {
        let a = [drew("aa", "331", "waiting"), drew("bb", "301", "3388")];
        let b = [drew("aa", "331", "waiting"), drew("xx", "301", "3388")];
        assert_eq!(compare(&a, &b), (2, Some((&a[1], &b[1]))));
    }

    #[test]
    fn no_shared_stage_compares_nothing() {
        let a = [drew("aa", "331", "waiting")];
        let b = [drew("bb", "301", "3388")];
        assert_eq!(compare(&a, &b), (0, None));
    }
}
