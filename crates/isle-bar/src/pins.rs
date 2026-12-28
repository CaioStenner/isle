//! The programs kept in the bar also while closed. They are in `.isle-bar` in the user's folder: `pins.txt`, a line
//! for each with what opens it, its name and the file of its picture, in the bar's order.

use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS, HWND};
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow};
use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
use windows::core::PWSTR;

/// A program: what opens it (its file, or a Store app's place in the shell), and its name.
#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub target: String,
    pub name: String,
}

#[derive(Clone)]
pub struct Pin {
    pub program: Program,
    pub picture: Rc<Vec<u32>>,
}

/// A number of its own for each program, for clicks and hops.
pub fn key(target: &str) -> isize {
    let mut hasher = std::hash::DefaultHasher::new();
    target.hash(&mut hasher);
    // Below every window's handle and every tray icon's key.
    isize::MIN + (hasher.finish() >> 2) as isize
}

/// The file of the program `window` belongs to.
pub fn file_of(window: HWND) -> Option<String> {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(window, Some(&mut pid));
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut path = [0u16; 512];
        let mut length = path.len() as u32;
        let named = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut length);
        let _ = CloseHandle(process);
        named.ok()?;
        Some(String::from_utf16_lossy(&path[..length as usize]))
    }
}

/// The program `window` belongs to, or none when opening its file again would not bring it back (Java games).
pub fn program_of(window: HWND, title: &str) -> Option<Program> {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(window, Some(&mut pid));
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut path = [0u16; 512];
        let mut length = path.len() as u32;
        let named = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut length);
        let mut id = [0u16; 256];
        let mut id_length = id.len() as u32;
        let packaged = GetApplicationUserModelId(process, &mut id_length, Some(PWSTR(id.as_mut_ptr()))) == ERROR_SUCCESS;
        let _ = CloseHandle(process);
        named.ok()?;
        let path = lasting(&String::from_utf16_lossy(&path[..length as usize]), Path::exists);
        let app = packaged.then(|| String::from_utf16_lossy(&id[..id_length.saturating_sub(1) as usize]));
        program(&path, app, || window_app(window), title)
    }
}

/// The app a window says it is of: the frame of a Store app's window belongs to another program.
fn window_app(window: HWND) -> Option<String> {
    unsafe {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(window).ok()?;
        let app = store.GetValue(&PKEY_AppUserModel_ID).ok()?.to_string();
        (!app.is_empty()).then_some(app)
    }
}

/// Programs such as Discord live in a folder named after their version, `app-1.2.3`, gone at the next update, with
/// a file beside it that opens the newest. That one is kept, where `exists` says it is there.
fn lasting(path: &str, exists: impl Fn(&Path) -> bool) -> String {
    let file = Path::new(path);
    let steady = file.parent().and_then(|folder| {
        folder.file_name()?.to_str()?.strip_prefix("app-")?;
        Some(folder.parent()?.join(file.file_name()?))
    });
    match steady.filter(|steady| exists(steady)) {
        Some(steady) => steady.to_string_lossy().into_owned(),
        None => path.to_owned(),
    }
}

/// The package a Store app's `target` is of, `Name_publisher`: from its place in the shell, or from its file's folder,
/// `WindowsApps\\Name_version_processor__publisher`, gone at the next update.
fn family(target: &str) -> Option<String> {
    if let Some(app) = target.strip_prefix("shell:AppsFolder\\") {
        return Some(app.split_once('!')?.0.to_lowercase());
    }
    let folder = target.split_once("\\WindowsApps\\")?.1.split('\\').next()?;
    Some(format!("{}_{}", folder.split('_').next()?, folder.rsplit('_').next()?).to_lowercase())
}

/// What opens the Store app of `target`, if that is only its file and one of `others` is the app's place in the shell:
/// a window does not always tell its app, and the two would be taken for two programs.
pub fn settled<'a>(target: &str, mut others: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    if target.starts_with("shell:") {
        return None;
    }
    let of = family(target)?;
    others.find(|other| other.starts_with("shell:") && family(other).as_ref() == Some(&of))
}

fn program(path: &str, app: Option<String>, frame: impl Fn() -> Option<String>, title: &str) -> Option<Program> {
    let stem = Path::new(path).file_stem()?.to_str()?;
    let shell = |app: String| format!("shell:AppsFolder\\{app}");
    let (target, name) = match stem.to_lowercase().as_str() {
        "java" | "javaw" => return None,
        "applicationframehost" => (shell(frame()?), title.to_owned()),
        "explorer" => (path.to_owned(), "Explorador de Arquivos".to_owned()),
        _ => {
            let mut letters = stem.chars();
            let first = letters.next()?.to_uppercase();
            (app.map_or_else(|| path.to_owned(), shell), first.chain(letters).collect())
        }
    };
    Some(Program { target, name })
}

/// Opened by Explorer, as from its own taskbar, and so without the bar's rights.
pub fn open(target: &str) {
    match std::process::Command::new("explorer.exe").arg(target).spawn() {
        Ok(_) => log("explorer.exe iniciado"),
        Err(e) => log(&format!("explorer.exe falhou: {e}")),
    }
}

/// A line in `log.txt` beside the pins, to find out why a click did nothing.
pub fn log(line: &str) {
    use std::io::Write;
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(folder().join("log.txt")) {
        let _ = writeln!(file, "{line}");
    }
}

