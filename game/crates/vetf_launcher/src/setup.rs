//! Installing the launcher on this PC (DIRECTION_LOG 39, the user: "can we isntall it on pc with shortcut?"): a copy
//! of the launcher in a fixed per-user folder, its icon beside it, and Start Menu and Desktop shortcuts made by the
//! Windows shell itself (`IShellLinkW`). Per user only: the user's own Start Menu and Desktop, never machine-wide,
//! no admin rights. [`install`] writes `install.json` listing everything it made; [`uninstall`] removes exactly
//! that.
//!
//! - A friend's launcher installs to `%LOCALAPPDATA%\SHARDLINE\launcher\` ([`Places::friend`]), shortcut
//!   "SHARD∕LINE".
//! - The publisher's launcher lives in `%LOCALAPPDATA%\SHARDLINE\publisher\` (`Launcher - publisher.cmd` copies it
//!   there), shortcut "SHARD∕LINE Launcher (publisher)" with `--publisher`.
//!
//! A file name can't hold "/", so the shortcuts use U+2215 (∕, a division slash) to read "SHARD∕LINE".

use crate::publish::LAUNCHER_FILE;
use crate::settings::{Paths, write_atomic};
use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The friend launcher's shortcut ("SHARD∕LINE").
pub const SHORTCUT: &str = "SHARD\u{2215}LINE";
/// The publisher's shortcut.
pub const PUBLISHER_SHORTCUT: &str = "SHARD\u{2215}LINE Launcher (publisher)";
pub const ICON_FILE: &str = "SHARDLINE.ico";
pub const RECORD_FILE: &str = "install.json";

/// Where an install goes.
#[derive(Clone, Debug)]
pub struct Places {
    /// The folder the launcher is copied to.
    pub dir: PathBuf,
    /// The user's Start Menu programs folder (None: no Start Menu shortcut).
    pub start_menu: Option<PathBuf>,
    /// The user's Desktop (None: no Desktop shortcut).
    pub desktop: Option<PathBuf>,
    /// The shortcuts' name (without `.lnk`).
    pub name: String,
    /// The shortcuts' arguments for the launcher.
    pub args: String,
}

impl Places {
    /// A friend's launcher: `<install folder>\launcher` (a `--profile` gets its own folder and a shortcut named
    /// after the profile).
    pub fn friend(paths: &Paths) -> Places {
        let (name, args) = match &paths.profile {
            Some(p) => (format!("{SHORTCUT} ({p})"), format!("--profile {p}")),
            None => (SHORTCUT.to_string(), String::new()),
        };
        Places {
            dir: paths.install_dir.join("launcher"),
            start_menu: start_menu_dir(),
            desktop: desktop_dir(),
            name,
            args,
        }
    }

    /// The publisher's launcher in `%LOCALAPPDATA%\SHARDLINE\publisher`.
    pub fn publisher() -> Places {
        let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
        Places {
            dir: local.join("SHARDLINE").join("publisher"),
            start_menu: start_menu_dir(),
            desktop: desktop_dir(),
            name: PUBLISHER_SHORTCUT.to_string(),
            args: "--publisher".into(),
        }
    }

    pub fn exe(&self) -> PathBuf {
        self.dir.join(LAUNCHER_FILE)
    }

    pub fn icon(&self) -> PathBuf {
        self.dir.join(ICON_FILE)
    }

    pub fn record(&self) -> PathBuf {
        self.dir.join(RECORD_FILE)
    }

    pub fn start_menu_link(&self) -> Option<PathBuf> {
        self.start_menu.as_ref().map(|d| d.join(format!("{}.lnk", self.name)))
    }

    pub fn desktop_link(&self) -> Option<PathBuf> {
        self.desktop.as_ref().map(|d| d.join(format!("{}.lnk", self.name)))
    }
}

/// What an install made (`install.json` next to the installed launcher).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
pub struct Record {
    /// The launcher copy, when the install copied one.
    pub exe: Option<PathBuf>,
    pub icon: Option<PathBuf>,
    pub shortcuts: Vec<PathBuf>,
}

impl Record {
    pub fn load(places: &Places) -> Option<Record> {
        let text = std::fs::read_to_string(places.record()).ok()?;
        serde_json::from_str(&text).ok()
    }

