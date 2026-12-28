//! The icons programs put beside the clock. They send them to the window of class `Shell_TrayWnd` that is found
//! first: a hidden one of ours, kept above Windows' own, notes each message and hands it on, so that the taskbar
//! keeps working too. When the bar closes, that window goes with it and Windows' own is found again.

use std::ffi::c_void;
use std::sync::{Arc, Mutex, OnceLock};

use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, ChangeWindowMessageFilterEx, CreateWindowExW, DefWindowProcW, DispatchMessageW,
    FindWindowExW, GetCursorPos, GetMessageW, GetPropW, GetWindowRect, SWP_NOZORDER, SetPropW, WM_CLOSE, WM_COMMAND, WM_SYSCOMMAND, WS_CHILD, GetWindowThreadProcessId, HICON, HWND_BROADCAST, HWND_TOPMOST, IsWindow,
    MSG, MSGFLT_ALLOW, PostMessageW, RegisterClassExW, RegisterWindowMessageW, SMTO_ABORTIFHUNG, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SendMessageTimeoutW, SendNotifyMessageW, SetTimer, SetWindowPos, WM_CONTEXTMENU,
    WM_COPYDATA, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_TIMER, WM_USER,
    WNDCLASSEXW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::{PCWSTR, w};

/// An icon, by the window that answers for it.
#[derive(Clone)]
pub struct Icon {
    window: isize,
    id: u32,
    guid: Option<[u8; 16]>,
    callback: u32,
    version: u32,
    hidden: bool,
    pub tip: String,
    /// For a dark and for a bright background.
    pub pictures: Option<[Arc<Vec<u32>>; 2]>,
}

impl Icon {
    fn is(&self, other: &Icon) -> bool {
        match (self.guid, other.guid) {
            (Some(a), Some(b)) => a == b,
            _ => self.window == other.window && self.id == other.id,
        }
    }

    /// Windows Security's shield, {BA82E2DC-F405-47AD-B032-CF0FAA0E3933}: always there, so it has a fixed place.
    pub fn is_shield(&self) -> bool {
        self.guid == Some([0xdc, 0xe2, 0x82, 0xba, 0x05, 0xf4, 0xad, 0x47, 0xb0, 0x32, 0xcf, 0x0f, 0xaa, 0x0e, 0x39, 0x33])
    }

    /// One of Isle's controller icons (ids 2, 4 and 5 of its window), there only while a controller is connected.
    pub fn is_pad(&self) -> bool {
        matches!(self.id, 2 | 4 | 5) && made_by_isle(self.window)
    }

    /// What tells its hop from the others'.
    pub fn key(&self) -> isize {
        -(self.window * 31 + self.id as isize + 1000)
    }
}

static ICONS: Mutex<Vec<Icon>> = Mutex::new(Vec::new());

/// The icons to show, in the order they came. Those of programs that ended without a word are dropped.
pub fn icons() -> Vec<Icon> {
    let mut icons = ICONS.lock().unwrap_or_else(|e| e.into_inner());
    icons.retain(|icon| unsafe { IsWindow(Some(HWND(icon.window as *mut c_void))) }.as_bool());
    icons.iter().filter(|icon| !icon.hidden && icon.pictures.is_some()).cloned().collect()
}

/// `isle-bar --icons`: what each program told about its icon, to see why one does not answer.
pub fn print() {
    listen(|_| Some(vec![0]));
    std::thread::sleep(std::time::Duration::from_secs(3));
    for icon in icons() {
        let Icon { window, id, guid, callback, version, tip, .. } = icon;
        let mut process = 0;
        unsafe { GetWindowThreadProcessId(HWND(window as *mut c_void), Some(&mut process)) };
        let tip = tip.lines().next().unwrap_or_default();
        println!("pid {process} window {window:#x} id {id:#x} callback {callback:#x} version {version} guid {} {tip}", guid.is_some());
    }
}

/// What one message says, as far as it is of use: fields it leaves out are `None`.
#[derive(Debug, PartialEq)]
struct Notice {
    action: u32,
    window: isize,
    id: u32,
    guid: Option<[u8; 16]>,
    callback: Option<u32>,
    icon: Option<u32>,
    tip: Option<String>,
    hidden: Option<bool>,
    version: u32,
}

