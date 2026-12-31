//! `ui-verify` — the command line.
//!
//! A thin shell over [`ui_verify_core`]: parse arguments, build a
//! [`CheckContext`], run the selected checks in the roster's order, print the
//! report, exit with its code.
//!
//! ## Why the argument parser is hand-written
//!
//! Eighty lines, versus a `clap` dependency. Same reasoning as the rest of the
//! crate's dependency posture (see `Cargo.toml`): this is the tool reached for
//! when the application is misbehaving, and every dependency it carries is one
//! more way for it to fail to build on the day it is most needed. The argument
//! surface here is a dozen flags and it is not going to grow into something
//! that needs subcommands.
//!
//! ## Exit codes
//!
//! | Code | Meaning |
//! |---|---|
//! | 0 | every check that ran passed, and at least one ran |
//! | 1 | a check drove the application and its assertion did not hold |
//! | 2 | the command line itself was wrong |
//! | 3 | nothing failed, but something did not run — an INCOMPLETE run |
//!
//! 3 is non-zero on purpose. CI must not go green on a suite that did not
//! execute. See [`ui_verify_core::report`] for the full argument, and
//! `tools/gates/run-all.sh` for the same three-state model applied to the
//! shell gates.
//!
//! Design and rationale: `docs/modules/ui-verify/main.md`.

mod checks;

use std::path::PathBuf;
use std::process::ExitCode;

use ui_verify_core::check::CheckContext;
use ui_verify_core::coords::DocPoint;
use ui_verify_core::pixels;
use ui_verify_core::profile;
use ui_verify_core::report::RunReport;
use ui_verify_core::sandbox::Sandbox;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("ui-verify: {message}");
            eprintln!();
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// **Refuse to run a harness older than its own sources.**
fn refuse_if_self_is_stale(args: &[String]) -> Result<(), String> {
    if args.iter().any(|a| a == "--allow-stale") {
        return Ok(());
    }
    let roots: Vec<PathBuf> = harness_source_roots()
        .into_iter()
        .filter(|root| root.exists())
        .collect();
    if roots.is_empty() {
        return Ok(());
    }
    let Ok(me) = std::env::current_exe() else {
        return Ok(());
    };
    match ui_verify_core::launch::staleness_complaint_among(&me, &roots) {
        Some(complaint) => Err(format!(
            "{complaint}

★ This is the HARNESS, not the application under test. A stale \
             harness drives the wrong fixtures and asserts on renamed trace keys, so its \
             failures are confident and about the wrong subject."
        )),
        None => Ok(()),
    }
}

/// Every source tree this binary is compiled from. The staleness guard walks
/// each one; `tests/every_check_is_registered.rs` fails when a `tools/ui-verify*`
/// crate is missing here.
fn harness_source_roots() -> Vec<PathBuf> {
    [
        env!("CARGO_MANIFEST_DIR"),
        ui_verify_core::SOURCE_DIR,
        ui_verify_pixels::SOURCE_DIR,
        ui_verify_objects::SOURCE_DIR,
        ui_verify_shell::SOURCE_DIR,
        ui_verify_text::SOURCE_DIR,
        ui_verify_annots::SOURCE_DIR,
        ui_verify_forms::SOURCE_DIR,
        ui_verify_pages::SOURCE_DIR,
        ui_verify_files::SOURCE_DIR,
        ui_verify_view::SOURCE_DIR,
        ui_verify_print::SOURCE_DIR,
        ui_verify_measure::SOURCE_DIR,
        ui_verify_model3d::SOURCE_DIR,
        ui_verify_security::SOURCE_DIR,
        ui_verify_ocr::SOURCE_DIR,
        ui_verify_fonts::SOURCE_DIR,
        ui_verify_navigation::SOURCE_DIR,
        ui_verify_optimize::SOURCE_DIR,
        ui_verify_export::SOURCE_DIR,
        ui_verify_clipboard::SOURCE_DIR,
        ui_verify_prepress::SOURCE_DIR,
    ]
    .into_iter()
    .map(PathBuf::from)
    .collect()
}

/// The first check name registered twice. `--check NAME` selects by name, so
/// a second check under one name would run whenever the first is asked for.
fn first_duplicate(all: &[Box<dyn checks::Check>]) -> Option<&'static str> {
    let mut seen = std::collections::HashSet::new();
    all.iter()
        .map(|c| c.name())
        .find(|name| !seen.insert(*name))
}