    fn save(&self, places: &Places) -> Result<()> {
        write_atomic(&places.record(), serde_json::to_string_pretty(self)?.as_bytes())
    }

    fn add(&mut self, path: PathBuf) {
        if !self.shortcuts.contains(&path) {
            self.shortcuts.push(path);
        }
    }
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Is `exe` the copy installed at `places`?
pub fn is_installed_copy(exe: &Path, places: &Places) -> bool {
    same_file(exe, &places.exe())
}

/// Is a launcher installed at `places`?
pub fn is_installed(places: &Places) -> bool {
    places.exe().is_file()
}

/// Install: copy `own_exe` into the install folder (unless it is already there), write the icon, and make the
/// Start Menu shortcut and, with `desktop`, the Desktop one. Returns what was made (also kept in `install.json`).
pub fn install(own_exe: &Path, places: &Places, desktop: bool) -> Result<Record> {
    std::fs::create_dir_all(&places.dir).with_context(|| format!("creating {}", places.dir.display()))?;
    let mut record = Record::load(places).unwrap_or_default();
    let target = places.exe();
    if !same_file(own_exe, &target) {
        // Through a temporary name, so a half-copied launcher never sits under the real name.
        let tmp = places.dir.join(format!("{LAUNCHER_FILE}.part"));
        std::fs::copy(own_exe, &tmp).with_context(|| format!("copying the launcher to {}", places.dir.display()))?;
        std::fs::rename(&tmp, &target).with_context(|| format!("writing {}", target.display()))?;
        record.exe = Some(target.clone());
    } else if record.exe.is_none() {
        record.exe = Some(target.clone());
    }
    record.save(places)?;
    for link in shortcuts(&target, places, desktop)? {
        record.add(link);
    }
    record.icon = Some(places.icon());
    record.save(places)?;
    Ok(record)
}

/// Make (or update) the shortcuts to `exe`: Start Menu always, Desktop with `desktop`. The icon is written into
/// the install folder first. Returns the shortcut files; they are added to `install.json` too.
pub fn create_shortcuts(exe: &Path, places: &Places, desktop: bool) -> Result<Vec<PathBuf>> {
    std::fs::create_dir_all(&places.dir)?;
    let links = shortcuts(exe, places, desktop)?;
    let mut record = Record::load(places).unwrap_or_default();
    for l in &links {
        record.add(l.clone());
    }
    record.icon = Some(places.icon());
    record.save(places)?;
    Ok(links)
}

fn shortcuts(exe: &Path, places: &Places, desktop: bool) -> Result<Vec<PathBuf>> {
    write_atomic(&places.icon(), &crate::icon::ico())?;
    let mut made = Vec::new();
    let wanted = [places.start_menu_link(), if desktop { places.desktop_link() } else { None }];
    for link in wanted.into_iter().flatten() {
        if let Some(dir) = link.parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        let dir = exe.parent().unwrap_or(Path::new("."));
        shell::write_link(&link, exe, &places.args, dir, &places.icon(), "SHARD/LINE launcher")
            .with_context(|| format!("making the shortcut {}", link.display()))?;
        made.push(link);
    }
    Ok(made)
}

/// What [`uninstall`] did.
#[derive(Clone, Debug, Default)]
pub struct Uninstalled {
    pub removed: Vec<PathBuf>,
    /// The running launcher: it is deleted a few seconds after it closes.
    pub after_exit: Vec<PathBuf>,
}

/// Remove exactly what [`install`] made: its shortcuts, the icon, the installed launcher (deleted after exit when
/// it is the one running, `running`), `install.json`, and the install folder if that leaves it empty. The game
/// files and the account are not touched (ACCOUNT > Delete my data does that).
pub fn uninstall(places: &Places, running: Option<&Path>) -> Result<Uninstalled> {
    let record = Record::load(places).ok_or_else(|| anyhow!("the launcher is not installed here"))?;
    let mut done = Uninstalled::default();
    let remove = |p: &Path, done: &mut Uninstalled| -> Result<()> {
        match std::fs::remove_file(p) {
            Ok(()) => done.removed.push(p.to_path_buf()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e).with_context(|| format!("removing {}", p.display())),
        }
        Ok(())
    };
    for link in &record.shortcuts {
        remove(link, &mut done)?;
    }
    let mut leftovers = Vec::new();
    for file in record.icon.iter().chain(&record.exe) {
        if running.is_some_and(|r| same_file(r, file)) {
            leftovers.push(file.clone());
        } else {
            remove(file, &mut done)?;
        }
    }
    remove(&places.record(), &mut done)?;
    if leftovers.is_empty() {
        let _ = std::fs::remove_dir(&places.dir);
    } else {
        delete_after_exit(&leftovers, &places.dir);
        done.after_exit = leftovers;
    }
    Ok(done)
}

/// A running exe can't be deleted on Windows: a detached `cmd` deletes the files (and the folder, if empty) a few
/// seconds after this process has exited. Nothing is left behind but what it removes.
fn delete_after_exit(files: &[PathBuf], dir: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        let mut line = String::from("ping 127.0.0.1 -n 9 >nul");
        for f in files {
            line.push_str(&format!(" & del /f /q \"{}\"", f.display()));
        }
        line.push_str(&format!(" & rmdir \"{}\"", dir.display()));
        let _ = std::process::Command::new("cmd")
            .args(["/d", "/c"])
            .raw_arg(&line)
            .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }
    #[cfg(not(windows))]
    {
        // A running file can be unlinked elsewhere.
        for f in files {
            let _ = std::fs::remove_file(f);
        }
        let _ = std::fs::remove_dir(dir);
    }
}