/// `Shell_NotifyIcon`'s message: a mark, the action, then a `NOTIFYICONDATAW` with 32-bit handles.
fn notice(bytes: &[u8]) -> Option<Notice> {
    const DATA: usize = 8;
    let word = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    let field = |at: usize| word(DATA + at);
    let flags = field(12)?;
    let has = |flag: u32| flags & flag != 0;
    let tip = has(4).then(|| {
        let wide = bytes.get(DATA + 24..DATA + 24 + 256).unwrap_or_default();
        let wide: Vec<u16> = wide.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect();
        String::from_utf16_lossy(&wide[..wide.iter().position(|&c| c == 0).unwrap_or(wide.len())])
    });
    let guid = bytes.get(DATA + 936..DATA + 952).filter(|_| has(0x20)).and_then(|g| g.try_into().ok());
    Some(Notice {
        action: word(4)?,
        // Handles are sign-extended from 32 bits.
        window: field(4)? as i32 as isize,
        id: field(8)?,
        guid,
        callback: if has(1) { field(16) } else { None },
        icon: if has(2) { field(20) } else { None },
        tip,
        hidden: if has(8) && field(284)? & 1 != 0 { Some(field(280)? & 1 != 0) } else { None },
        version: field(800).unwrap_or(0),
    })
}

/// Windows' own network, sound and battery icons: the bar has the quick settings instead.
fn is_windows_own(guid: &[u8; 16]) -> bool {
    guid[1..4] == [0xae, 0x20, 0x78] && (0x73..=0x78).contains(&guid[0])
}

/// Notes what `notice` says in `icons`. `draw` turns an icon's handle into a picture.
fn note(icons: &mut Vec<Icon>, notice: Notice, draw: impl Fn(u32) -> Option<Vec<u32>>) {
    const DELETE: u32 = 2;
    const SET_VERSION: u32 = 4;
    if notice.action > SET_VERSION || notice.guid.as_ref().is_some_and(is_windows_own) {
        return;
    }
    let new = Icon {
        window: notice.window,
        id: notice.id,
        guid: notice.guid,
        callback: 0,
        version: 0,
        hidden: false,
        tip: String::new(),
        pictures: None,
    };
    let at = icons.iter().position(|icon| icon.is(&new));
    if notice.action == DELETE {
        if let Some(at) = at {
            icons.remove(at);
        }
        return;
    }
    let at = at.unwrap_or_else(|| {
        icons.push(new);
        icons.len() - 1
    });
    let icon = &mut icons[at];
    icon.window = notice.window;
    if notice.action == SET_VERSION {
        icon.version = notice.version;
        return;
    }
    icon.callback = notice.callback.unwrap_or(icon.callback);
    icon.hidden = notice.hidden.unwrap_or(icon.hidden);
    icon.tip = notice.tip.unwrap_or_else(|| std::mem::take(&mut icon.tip));
    if let Some(handle) = notice.icon {
        icon.pictures = draw(handle).map(for_both).or(icon.pictures.take());
    }
}

/// The picture for a dark background and for a bright one: a black or white one that would be lost there has its
/// greys turned over. Ones with colours stay as they are.
fn for_both(picture: Vec<u32>) -> [Arc<Vec<u32>>; 2] {
    let part = |pixel: u32, shift: u32| (pixel >> shift) & 0xff;
    let (mut light, mut cover) = (0u64, 0u64);
    let mut grey = true;
    for &pixel in &picture {
        let parts = [part(pixel, 16), part(pixel, 8), part(pixel, 0)];
        let (low, high) = (parts.into_iter().min().unwrap_or(0), parts.into_iter().max().unwrap_or(0));
        grey &= high - low <= 24;
        light += u64::from(high);
        cover += u64::from(part(pixel, 24));
    }
    let turned = |lost: bool| grey && lost && cover > 0;
    let (dark, bright) = (turned(light * 5 < cover * 2), turned(light * 5 > cover * 3));
    let same = Arc::new(picture);
    let turn = || {
        Arc::new(
            same.iter()
                .map(|&pixel| {
                    let alpha = part(pixel, 24);
                    let over = |shift: u32| alpha.saturating_sub(part(pixel, shift)) << shift;
                    alpha << 24 | over(16) | over(8) | over(0)
                })
                .collect(),
        )
    };
    [if dark { turn() } else { same.clone() }, if bright { turn() } else { same.clone() }]
}