/// The flags that answer from the roster without driving anything. `None`
/// when `args` holds none of them.
fn answer_from_roster(args: &[String], all: &[Box<dyn checks::Check>]) -> Option<ExitCode> {
    let has = |flag: &str| args.iter().any(|a| a == flag);
    if has("--list") {
        list(all);
    } else if has("--list-types") {
        for c in all {
            println!("{}\t{}", c.name(), c.type_name());
        }
    } else if has("--list-sources") {
        for root in harness_source_roots() {
            println!("{}", root.display());
        }
    } else {
        return None;
    }
    Some(ExitCode::SUCCESS)
}

fn run(args: &[String]) -> Result<ExitCode, String> {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return Ok(ExitCode::SUCCESS);
    }
    refuse_if_self_is_stale(args)?;
    let all = checks::all();
    if let Some(name) = first_duplicate(&all) {
        return Err(format!(
            "two checks are registered as `{name}`; a name must select one check"
        ));
    }
    if let Some(code) = answer_from_roster(args, &all) {
        return Ok(code);
    }

    let mut profile_name = profile::PDFCER_GUI.name.to_owned();
    let mut exe: Option<PathBuf> = None;
    let mut pdf: Option<PathBuf> = None;
    let mut second_pdf: Option<PathBuf> = None;
    let mut image: Option<PathBuf> = None;
    let mut out_dir = PathBuf::from("target/ui-verify");
    let mut selected: Vec<String> = Vec::new();
    let mut threshold = pixels::AA_LARGE;
    let mut allow_input = true;
    let mut allow_stale = false;
    let mut source_root: Option<PathBuf> = Some(PathBuf::from("crates"));
    let mut page_size: Option<(f64, f64)> = None;
    let mut target: Option<DocPoint> = None;
    let mut isolate = true;
    let mut station = true;

    let mut i = 0usize;
    while i < args.len() {
        let arg = args[i].as_str();
        let mut value = |what: &str| -> Result<String, String> {
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("{what} needs a value"))
        };
        match arg {
            "--profile" => profile_name = value("--profile")?,
            "--exe" => exe = Some(PathBuf::from(value("--exe")?)),
            "--pdf" => pdf = Some(PathBuf::from(value("--pdf")?)),
            "--second-pdf" => second_pdf = Some(PathBuf::from(value("--second-pdf")?)),
            "--image" => image = Some(PathBuf::from(value("--image")?)),
            "--out" => out_dir = PathBuf::from(value("--out")?),
            "--check" => selected.push(value("--check")?),
            "--contrast" => {
                let v = value("--contrast")?;
                threshold = v
                    .parse::<f64>()
                    .map_err(|_| format!("--contrast wants a number, got `{v}`"))?;
            }
            "--doc-point" => {
                let v = value("--doc-point")?;
                target = Some(parse_doc_point(&v)?);
            }
            "--page-size" => {
                let v = value("--page-size")?;
                page_size = Some(parse_page_size(&v)?);
            }
            "--no-input" => allow_input = false,
            "--no-station" => station = false,
            "--shared-profile" => isolate = false,
            "--allow-stale" => allow_stale = true,
            "--source-root" => source_root = Some(PathBuf::from(value("--source-root")?)),
            "--no-staleness-check" => source_root = None,
            other => return Err(format!("unknown argument `{other}`")),
        }
        i += 1;
    }

    let profile = profile::by_name(&profile_name).ok_or_else(|| {
        format!(
            "no profile named `{profile_name}`. Known: {}",
            profile::all()
                .iter()
                .map(|p| p.name)
                .collect::<Vec<_>>()
                .join(", ")
        )
    })?;

    let ctx = CheckContext {
        profile,
        exe,
        pdf,
        second_pdf,
        image,
        out_dir,
        contrast_threshold: threshold,
        allow_input,
        allow_stale,
        source_root,
        page_size,
        target,
    };

    if !allow_input && let Some(var) = profile.viewport_env {
        ui_verify_core::launch::keep_off_desktop(var);
    }
    let clip_watch = (!allow_input && station)
        .then(ClipWatch::isolate)
        .transpose()?;

    if !selected.is_empty() {
        for want in &selected {
            if !all.iter().any(|c| c.name() == want) {
                return Err(format!(
                    "no check named `{want}`. Known: {}",
                    all.iter().map(|c| c.name()).collect::<Vec<_>>().join(", ")
                ));
            }
        }
    }

    println!(
        "ui-verify — profile `{}` ({})",
        profile.name, profile.description
    );
    if allow_input {
        println!(
            "  NOTE: this harness drives the REAL cursor and keyboard. It raises the target \
             window, moves the pointer, and types into it. The pointer is put back where it \
             was when the run ends. Pass --no-input to disable (checks that need input then \
             report SKIPPED, never PASS)."
        );
    }
    println!();

    // **One profile directory per check** — see [`ui_verify_core::sandbox`].
    //
    //
    // The resolution happens ONCE, here, and not per check, because
    // `CheckContext::resolve_exe` would otherwise resolve the *sandbox* on the
    // second lap.
    let source_exe = ctx.resolve_exe();
    if isolate {
        if let Some(exe) = &source_exe {
            println!(
                "  isolation: each check drives its own copy of the binary, under a `{}` \
                 directory beside {}. Nothing a check remembers reaches the next one.",
                ui_verify_core::sandbox::ROOT,
                exe.display()
            );
        }
    } else {
        println!(
            "  ⚠ --shared-profile: every check writes to ONE `userdata/` beside the \
             binary. A check that switches mode leaves that mode on disk for every later \
             check, and the contamination is invisible in the failing check's own report. \
             Use it to reproduce an old run, not to produce a new verdict."
        );
    }
    println!();

    let mut run = RunReport::default();
    let mut ran_one = false;
    for check in &all {
        if !selected.is_empty() && !selected.iter().any(|s| s == check.name()) {
            continue;
        }
        // Without the pause, back-to-back checks start into the previous
        // binary's teardown: a starved machine shortened drags tenfold and
        // produced false FAILURES that passed alone. One second per check is
        // cheap beside a morning spent on a failure that was never real.
        if ran_one {
            std::thread::sleep(std::time::Duration::from_millis(1000));
        }
        ran_one = true;

        // The sandbox lives exactly as long as the check: it is created here,
        // handed to the check as its `--exe`, and its `Drop` removes the
        // directory — including whatever `userdata/` the driven process wrote
        // into it — before the next check begins.
        //
        // A sandbox that cannot be made is a HARNESS error and is reported as
        // the check's own result, not swallowed. Falling back to the shared
        // profile would be an isolation that quietly did not happen, wearing a
        // passing run as a disguise, which is the defect this closes.
        let sandbox = match (isolate, source_exe.as_ref()) {
            (true, Some(exe)) => match Sandbox::for_check(exe, check.name()) {
                Ok(sandbox) => Some(sandbox),
                Err(why) => {
                    run.checks.push(
                        ui_verify_core::report::CheckReport::new(
                            check.name(),
                            "the harness could not give this check a private profile directory",
                        )
                        .from_error(&why),
                    );
                    continue;
                }
            },
            _ => None,
        };
        let mut ctx = ctx.clone();
        if let Some(sandbox) = &sandbox {
            ctx.exe = Some(sandbox.exe().to_path_buf());
        }
        run.checks.push(check.run(&ctx));
        drop(sandbox);
    }
    run.print();
    if let Some(watch) = clip_watch {
        watch.print();
    }
    Ok(ExitCode::from(u8::try_from(run.exit_code()).unwrap_or(1)))
}