/// The user's Start Menu programs folder (`%APPDATA%\Microsoft\Windows\Start Menu\Programs`).
pub fn start_menu_dir() -> Option<PathBuf> {
    shell::known_folder(shell::Folder::Programs)
}

/// The user's Desktop (it may be redirected, for example to OneDrive).
pub fn desktop_dir() -> Option<PathBuf> {
    shell::known_folder(shell::Folder::Desktop)
}

#[cfg(windows)]
pub mod shell {
    //! The Windows shell: known folders and `.lnk` files, through COM (`IShellLinkW` and `IPersistFile`).

    use anyhow::{Result, anyhow};
    use std::path::{Path, PathBuf};
    use windows::Win32::Foundation::ERROR_CANCELLED;
    use windows::Win32::Foundation::RPC_E_CHANGED_MODE;
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
        CoUninitialize, IPersistFile, STGM_READ,
    };
    use windows::Win32::UI::Shell::{
        FOLDERID_Desktop, FOLDERID_Programs, FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, FileOpenDialog,
        IFileOpenDialog, IShellItem, IShellLinkW, KF_FLAG_DEFAULT, SHCreateItemFromParsingName, SHGetKnownFolderPath,
        SIGDN_FILESYSPATH, ShellLink,
    };
    use windows::core::{HSTRING, Interface};

    #[derive(Clone, Copy)]
    pub enum Folder {
        Desktop,
        Programs,
    }

    pub fn known_folder(f: Folder) -> Option<PathBuf> {
        let id = match f {
            Folder::Desktop => FOLDERID_Desktop,
            Folder::Programs => FOLDERID_Programs,
        };
        // SAFETY: the returned string is read once and then freed with CoTaskMemFree, as the API asks.
        unsafe {
            let p = SHGetKnownFolderPath(&id, KF_FLAG_DEFAULT, None).ok()?;
            let path = p.to_string().ok().map(PathBuf::from);
            CoTaskMemFree(Some(p.0 as _));
            path
        }
    }

    /// Run `f` with COM ready on this thread (and undone after, when this call set it up).
    fn with_com<R>(f: impl FnOnce() -> Result<R>) -> Result<R> {
        // SAFETY: CoInitializeEx and CoUninitialize are paired on this thread; a thread already in another mode
        // (RPC_E_CHANGED_MODE) is used as it is and left alone.
        unsafe {
            let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let ours = hr.is_ok();
            if !ours && hr != RPC_E_CHANGED_MODE {
                return Err(anyhow!("COM: {hr:?}"));
            }
            let out = f();
            if ours {
                CoUninitialize();
            }
            out
        }
    }

    /// Write `link` (a `.lnk`) that starts `target` with `args` in `dir`, with the icon in `icon`.
    pub fn write_link(link: &Path, target: &Path, args: &str, dir: &Path, icon: &Path, about: &str) -> Result<()> {
        with_com(|| {
            // SAFETY: plain COM calls on an object this thread created; strings are owned HSTRINGs.
            unsafe {
                let sl: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
                sl.SetPath(&HSTRING::from(target.as_os_str()))?;
                sl.SetArguments(&HSTRING::from(args))?;
                sl.SetWorkingDirectory(&HSTRING::from(dir.as_os_str()))?;
                sl.SetIconLocation(&HSTRING::from(icon.as_os_str()), 0)?;
                sl.SetDescription(&HSTRING::from(about))?;
                let file: IPersistFile = sl.cast()?;
                file.Save(&HSTRING::from(link.as_os_str()), true)?;
            }
            Ok(())
        })
    }

    /// A shortcut's target, arguments and icon file, as the shell reads them back.
    pub fn read_link(link: &Path) -> Result<(PathBuf, String, PathBuf)> {
        with_com(|| {
            // SAFETY: as in `write_link`; the buffers are sized for MAX_PATH-class strings.
            unsafe {
                let sl: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
                let file: IPersistFile = sl.cast()?;
                file.Load(&HSTRING::from(link.as_os_str()), STGM_READ)?;
                let mut buf = vec![0u16; 1024];
                sl.GetPath(&mut buf, std::ptr::null_mut(), 0)?;
                let target = PathBuf::from(wide(&buf));
                sl.GetArguments(&mut buf)?;
                let args = wide(&buf);
                let mut index = 0;
                sl.GetIconLocation(&mut buf, &mut index)?;
                Ok((target, args, PathBuf::from(wide(&buf))))
            }
        })
    }

    /// The Windows folder picker, opened in `start` (or its nearest existing folder). None: the player cancelled.
    /// It blocks until closed, so the GUI calls it on a thread of its own.
    pub fn pick_folder(title: &str, start: Option<&Path>) -> Result<Option<PathBuf>> {
        with_com(|| {
            // SAFETY: COM calls on objects this thread created; strings are owned HSTRINGs; the path the shell returns
            // is read once and freed with CoTaskMemFree.
            unsafe {
                let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
                let options = dialog.GetOptions()?;
                dialog.SetOptions(options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)?;
                dialog.SetTitle(&HSTRING::from(title))?;
                if let Some(dir) = start.and_then(|s| s.ancestors().find(|a| a.is_dir()))
                    && let Ok(item) =
                        SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(dir.as_os_str()), None)
                {
                    let _ = dialog.SetFolder(&item);
                }
                if let Err(e) = dialog.Show(None) {
                    if e.code() == ERROR_CANCELLED.to_hresult() {
                        return Ok(None);
                    }
                    return Err(e.into());
                }
                let name = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
                let path = name.to_string().ok().map(PathBuf::from);
                CoTaskMemFree(Some(name.0 as _));
                Ok(path)
            }
        })
    }

    fn wide(buf: &[u16]) -> String {
        let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..end])
    }
}