/// What the program is told, as (wparam, lparam) pairs, for a click at `at` in the form its version asks for.
fn click_messages(icon: &Icon, right: bool, double: bool, at: (i32, i32)) -> Vec<(usize, isize)> {
    const SELECT: u32 = WM_USER;
    let mut messages = if right { vec![WM_RBUTTONDOWN, WM_RBUTTONUP] } else { vec![WM_LBUTTONDOWN, WM_LBUTTONUP] };
    if double && !right {
        messages[0] = WM_LBUTTONDBLCLK;
    }
    if icon.version >= 3 {
        messages.push(if right { WM_CONTEXTMENU } else { SELECT });
    }
    messages
        .into_iter()
        .map(|message| {
            if icon.version >= 4 {
                let place = (at.0 as u16 as usize) | (at.1 as u16 as usize) << 16;
                (place, (message | (icon.id & 0xffff) << 16) as isize)
            } else {
                (icon.id as usize, message as isize)
            }
        })
        .collect()
}

pub fn click(icon: &Icon, right: bool, double: bool) {
    // Windows Security says what it answers to only once, to the taskbar, when Windows starts: opened by its address.
    if icon.is_shield() {
        if !double {
            let _ = std::process::Command::new("explorer.exe").arg("windowsdefender:").spawn();
        }
        return;
    }
    if icon.callback == 0 {
        return;
    }
    let window = HWND(icon.window as *mut c_void);
    unsafe {
        let mut at = POINT::default();
        let _ = GetCursorPos(&mut at);
        let mut process = 0;
        GetWindowThreadProcessId(window, Some(&mut process));
        // Its menu closes on a click elsewhere only if it may come to the front.
        let _ = AllowSetForegroundWindow(process);
        for (wparam, lparam) in click_messages(icon, right, double, (at.x, at.y)) {
            let _ = PostMessageW(Some(window), icon.callback, WPARAM(wparam), LPARAM(lparam));
        }
    }
}

/// Set on the hidden window, to tell it from Explorer's.
const OURS: PCWSTR = w!("IsleBar");

/// Windows' own taskbar, not the hidden window of any Isle Bar.
pub fn taskbar() -> Option<HWND> {
    find(false)
}

/// The hidden window itself, for the watch to see whether it answers.
pub fn hidden() -> Option<HWND> {
    find(true)
}

fn find(ours: bool) -> Option<HWND> {
    let mut last = None;
    loop {
        let found = unsafe { FindWindowExW(None, last, w!("Shell_TrayWnd"), None) }.ok()?;
        if unsafe { GetPropW(found, OURS) }.is_invalid() != ours {
            return Some(found);
        }
        last = Some(found);
    }
}

type Draw = fn(HICON) -> Option<Vec<u32>>;
static DRAW: OnceLock<Draw> = OnceLock::new();

/// Begins to listen, on a thread of its own: programs wait for the answer.
pub fn listen(draw: Draw) {
    let _ = DRAW.set(draw);
    std::thread::spawn(|| unsafe {
        let Ok(instance) = GetModuleHandleW(None) else { return };
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(proc),
            hInstance: instance.into(),
            lpszClassName: w!("Shell_TrayWnd"),
            ..Default::default()
        };
        RegisterClassExW(&class);
        let style = WS_EX_TOOLWINDOW | WS_EX_TOPMOST;
        let made = CreateWindowExW(style, w!("Shell_TrayWnd"), None, WS_POPUP, 0, 0, 0, 0, None, None, Some(instance.into()), None);
        let Ok(window) = made else { return };
        // Programs with fewer rights than the bar must reach it too.
        let _ = SetPropW(window, OURS, Some(HANDLE(window.0)));
        let part = WNDCLASSEXW { lpfnWndProc: Some(part), lpszClassName: w!("TrayNotifyWnd"), ..class };
        RegisterClassExW(&part);
        // Never shown, like the window it is in.
        let _ = CreateWindowExW(
            Default::default(),
            w!("TrayNotifyWnd"),
            None,
            WS_CHILD,
            0,
            0,
            0,
            0,
            Some(window),
            None,
            Some(instance.into()),
            None,
        );
        let _ = ChangeWindowMessageFilterEx(window, WM_COPYDATA, MSGFLT_ALLOW, None);
        answer_as_taskbar(window);
        raise(window);
        SetTimer(Some(window), 1, 100, None);
        // As when Explorer starts: programs send their icons again.
        let again = RegisterWindowMessageW(w!("TaskbarCreated"));
        let _ = SendNotifyMessageW(HWND_BROADCAST, again, WPARAM(0), LPARAM(0));
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            DispatchMessageW(&message);
        }
    });
}

