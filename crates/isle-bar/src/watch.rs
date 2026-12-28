//! `isle-bar --watch`: keeps the bar open, and Windows' own taskbar within reach. It is a process of its own, so
//! that it works even when the bar is stuck. Ctrl+Alt+Shift+B closes the bar and shows Windows' taskbar; the same
//! keys again bring the bar back. So does the keyboard's search key (Fn+F12 on Caio's).

use std::os::windows::process::CommandExt;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, LPARAM, WPARAM};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey, VK_BROWSER_SEARCH,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, FindWindowW, GetMessageW, MSG, SMTO_ABORTIFHUNG, SW_SHOWNA, SendMessageTimeoutW, SetTimer,
    IsWindowVisible, SW_HIDE, ShowWindowAsync, WM_HOTKEY, WM_NULL, WM_TIMER,
};
use windows::core::w;

/// How often the bar may fall in a minute before it is left closed.
const FALLS: usize = 3;
/// Looks in a row, a second apart, at which the bar does not answer.
const SILENT: u32 = 3;

struct Watch {
    bar: Option<Child>,
    /// Whether the bar should be open.
    wanted: bool,
    falls: Vec<Instant>,
    silent: u32,
    /// The bar answered at the last look, and is to be the only one.
    alone: bool,
    /// When the keys last switched the two.
    switched: Option<Instant>,
}

impl Watch {
    fn open(&mut self) {
        const NO_WINDOW: u32 = 0x0800_0000;
        self.silent = 0;
        self.bar = std::env::current_exe()
            .and_then(|exe| Command::new(exe).creation_flags(NO_WINDOW).spawn())
            .ok();
    }

    fn close(&mut self) {
        self.alone = false;
        if let Some(mut bar) = self.bar.take() {
            let _ = bar.kill();
            let _ = bar.wait();
        }
        show_taskbar();
    }

    fn switch(&mut self) {
        // Twice at once would undo itself before anyone saw it.
        if self.switched.is_some_and(|at| at.elapsed() < Duration::from_millis(500)) {
            return;
        }
        self.switched = Some(Instant::now());
        if self.wanted {
            self.wanted = false;
            self.close();
        } else {
            self.falls.clear();
            self.wanted = true;
            self.look();
        }
    }

    /// Explorer without its taskbar is starting: a second window of that class could keep it from being the shell. The
    /// bar goes away until the real one is there.
    fn follow_explorer(&mut self) {
        if self.wanted && self.bar.is_some() && crate::tray::taskbar().is_none() {
            self.close();
        }
    }

    fn look(&mut self) {
        if !self.wanted {
            return;
        }
        if self.bar.is_none() {
            if crate::tray::taskbar().is_some() {
                self.open();
            }
            return;
        }
        let ended = self.bar.as_mut().is_none_or(|bar| !matches!(bar.try_wait(), Ok(None)));
        self.silent = if ended || answers() { 0 } else { self.silent + 1 };
        if !ended && self.silent < SILENT {
            // Never without either: only once the bar is there.
            let alone = self.silent == 0 && alone();
            if self.alone && !alone && self.silent == 0 {
                show_taskbar();
            }
            self.alone = alone;
            return;
        }
        self.close();
        self.falls.push(Instant::now());
        if too_many(&mut self.falls, Instant::now()) {
            self.wanted = false;
        } else {
            self.open();
        }
    }
}

/// Whether Windows' taskbar is to stay hidden while the bar is open: there is a file for it, `sem-barra-do-windows`,
/// beside the pins. Without the file it comes back within a second.
pub fn alone() -> bool {
    crate::pins::folder().join("sem-barra-do-windows").exists()
}

fn hide_taskbar() {
    if let Some(taskbar) = crate::tray::taskbar() {
        unsafe {
            if IsWindowVisible(taskbar).as_bool() {
                let _ = ShowWindowAsync(taskbar, SW_HIDE);
            }
        }
    }
}

fn too_many(falls: &mut Vec<Instant>, now: Instant) -> bool {
    falls.retain(|fall| now.duration_since(*fall) < Duration::from_secs(60));
    falls.len() >= FALLS
}

fn show_taskbar() {
    if let Some(taskbar) = crate::tray::taskbar() {
        unsafe {
            let _ = ShowWindowAsync(taskbar, SW_SHOWNA);
        }
    }
}

fn answers() -> bool {
    unsafe {
        // The hidden window too: other programs wait for it.
        let windows = [FindWindowW(w!("IsleBar"), None).ok(), crate::tray::hidden()];
        windows.into_iter().all(|window| {
            window.is_some_and(|window| {
                SendMessageTimeoutW(window, WM_NULL, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, 1000, None).0 != 0
            })
        })
    }
}

pub fn run() {
    unsafe {
        let one = CreateMutexW(None, false, w!("IsleBarWatch"));
        if one.is_err() || GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }
        let mut watch = Watch { bar: None, wanted: false, falls: Vec::new(), silent: 0, alone: false, switched: None };
        let keys = MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT;
        if let Err(error) = RegisterHotKey(None, 1, keys, u32::from(b'B')) {
            // Without the keys there is no way back to the taskbar: better no bar.
            eprintln!("Ctrl+Alt+Shift+B: {error}");
            std::process::exit(2);
        }
        // The Fn key itself never reaches Windows. Taken by another program, the keys above are enough.
        let _ = RegisterHotKey(None, 2, MOD_NOREPEAT, u32::from(VK_BROWSER_SEARCH.0));
        // At logon the taskbar may not be there yet.
        watch.wanted = true;
        watch.look();
        let look = SetTimer(None, 0, 1000, None);
        // Explorer shows its taskbar again by itself.
        SetTimer(None, 0, 50, None);
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            match message.message {
                WM_HOTKEY => watch.switch(),
                WM_TIMER if message.wParam.0 == look => watch.look(),
                WM_TIMER => {
                    watch.follow_explorer();
                    if watch.alone {
                        hide_taskbar();
                    }
                }
                _ => {
                    DispatchMessageW(&message);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_gives_up_after_three_falls_in_a_minute() {
        let now = Instant::now() + Duration::from_secs(300);
        let ago = |seconds| now - Duration::from_secs(seconds);
        assert!(!too_many(&mut vec![ago(200), ago(90), ago(10), ago(0)], now));
        assert!(too_many(&mut vec![ago(50), ago(10), ago(0)], now));
    }
}