/// The private window station's clipboard bookkeeping for one run.
struct ClipWatch {
    desktop: &'static str,
    operator_before: u32,
    station_before: u32,
}

impl ClipWatch {
    /// Move this run onto a private window station, so the application under
    /// test copies into a clipboard that is not the operator's. Runs before
    /// any window exists on the main thread; refuses rather than falling back.
    fn isolate() -> Result<Self, String> {
        let desktop = ui_verify_core::sys::isolate().map_err(|e| e.to_string())?;
        // The system-named station is the same one for the whole logon
        // session, so a previous run's copy would otherwise still be on it.
        ui_verify_core::sys::clear_clipboard();
        Ok(Self {
            desktop,
            operator_before: ui_verify_core::sys::operator_clipboard_sequence(),
            station_before: ui_verify_core::sys::clipboard_sequence(),
        })
    }

    fn print(&self) {
        println!(
            "clipboard: operator seq {}->{}, station seq {}->{} (station desktop {})",
            self.operator_before,
            ui_verify_core::sys::operator_clipboard_sequence(),
            self.station_before,
            ui_verify_core::sys::clipboard_sequence(),
            self.desktop
        );
    }
}

fn list(all: &[Box<dyn checks::Check>]) {
    println!("Checks:");
    for c in all {
        println!("  {}", c.name());
        println!("      {}", c.defect());
    }
    println!();
    println!("Profiles:");
    for p in profile::all() {
        println!("  {:<14} {}", p.name, p.description);
        println!("      default exe: {}", p.default_exe);
        for set in p.region_sets {
            println!(
                "      region set `{}` ({} region(s)): {}",
                set.name,
                set.regions.len(),
                set.provenance
            );
        }
    }
}