/// What programs read from the taskbar's window itself: where it is, where its icons are (some look for that part
/// inside it), and a few properties. Without the first of those, `ITaskbarList` fails, and with it every program that
/// shows progress on its button (all of WPF's: Discord's installer ended there). `scripts/conferir-isle-bar.ps1`
/// tells whether the answers are Explorer's.
fn answer_as_taskbar(window: HWND) {
    const PART: PCWSTR = w!("TrayNotifyWnd");
    let Some(taskbar) = taskbar() else { return };
    let inside = |window: HWND| unsafe { FindWindowExW(Some(window), None, PART, None) }.ok();
    let same_place = |from: Option<HWND>, to: Option<HWND>, parent: Option<HWND>| unsafe {
        let (Some(from), Some(to)) = (from, to) else { return };
        let (mut there, mut here, mut origin) = (RECT::default(), RECT::default(), RECT::default());
        if GetWindowRect(from, &mut there).is_err() || GetWindowRect(to, &mut here).is_err() || there == here {
            return;
        }
        if let Some(parent) = parent {
            let _ = GetWindowRect(parent, &mut origin);
        }
        let (width, height) = (there.right - there.left, there.bottom - there.top);
        let how = SWP_NOZORDER | SWP_NOACTIVATE;
        let _ = SetWindowPos(to, None, there.left - origin.left, there.top - origin.top, width, height, how);
    };
    same_place(Some(taskbar), Some(window), None);
    same_place(inside(taskbar), inside(window), Some(window));
    for name in [w!("TaskbandHWND"), w!("TaskbarMonitor"), w!("TaskbarDPI_AllTaskbars"), w!("TaskbarDPI_NotificationArea"), w!("TaskbarDPI_Deskband")] {
        unsafe {
            let value = GetPropW(taskbar, name);
            if !value.is_invalid() && GetPropW(window, name) != value {
                let _ = SetPropW(window, name, Some(value));
            }
        }
    }
}

