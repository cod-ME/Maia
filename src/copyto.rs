//! Copy To… and Move To…: Go To picks the folder, and the copy or move then goes the way
//! F5 and F6 send theirs, through `App::begin_transfer` (conflicts asked, queued per
//! disk, undone). Extract To… picks its folder the same way, or makes the one typed.

use std::path::{Path, PathBuf};

use crate::app::App;
use crate::config::UserData;
use crate::popups::Popup;
use crate::tab;

/// Destinations remembered, newest first: enough to cover a week of sorting into the
/// same few folders, few enough that the picker's first group stays short.
pub const KEEP: usize = 8;

/// What Go To does with the folder chosen while it picks a destination.
pub struct Dest {
    pub srcs: Vec<PathBuf>,
    pub mv: bool,
    /// Why the folder chosen last was refused, shown until the input changes.
    pub refused: Option<String>,
    /// Extract To…: archives and what to take out of each (nothing named: all of it).
    pub extract: Vec<(PathBuf, Vec<PathBuf>)>,
}

impl Dest {
    pub fn extracts(&self) -> bool {
        !self.extract.is_empty()
    }

    pub fn title(&self) -> String {
        let verb = if self.extracts() { "Extract" } else if self.mv { "Move" } else { "Copy" };
        match self.srcs.as_slice() {
            [one] => format!("{verb} “{}” to…", one.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| one.display().to_string())),
            v => format!("{verb} {} items to…", v.len()),
        }
    }
}

/// Go To opened to pick where the selection goes.
pub fn open(app: &mut App, mv: bool) {
    let t = app.tab();
    if tab::is_place(&t.path) {
        return;
    }
    if mv && t.archive.is_some() {
        app.toast("Archives are read-only here: extract it to change it");
        return;
    }
    let srcs = t.targets();
    if srcs.is_empty() {
        app.toast(if mv { "Select what to move" } else { "Select what to copy" });
        return;
    }
    app.popup = Popup::goto_dest(Dest { srcs, mv, refused: None, extract: vec![] });
}

/// Go To opened to pick where the selected archives are unpacked, or, inside one, what is
/// selected of it (all of it when nothing is).
pub fn open_extract(app: &mut App) {
    if !crate::archive::available() {
        return app.toast(crate::archive::EXTRACT_NEEDS);
    }
    let t = app.tab();
    let targets = t.targets();
    let (srcs, extract) = match t.archive.clone() {
        Some(a) => {
            let members: Vec<PathBuf> = targets.iter().filter_map(|p| p.strip_prefix(&a).ok().map(Path::to_path_buf)).collect();
            (if members.is_empty() { vec![a.clone()] } else { targets }, vec![(a, members)])
        }
        None => {
            let v: Vec<PathBuf> = targets.into_iter().filter(|p| p.file_name().is_some_and(|n| crate::archive::is_archive(&n.to_string_lossy())) && p.is_file()).collect();
            let jobs = v.iter().map(|a| (a.clone(), vec![])).collect();
            (v, jobs)
        }
    };
    if srcs.is_empty() {
        return app.toast("Select an archive to extract");
    }
    app.popup = Popup::goto_dest(Dest { srcs, mv: false, refused: None, extract });
}