pub fn folder() -> PathBuf {
    PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join(".isle-bar")
}

pub fn load(folder: &Path) -> Vec<Pin> {
    let list = fs::read_to_string(folder.join("pins.txt")).unwrap_or_default();
    list.lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let (target, name, file) = (parts.next()?, parts.next()?, parts.next()?);
            let bytes = fs::read(folder.join(Path::new(file).file_name()?)).ok()?;
            let picture: Vec<u32> = bytes.chunks_exact(4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
            // Drawn without looking at its size.
            (picture.len() == crate::bar::PICTURE).then(|| Pin {
                program: Program { target: lasting(target, Path::exists), name: name.to_owned() },
                picture: Rc::new(picture),
            })
        })
        .collect()
}

pub fn save(folder: &Path, pins: &[Pin]) -> std::io::Result<()> {
    fs::create_dir_all(folder)?;
    let mut list = String::new();
    for Pin { program, picture } in pins {
        let file = format!("{:x}.argb", key(&program.target));
        let bytes: Vec<u8> = picture.iter().flat_map(|pixel| pixel.to_le_bytes()).collect();
        fs::write(folder.join(&file), bytes)?;
        list += &format!("{}\t{}\t{file}\n", program.target, program.name.replace(['\t', '\n', '\r'], " "));
    }
    // Written beside it first: a stop halfway leaves the old list.
    fs::write(folder.join("pins.new"), list)?;
    fs::rename(folder.join("pins.new"), folder.join("pins.txt"))
}

/// The bar's order: each pin with its open windows, or by itself; then the windows of programs without one.
/// Windows are told by their place in `windows`, which has each one's target.
pub fn arrange(pins: &[&str], windows: &[Option<&str>]) -> Vec<Result<usize, usize>> {
    let mut order = Vec::new();
    for (index, pin) in pins.iter().enumerate() {
        let before = order.len();
        order.extend((0..windows.len()).filter(|&w| windows[w] == Some(*pin)).map(Ok));
        if order.len() == before {
            order.push(Err(index));
        }
    }
    order.extend((0..windows.len()).filter(|&w| windows[w].is_none_or(|t| !pins.contains(&t))).map(Ok));
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_come_first_with_their_windows() {
        let windows = [Some("a"), None, Some("b"), Some("a")];
        assert_eq!(arrange(&["c", "a"], &windows), [Err(0), Ok(0), Ok(3), Ok(1), Ok(2)]);
        assert_eq!(arrange(&[], &windows), [Ok(0), Ok(1), Ok(2), Ok(3)]);
    }

    #[test]
    fn programs_are_told_by_what_opens_them() {
        let none = || None;
        let chrome = program(r"C:\P\chrome.exe", None, none, "x").unwrap();
        assert_eq!((chrome.target.as_str(), chrome.name.as_str()), (r"C:\P\chrome.exe", "Chrome"));
        let claude = program(r"C:\W\claude.exe", Some("Claude!App".into()), none, "x").unwrap();
        assert_eq!(claude.target, r"shell:AppsFolder\Claude!App");
        let frame = program(r"C:\W\ApplicationFrameHost.exe", None, || Some("Calc!App".into()), "Calculadora").unwrap();
        assert_eq!((frame.target.as_str(), frame.name.as_str()), (r"shell:AppsFolder\Calc!App", "Calculadora"));
        assert_eq!(program(r"C:\J\javaw.exe", None, none, "Minecraft"), None);
    }

    #[test]
    fn a_program_that_changes_folder_at_each_update_is_kept_by_its_lasting_file() {
        let path = r"C:\D\app-1.0.9\Discord.exe";
        assert_eq!(lasting(path, |_| true), r"C:\D\Discord.exe");
        assert_eq!(lasting(path, |_| false), path);
        assert_eq!(lasting(r"C:\P\chrome.exe", |_| true), r"C:\P\chrome.exe");
    }

    #[test]
    fn a_store_app_s_file_and_its_place_in_the_shell_are_one_program() {
        let file = r"C:\Program Files\WindowsApps\Claude_20.3.1.0_x64__pzs8\app\claude.exe";
        let place = r"shell:AppsFolder\Claude_pzs8!Claude";
        assert_eq!(settled(file, [r"shell:AppsFolder\Other_pzs8!App", place].into_iter()), Some(place));
        assert_eq!(settled(place, [place].into_iter()), None);
        assert_eq!(settled(r"C:\P\claude.exe", [place].into_iter()), None);
    }

    #[test]
    fn pins_are_read_back_as_they_were_saved() {
        let folder = std::env::temp_dir().join(format!("isle-bar-pins-{}", std::process::id()));
        let pin = Pin {
            program: Program { target: r"C:\P\ação.exe".into(), name: "Ação".into() },
            picture: Rc::new((0..crate::bar::PICTURE as u32).collect()),
        };
        save(&folder, &[pin.clone()]).unwrap();
        let back = load(&folder);
        assert_eq!((back.len(), &back[0].program, &back[0].picture), (1, &pin.program, &pin.picture));
        save(&folder, &[]).unwrap();
        assert!(load(&folder).is_empty());
        fs::remove_dir_all(&folder).unwrap();
        assert!(load(&folder).is_empty());
    }
}