#[cfg(not(windows))]
pub mod shell {
    //! Shortcuts are a Windows thing; elsewhere the launcher is only copied.

    use anyhow::{Result, bail};
    use std::path::{Path, PathBuf};

    #[derive(Clone, Copy)]
    pub enum Folder {
        Desktop,
        Programs,
    }

    pub fn known_folder(_: Folder) -> Option<PathBuf> {
        None
    }

    pub fn write_link(_: &Path, _: &Path, _: &str, _: &Path, _: &Path, _: &str) -> Result<()> {
        bail!("shortcuts are made on Windows only")
    }

    pub fn pick_folder(_: &str, _: Option<&Path>) -> Result<Option<PathBuf>> {
        bail!("choosing a folder works on Windows only")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{TempDir, write};

    fn places(root: &Path, shortcuts: bool) -> Places {
        Places {
            dir: root.join("Local").join("SHARDLINE").join("launcher"),
            start_menu: shortcuts.then(|| root.join("Start Menu").join("Programs")),
            desktop: shortcuts.then(|| root.join("Desktop")),
            name: SHORTCUT.to_string(),
            args: String::new(),
        }
    }

    /// Install copies the launcher and its icon; uninstall removes exactly that (a file of the user's beside it
    /// stays).
    #[test]
    fn install_copies_and_uninstall_removes_exactly_that() {
        let root = TempDir::new("setup");
        let p = places(root.path(), false);
        let downloads = root.path().join("Downloads").join("SHARDLINE");
        let exe = downloads.join(LAUNCHER_FILE);
        write(&exe, b"launcher bytes");
        assert!(!is_installed(&p) && !is_installed_copy(&exe, &p));
        let rec = install(&exe, &p, true).unwrap();
        assert_eq!(std::fs::read(p.exe()).unwrap(), b"launcher bytes");
        assert!(is_installed(&p) && is_installed_copy(&p.exe(), &p) && !is_installed_copy(&exe, &p));
        assert!(p.icon().is_file() && rec.shortcuts.is_empty());
        assert_eq!(Record::load(&p), Some(rec.clone()));
        // Installing again from the installed copy changes nothing but keeps the record.
        assert_eq!(install(&p.exe(), &p, true).unwrap(), rec);
        write(&p.dir.join("notes.txt"), b"mine");
        let gone = uninstall(&p, None).unwrap();
        assert_eq!(gone.removed.len(), 3, "{:?}", gone.removed);
        assert!(!p.exe().exists() && !p.icon().exists() && !p.record().exists());
        assert!(p.dir.join("notes.txt").is_file(), "only what install made goes");
        assert!(exe.is_file(), "the downloaded copy is the user's");
        assert!(uninstall(&p, None).is_err(), "nothing installed any more");
    }

    #[cfg(windows)]
    #[test]
    fn shortcuts_point_at_the_installed_launcher_with_its_icon() {
        let root = TempDir::new("setup_links");
        let p = places(root.path(), true);
        let exe = root.path().join("Downloads").join(LAUNCHER_FILE);
        write(&exe, b"launcher bytes");
        write(&root.path().join("Desktop").join("Other game.lnk"), b"not ours");
        let rec = install(&exe, &p, true).unwrap();
        let menu = p.start_menu_link().unwrap();
        let desk = p.desktop_link().unwrap();
        assert_eq!(rec.shortcuts, vec![menu.clone(), desk.clone()]);
        assert!(menu.ends_with("Start Menu/Programs/SHARD\u{2215}LINE.lnk"));
        for link in [&menu, &desk] {
            let (target, args, icon) = shell::read_link(link).unwrap();
            assert!(same_file(&target, &p.exe()), "{} -> {}", link.display(), target.display());
            assert_eq!(args, "");
            assert!(same_file(&icon, &p.icon()));
        }
        // The publisher's shortcut carries --publisher.
        let mut pubp = places(&root.path().join("pub"), true);
        pubp.name = PUBLISHER_SHORTCUT.into();
        pubp.args = "--publisher".into();
        let pub_exe = root.path().join("pub_exe").join(LAUNCHER_FILE);
        write(&pub_exe, b"publisher launcher");
        let links = create_shortcuts(&pub_exe, &pubp, true).unwrap();
        assert_eq!(links.len(), 2);
        assert_eq!(shell::read_link(&links[0]).unwrap().1, "--publisher");
        // Without the Desktop box, only the Start Menu.
        let solo = places(&root.path().join("solo"), true);
        assert_eq!(install(&exe, &solo, false).unwrap().shortcuts.len(), 1);
        // Uninstall takes the two shortcuts, the icon, the copy and the record; the other game's shortcut stays.
        let gone = uninstall(&p, None).unwrap();
        assert_eq!(gone.removed.len(), 5, "{:?}", gone.removed);
        assert!(!menu.exists() && !desk.exists() && !p.exe().exists() && !p.dir.exists());
        assert!(root.path().join("Desktop").join("Other game.lnk").is_file());
    }

    #[cfg(windows)]
    #[test]
    fn the_known_folders_are_the_users_own() {
        let desktop = desktop_dir().unwrap();
        let programs = start_menu_dir().unwrap();
        assert!(programs.ends_with("Start Menu\\Programs") || programs.ends_with("Start Menu/Programs"));
        assert!(desktop.is_absolute() && programs.is_absolute());
        let appdata = PathBuf::from(std::env::var_os("APPDATA").unwrap());
        assert!(programs.starts_with(appdata), "per user, never the all-users Start Menu");
    }
}
