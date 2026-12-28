// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 zickrian

//! Pedrisco's icon in the notification area: a click opens the Stenner Agent app. It asks the app's local API
//! (`POST /v1/open`, with the token in `%APPDATA%\Stenner Agent\isle-token.txt`); if that does not answer, it starts
//! the app's program again, which brings its window forward. While the app runs it has an icon of its own there, so
//! this one is only shown while the app is closed.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateCompatibleDC, CreateDIBSection,
    DIB_RGB_COLORS, DeleteDC, DeleteObject,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION,
    NOTIFYICON_VERSION_4, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, DestroyIcon, HICON, ICONINFO};

use super::tray::{TRAY_MESSAGE, taskbar_scale};

/// The icon's id: Isle's is 1 and the controller's 2.
pub const ICON_ID: u32 = 3;
const TIP: &str = "Stenner Agent";
const API: &str = "127.0.0.1:8771";

/// The app's program, which has the same icon there while it runs.
const PROGRAM: &str = "Stenner Agent.exe";
/// How often the app is looked for.
pub const LOOK_MS: u32 = 3000;

/// Pedrisco drawn at the sizes the notification area asks for (B, G, R, A per pixel).
const SIZES: [(i32, &[u8]); 6] = [
    (16, include_bytes!("../../assets/pedrisco-16.bgra")),
    (20, include_bytes!("../../assets/pedrisco-20.bgra")),
    (24, include_bytes!("../../assets/pedrisco-24.bgra")),
    (32, include_bytes!("../../assets/pedrisco-32.bgra")),
    (48, include_bytes!("../../assets/pedrisco-48.bgra")),
    (64, include_bytes!("../../assets/pedrisco-64.bgra")),
];

pub struct PedriscoTray {
    hwnd: HWND,
    icon: HICON,
    side: i32,
    shown: bool,
}

impl PedriscoTray {
    pub fn new(hwnd: HWND) -> Self {
        Self {
            hwnd,
            icon: HICON::default(),
            side: 0,
            shown: false,
        }
    }

    /// The icon there while the app is closed, and gone while it runs.
    pub fn follow_agent(&mut self) {
        match (agent_runs(), self.shown) {
            (true, true) => {
                unsafe {
                    let _ = Shell_NotifyIconW(NIM_DELETE, &self.data());
                }
                self.shown = false;
            }
            (false, false) => self.add(),
            _ => {}
        }
    }

    /// Explorer started again: its notification area is new and empty.
    pub fn again(&mut self) {
        self.shown = false;
        self.follow_agent();
    }

    fn add(&mut self) {
        self.draw();
        let mut data = self.data();
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP;
        unsafe {
            let _ = Shell_NotifyIconW(NIM_ADD, &data);
            data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            let _ = Shell_NotifyIconW(NIM_SETVERSION, &data);
        }
        self.shown = true;
    }

    /// The scale changed: the icon drawn again at the size that fits.
    pub fn refresh(&mut self) {
        if self.shown && self.draw() {
            let mut data = self.data();
            data.uFlags = NIF_ICON;
            unsafe {
                let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
            }
        }
    }

    fn draw(&mut self) -> bool {
        let want = (16.0 * taskbar_scale()).round() as i32;
        let (side, pixels) = SIZES
            .iter()
            .find(|(side, _)| *side >= want)
            .copied()
            .unwrap_or(SIZES[SIZES.len() - 1]);
        if side == self.side && !self.icon.is_invalid() {
            return false;
        }
        let Some(icon) = make_icon(side, pixels) else {
            return false;
        };
        let old = std::mem::replace(&mut self.icon, icon);
        self.side = side;
        if !old.is_invalid() {
            unsafe {
                let _ = DestroyIcon(old);
            }
        }
        true
    }

    fn data(&self) -> NOTIFYICONDATAW {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: ICON_ID,
            uCallbackMessage: TRAY_MESSAGE,
            hIcon: self.icon,
            ..Default::default()
        };
        for (to, from) in data.szTip.iter_mut().zip(TIP.encode_utf16()) {
            *to = from;
        }
        data
    }
}

impl Drop for PedriscoTray {
    fn drop(&mut self) {
        unsafe {
            if self.shown {
                let _ = Shell_NotifyIconW(NIM_DELETE, &self.data());
            }
            if !self.icon.is_invalid() {
                let _ = DestroyIcon(self.icon);
            }
        }
    }
}

fn make_icon(side: i32, pixels: &[u8]) -> Option<HICON> {
    if pixels.len() != (side * side * 4) as usize {
        return None;
    }
    unsafe {
        let dc = CreateCompatibleDC(None);
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: side,
                biHeight: -side,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        let Ok(color) = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0)
        else {
            let _ = DeleteDC(dc);
            return None;
        };
        // Icons want their colours premultiplied by the alpha.
        let target = std::slice::from_raw_parts_mut(bits.cast::<u8>(), pixels.len());
        for (to, from) in target.chunks_exact_mut(4).zip(pixels.chunks_exact(4)) {
            let alpha = u32::from(from[3]);
            for channel in 0..3 {
                to[channel] = (u32::from(from[channel]) * alpha / 255) as u8;
            }
            to[3] = from[3];
        }
        let mask = CreateBitmap(side, side, 1, 1, None);
        let icon = CreateIconIndirect(&ICONINFO {
            fIcon: true.into(),
            hbmMask: mask,
            hbmColor: color,
            ..Default::default()
        });
        let _ = DeleteObject(mask.into());
        let _ = DeleteObject(color.into());
        let _ = DeleteDC(dc);
        icon.ok()
    }
}

/// Whether the Stenner Agent app is running (its window may be hidden).
fn agent_runs() -> bool {
    let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
        return false;
    };
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut found = false;
    let mut more = unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok();
    while more && !found {
        let name = &entry.szExeFile;
        let length = name.iter().position(|&c| c == 0).unwrap_or(name.len());
        found = String::from_utf16_lossy(&name[..length]).eq_ignore_ascii_case(PROGRAM);
        more = unsafe { Process32NextW(snapshot, &mut entry) }.is_ok();
    }
    unsafe {
        let _ = CloseHandle(snapshot);
    }
    found
}

/// Opens the Stenner Agent app, without waiting for it (the API call or the program run on their own thread).
pub fn open_agent() {
    std::thread::spawn(|| {
        if !ask_api() {
            start_program();
        }
    });
}

fn ask_api() -> bool {
    let Some(appdata) = std::env::var_os("APPDATA") else {
        return false;
    };
    let Ok(token) = std::fs::read_to_string(
        std::path::Path::new(&appdata).join(r"Stenner Agent\isle-token.txt"),
    ) else {
        return false;
    };
    let token = token.trim();
    let Ok(address) = API.parse::<SocketAddr>() else {
        return false;
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&address, Duration::from_millis(800)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let request = format!(
        "POST /v1/open HTTP/1.1\r\nHost: {API}\r\nX-Stenner-Token: {token}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    );
    if stream.write_all(request.as_bytes()).is_err() {
        return false;
    }
    let mut head = [0u8; 12];
    stream.read_exact(&mut head).is_ok() && head.starts_with(b"HTTP/1.1 2")
}

fn start_program() {
    let Some(local) = std::env::var_os("LOCALAPPDATA") else {
        return;
    };
    let program = std::path::Path::new(&local).join(r"Programs\Stenner Agent\Stenner Agent.exe");
    if program.exists() {
        let _ = std::process::Command::new(program).spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pictures_have_their_size() {
        for (side, pixels) in SIZES {
            assert_eq!(pixels.len(), (side * side * 4) as usize);
        }
    }
}