/// The first found is the highest one.
unsafe fn raise(window: HWND) {
    unsafe {
        let _ = SetWindowPos(window, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

unsafe extern "system" fn proc(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match message {
            WM_TIMER => {
                // Again and again: Explorer may have started anew.
                answer_as_taskbar(window);
                raise(window);
                LRESULT(0)
            }
            WM_COPYDATA => {
                let mut answer = hand_on(message, wparam, lparam);
                let data = &*(lparam.0 as *const COPYDATASTRUCT);
                if data.dwData == 1 && !data.lpData.is_null() {
                    let bytes = std::slice::from_raw_parts(data.lpData.cast::<u8>(), data.cbData as usize);
                    if let Some(notice) = notice(bytes) {
                        // Windows has it already, and says no: the program would take that for a failure.
                        if notice.action == 0 {
                            answer = LRESULT(1);
                        }
                        let mut icons = ICONS.lock().unwrap_or_else(|e| e.into_inner());
                        note(&mut icons, notice, |handle| {
                            DRAW.get().and_then(|draw| draw(HICON(handle as i32 as isize as *mut c_void)))
                        });
                    }
                }
                answer
            }
            // Programs also talk to the taskbar with messages of its own, minimize all windows and ask to shut down.
            // Closing must not reach ours.
            WM_COMMAND | WM_SYSCOMMAND | WM_CLOSE => {
                if let Some(taskbar) = taskbar() {
                    let _ = PostMessageW(Some(taskbar), message, wparam, lparam);
                }
                LRESULT(0)
            }
            _ if message >= WM_USER => hand_on(message, wparam, lparam),
            _ => DefWindowProcW(window, message, wparam, lparam),
        }
    }
}

unsafe extern "system" fn part(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

unsafe fn hand_on(message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let Some(taskbar) = taskbar() else { return LRESULT(0) };
    let mut answer = 0;
    unsafe {
        SendMessageTimeoutW(taskbar, message, wparam, lparam, SMTO_ABORTIFHUNG, 2000, Some(&mut answer));
    }
    LRESULT(answer as isize)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(action: u32, flags: u32, tip: &str) -> Vec<u8> {
        let mut bytes = vec![0u8; 8 + 956];
        let mut put = |at: usize, value: u32| bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
        put(4, action);
        put(8 + 4, 0x1234);
        put(8 + 8, 7);
        put(8 + 12, flags);
        put(8 + 16, 0x401);
        put(8 + 20, 99);
        put(8 + 800, 4);
        for (i, unit) in tip.encode_utf16().enumerate() {
            bytes[8 + 24 + i * 2..][..2].copy_from_slice(&unit.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn an_icon_is_added_changed_and_deleted() {
        let mut icons = Vec::new();
        let mut tell = |action, flags, tip| {
            note(&mut icons, notice(&message(action, flags, tip)).unwrap(), |handle| Some(vec![handle]));
            icons.clone()
        };
        let added = tell(0, 1 | 2 | 4, "Olá");
        assert_eq!((added.len(), added[0].tip.as_str(), added[0].callback), (1, "Olá", 0x401));
        assert!(added[0].pictures.is_some());
        assert_eq!(tell(4, 0, "")[0].version, 4);
        let changed = tell(1, 4, "Novo");
        assert_eq!((changed.len(), changed[0].tip.as_str(), changed[0].version), (1, "Novo", 4));
        assert!(changed[0].pictures.is_some());
        assert!(tell(2, 0, "").is_empty());
    }

    #[test]
    fn only_icons_without_colour_turn_over_where_they_would_be_lost() {
        let black = for_both(vec![0xff00_0000, 0]);
        assert_eq!((black[0][0], black[0][1], black[1][0]), (0xffff_ffff, 0, 0xff00_0000));
        let white = for_both(vec![0x80_80_80_80]);
        assert_eq!((white[0][0], white[1][0]), (0x80_80_80_80, 0x8000_0000));
        let blue = for_both(vec![0xff00_0080]);
        assert_eq!((blue[0][0], blue[1][0]), (0xff00_0080, 0xff00_0080));
    }

    #[test]
    fn windows_own_sound_icon_is_left_out() {
        let mut bytes = message(0, 1 | 2 | 0x20, "");
        // {7820AE73-23E3-4229-82C1-E41CB67D5B9C}, where NOTIFYICONDATAW has it.
        bytes[8 + 936..8 + 952].copy_from_slice(&[
            0x73, 0xae, 0x20, 0x78, 0xe3, 0x23, 0x29, 0x42, 0x82, 0xc1, 0xe4, 0x1c, 0xb6, 0x7d, 0x5b, 0x9c,
        ]);
        let mut icons = Vec::new();
        note(&mut icons, notice(&bytes).unwrap(), |_| Some(vec![0]));
        assert!(icons.is_empty());
    }

    #[test]
    fn a_short_message_is_refused() {
        assert_eq!(notice(&[0; 12]), None);
    }

    #[test]
    fn clicks_take_the_form_the_program_asked_for() {
        let mut icons = Vec::new();
        note(&mut icons, notice(&message(0, 1, "")).unwrap(), |_| None);
        assert_eq!(click_messages(&icons[0], false, false, (5, 6)), [(7, 0x201), (7, 0x202)]);
        icons[0].version = 4;
        let place = 5 | 6 << 16;
        let id = 7 << 16;
        assert_eq!(
            click_messages(&icons[0], true, false, (5, 6)),
            [(place, id | 0x204), (place, id | 0x205), (place, id | 0x7b)]
        );
    }
}

/// Whether `window` belongs to a running `isle.exe`.
fn made_by_isle(window: isize) -> bool {
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW};
    use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
    use windows::core::PWSTR;
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(HWND(window as *mut c_void), Some(&mut pid));
        let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return false };
        let mut buffer = [0u16; 520];
        let mut size = buffer.len() as u32;
        let ok = QueryFullProcessImageNameW(process, PROCESS_NAME_FORMAT(0), PWSTR(buffer.as_mut_ptr()), &mut size).is_ok();
        let _ = windows::Win32::Foundation::CloseHandle(process);
        ok && String::from_utf16_lossy(&buffer[..size as usize]).to_lowercase().ends_with("\\isle.exe")
    }
}