/// `PAGE,X,Y` in PDF user space.
fn parse_doc_point(v: &str) -> Result<DocPoint, String> {
    let parts: Vec<&str> = v.split(',').map(str::trim).collect();
    if parts.len() != 3 {
        return Err(format!(
            "--doc-point wants PAGE,X,Y (PDF user space, origin bottom-left), got `{v}`"
        ));
    }
    let page = parts[0]
        .parse::<usize>()
        .map_err(|_| format!("--doc-point page `{}` is not a number", parts[0]))?;
    let x = parts[1]
        .parse::<f64>()
        .map_err(|_| format!("--doc-point x `{}` is not a number", parts[1]))?;
    let y = parts[2]
        .parse::<f64>()
        .map_err(|_| format!("--doc-point y `{}` is not a number", parts[2]))?;
    Ok(DocPoint::new(page, x, y))
}

/// `WxH` in points.
fn parse_page_size(v: &str) -> Result<(f64, f64), String> {
    let (w, h) = v
        .split_once(['x', 'X'])
        .ok_or_else(|| format!("--page-size wants WxH in points, got `{v}`"))?;
    let w = w
        .trim()
        .parse::<f64>()
        .map_err(|_| format!("--page-size width `{w}` is not a number"))?;
    let h = h
        .trim()
        .parse::<f64>()
        .map_err(|_| format!("--page-size height `{h}` is not a number"))?;
    Ok((w, h))
}

const USAGE: &str = "\
ui-verify — drive the built GUI and assert on its trace and its pixels.

USAGE
  ui-verify [OPTIONS]

OPTIONS
  --profile NAME     target profile (default: pdfcer-gui). --list shows them.
  --exe PATH         the binary to drive. Defaults to the profile's.
  --pdf PATH         the fixture document to open.
  --second-pdf PATH  a SECOND, different document, for the multi-document
                     checks. Must not be the same file as --pdf: opening a
                     path that is already open activates its tab by design.
  --doc-point P,X,Y  where a driving check aims, in PDF user space (origin
                     bottom-left). NO DEFAULT, on purpose: a guessed point
                     produces a click on empty page, which is symptom-identical
                     to a broken hit test.
  --page-size WxH    page size in points, when the fixture's /MediaBox cannot
                     be read from the file.
  --image PATH       assert a pixel check against an already-captured PNG
                     instead of driving the application. Used for
                     falsification against dated evidence.
  --check NAME       run only this check. Repeatable.
  --contrast RATIO   WCAG contrast floor (default 3.0, AA large text).
  --out DIR          where screenshots and trace captures go
                     (default target/ui-verify).
  --no-input         do not touch the real pointer or keyboard. Checks that
                     need input then report SKIPPED — never PASS. Every
                     window is kept off the desktop and never activated;
                     a check that places one on a monitor reports SKIPPED.
                     The application runs in a private window station, so
                     whatever it copies never reaches your clipboard.
  --no-station       with --no-input, run the application on your own
                     desktop and clipboard instead of a private station.
  --shared-profile   do NOT give each check its own profile directory. Off by
                     default: the binary is portable and keeps its settings
                     beside itself, so one --exe is one profile, and a check
                     that switches mode leaves that mode on disk for every
                     later check. The contamination is invisible in the failing
                     check's own report. Pass this only to reproduce a run made
                     before isolation existed.
  --allow-stale      drive a binary older than its sources. Off by default:
                     a missing trace from an unbuilt change looks exactly like
                     a broken feature.
  --source-root DIR  what the staleness check compares against (default
                     crates).
  --no-staleness-check   disable it entirely.
  --list             list checks and profiles.
  --list-types       one `NAME<TAB>TYPE` line per check, for the registration
                     test and affected-checks.py.
  --list-sources     the source trees the staleness check walks.
  -h, --help         this text.

EXIT CODES
  0  everything that ran passed, and at least one thing ran
  1  a check drove the application and its assertion did not hold
  2  the command line was wrong
  3  nothing failed, but something did not run — an INCOMPLETE run, which is
     not a pass

EXAMPLES
  # What is available?
  ui-verify --list

  # Falsify the pixel oracle against the dated evidence for D2.
  ui-verify --profile pdfcer-legacy --check settings_headings_legible \\
            --image evidence/crop_settings.png

  # Drive the Delete-key check against a built binary.
  ui-verify --exe target/release/pdfcer-gui.exe --pdf fixture.pdf \\
            --doc-point 0,300,500 --check delete_key_after_canvas_click
";

#[cfg(test)]
mod tests {
    use super::{checks, first_duplicate};

    #[test]
    fn a_name_registered_twice_is_found() {
        let mut all = checks::all();
        assert_eq!(first_duplicate(&all), None);
        let twin = all.remove(0);
        let name = twin.name();
        all.push(twin);
        all.push(checks::all().remove(0));
        assert_eq!(first_duplicate(&all), Some(name));
    }
}