/// Start unpacking into `to`, made when only its last part is missing; or why not.
fn extract_into(app: &mut App, d: &Dest, to: PathBuf) -> Result<(), String> {
    if tab::is_place(&to) || tab::drive_dev(&to).is_some() {
        return Err("Pick a folder".into());
    }
    if in_trash(&to) {
        return Err("Not into the trash".into());
    }
    if crate::archive::split(&to).is_some() {
        return Err("Pick a folder outside archives".into());
    }
    if !to.exists() {
        if !to.is_absolute() || !to.parent().is_some_and(Path::is_dir) {
            return Err(format!("No folder at {}", short(&to)));
        }
        std::fs::create_dir(&to).map_err(|e| format!("Couldn't make {}: {}", short(&to), crate::fsx::plain_error(&e.to_string())))?;
    } else if !to.is_dir() {
        return Err(format!("{} is not a folder", short(&to)));
    }
    let c = std::ffi::CString::new(to.as_os_str().as_encoded_bytes()).map_err(|_| "Pick a folder".to_string())?;
    // SAFETY: a nul-terminated path that lives through the call.
    if unsafe { libc::access(c.as_ptr(), libc::W_OK | libc::X_OK) } != 0 {
        return Err(format!("You don't have permission to write in {}", short(&to)));
    }
    remember(&mut app.ud, &to);
    app.ud_dirty = true;
    for (archive, members) in d.extract.clone() {
        app.actions.push(crate::app::Action::StartJob(crate::ops::OpKind::Extract { archive, members, dest: to.clone() }));
    }
    Ok(())
}

/// A trash folder (the home one or a drive's `.Trash-1000`), or inside one: things go
/// there through Move To Trash, which keeps where they came from.
pub fn in_trash(p: &Path) -> bool {
    let home = crate::sidebar::trash_dir();
    let home = home.parent().unwrap_or(&home);
    p.ancestors().any(|a| {
        a == home
            || a.file_name().is_some_and(|n| {
                let n = n.to_string_lossy();
                n == ".Trash" || n.starts_with(".Trash-")
            })
    })
}

/// Could `p` be offered as a destination at all? Only names are looked at (no disk
/// access): the picker's rows are filtered with it.
pub fn offered(p: &Path) -> bool {
    !tab::is_place(p) && tab::drive_dev(p).is_none() && !in_trash(p)
}

/// Why `to` can't take `srcs`, or None when it can. Reads the disk (is `to` a folder,
/// where do links lead), so it runs once, when a folder is chosen.
pub fn refusal(srcs: &[PathBuf], to: &Path, mv: bool) -> Option<String> {
    if tab::is_place(to) || tab::drive_dev(to).is_some() {
        return Some("Pick a folder".into());
    }
    if in_trash(to) {
        return Some("Not into the trash: Move To Trash puts things there".into());
    }
    if !to.is_dir() {
        if crate::archive::split(to).is_some() {
            return Some("Archives are read-only: pick a folder outside it".into());
        }
        return Some(format!("No folder at {}", short(to)));
    }
    let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let rto = real(to);
    // A link to a folder moves as a link; only a real folder can't go inside itself.
    if srcs.iter().any(|s| std::fs::symlink_metadata(s).is_ok_and(|m| m.is_dir()) && rto.starts_with(real(s))) {
        return Some("A folder can't go inside itself".into());
    }
    if mv && srcs.iter().all(|s| s.parent().map(real).as_deref() == Some(rto.as_path())) {
        return Some("Already in that folder".into());
    }
    None
}

/// The selection sent into `to`, or why not.
pub fn send(app: &mut App, d: &Dest, to: PathBuf) -> Result<(), String> {
    if d.extracts() {
        return extract_into(app, d, to);
    }
    if let Some(why) = refusal(&d.srcs, &to, d.mv) {
        return Err(why);
    }
    // What is already there stays put; the rest moves.
    let srcs: Vec<PathBuf> = if d.mv { d.srcs.iter().filter(|s| s.parent() != Some(to.as_path())).cloned().collect() } else { d.srcs.clone() };
    remember(&mut app.ud, &to);
    app.ud_dirty = true;
    app.begin_transfer(srcs, to, d.mv);
    Ok(())
}

pub fn remember(ud: &mut UserData, to: &Path) {
    ud.destinations.retain(|p| p != to);
    ud.destinations.insert(0, to.to_path_buf());
    ud.destinations.truncate(KEEP);
}

/// `p` with the home folder written as ~.
fn short(p: &Path) -> String {
    match p.strip_prefix(crate::fsx::home()) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".into(),
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => p.display().to_string(),
    }
}
