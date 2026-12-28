// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 zickrian

//! A gamepad in the notification area for each of the first two game controllers connected, and one for any more, in
//! the taskbar's own colour. Each sends what Isle's icon sends (a click opens the island,
//! a right-click its menu).

use windows::Win32::Foundation::{COLORREF, HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CLIP_DEFAULT_PRECIS, CreateBitmap,
    CreateCompatibleDC, CreateDIBSection, CreateFontW, DEFAULT_CHARSET, DIB_RGB_COLORS, DT_CENTER,
    DT_NOCLIP, DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject, DrawTextW, GdiFlush,
    OUT_DEFAULT_PRECIS, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION,
    NOTIFYICON_VERSION_4, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{CreateIconIndirect, DestroyIcon, HICON, ICONINFO};
use windows::core::w;

use super::tray::{TRAY_MESSAGE, taskbar_scale};
use crate::devices::Device;

/// The first two controllers' icons, and the others' (3 is Pedrisco's).
const ICON_IDS: [u32; 3] = [2, 4, 5];
/// The gamepad in Windows' icon fonts (Segoe Fluent Icons, and Segoe MDL2 Assets on Windows 10).
const GAMEPAD: u16 = 0xE7FC;

/// What the icon was drawn for: its side in pixels, and whether the taskbar is light.
type Drawn = (i32, bool);

pub struct PadTrays([PadTray; 3]);

impl PadTrays {
    pub fn new(hwnd: HWND) -> Self {
        Self(ICON_IDS.map(|id| PadTray::new(hwnd, id)))
    }

    /// The devices are these: an icon for each of the first two controllers, and one for any more.
    pub fn show(&mut self, devices: &[Device]) {
        let pads: Vec<Device> = devices.iter().filter(|device| device.is_pad()).cloned().collect();
        let mut left = &pads[..];
        for (tray, most) in self.0.iter_mut().zip([1, 1, usize::MAX]) {
            let (here, rest) = left.split_at(most.min(left.len()));
            tray.show(tip(here));
            left = rest;
        }
    }

    pub fn add(&mut self) {
        self.0.iter_mut().for_each(PadTray::add);
    }

    pub fn refresh(&mut self) {
        self.0.iter_mut().for_each(PadTray::refresh);
    }
}

struct PadTray {
    hwnd: HWND,
    id: u32,
    /// The tooltip shown, while the icon is.
    tip: Option<String>,
    icon: HICON,
    drawn: Drawn,
}

impl PadTray {
    fn new(hwnd: HWND, id: u32) -> Self {
        Self {
            hwnd,
            id,
            tip: None,
            icon: HICON::default(),
            drawn: (0, false),
        }
    }

    /// The icon there while it has a `tip`.
    fn show(&mut self, tip: Option<String>) {
        if tip == self.tip {
            return;
        }
        let was = self.tip.is_some();
        self.tip = tip;
        match (was, self.tip.is_some()) {
            (false, true) => self.add(),
            (true, true) => {
                self.send(NIF_TIP | NIF_SHOWTIP);
            }
            (false, false) => {}
            _ => unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &self.data());
            },
        }
    }

    /// Shows the icon again, if it is to be there (Explorer restarted: its taskbar is new and empty).
    pub fn add(&mut self) {
        if self.tip.is_none() {
            return;
        }
        self.draw();
        let mut data = self.data();
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP;
        unsafe {
            let _ = Shell_NotifyIconW(NIM_ADD, &data);
            data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            let _ = Shell_NotifyIconW(NIM_SETVERSION, &data);
        }
    }

    /// The taskbar turned light or dark, or changed scale: the icon drawn again for it.
    pub fn refresh(&mut self) {
        if self.tip.is_some() && self.draw() {
            self.send(NIF_ICON);
        }
    }

    fn send(&self, flags: windows::Win32::UI::Shell::NOTIFY_ICON_DATA_FLAGS) {
        let mut data = self.data();
        data.uFlags = flags;
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
        }
    }

    /// Draws the icon for the taskbar as it is now; whether that changed it.
    fn draw(&mut self) -> bool {
        let side = (16.0 * taskbar_scale()).round().clamp(16.0, 64.0) as i32;
        let now = (side, light_taskbar());
        if now == self.drawn && !self.icon.is_invalid() {
            return false;
        }
        let Some(icon) = gamepad(side, now.1) else {
            return false;
        };
        let old = std::mem::replace(&mut self.icon, icon);
        self.drawn = now;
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
            uID: self.id,
            uCallbackMessage: TRAY_MESSAGE,
            hIcon: self.icon,
            ..Default::default()
        };
        // Its last place stays zero: the text's end.
        let room = data.szTip.len() - 1;
        let tip = self.tip.as_deref().unwrap_or_default();
        for (to, from) in data.szTip[..room].iter_mut().zip(tip.encode_utf16()) {
            *to = from;
        }
        data
    }
}

impl Drop for PadTray {
    fn drop(&mut self) {
        unsafe {
            if self.tip.is_some() {
                let _ = Shell_NotifyIconW(NIM_DELETE, &self.data());
            }
            if !self.icon.is_invalid() {
                let _ = DestroyIcon(self.icon);
            }
        }
    }
}

/// The tooltip for the controllers among `devices`, a line each; None with no controller.
fn tip(devices: &[Device]) -> Option<String> {
    let lines: Vec<String> = devices
        .iter()
        .filter(|device| device.is_pad())
        .map(|pad| match pad.battery {
            Some(level) => format!("{}: {level}% de bateria", pad.name),
            None => pad.name.clone(),
        })
        .collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// Whether the taskbar is light (Windows' own colour mode, not the apps').
fn light_taskbar() -> bool {
    let mut light = 0u32;
    let mut size = size_of::<u32>() as u32;
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut light).cast()),
            Some(&mut size),
        )
    };
    read.is_ok() && light != 0
}

/// The gamepad `side` pixels wide, black for a light taskbar and white for a dark one.
fn gamepad(side: i32, light: bool) -> Option<HICON> {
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
        let face = if fluent() {
            w!("Segoe Fluent Icons")
        } else {
            w!("Segoe MDL2 Assets")
        };
        let font = CreateFontW(
            -side,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            0,
            face,
        );
        let old_bitmap = SelectObject(dc, color.into());
        let old_font = SelectObject(dc, font.into());
        SetBkMode(dc, TRANSPARENT);
        SetTextColor(dc, COLORREF(0x00FF_FFFF));
        let mut area = RECT {
            left: 0,
            top: 0,
            right: side,
            bottom: side,
        };
        DrawTextW(
            dc,
            &mut [GAMEPAD],
            &mut area,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
        );
        let _ = GdiFlush();
        // White on black, so how white a pixel is is how much of it the glyph covers: its opacity.
        let pixels = std::slice::from_raw_parts_mut(bits.cast::<u32>(), (side * side) as usize);
        let ink = if light { 0 } else { 0x00FF_FFFF };
        for pixel in pixels.iter_mut() {
            let opacity = *pixel & 0xFF;
            *pixel = (opacity << 24) | ink;
        }
        SelectObject(dc, old_font);
        SelectObject(dc, old_bitmap);
        let mask = CreateBitmap(side, side, 1, 1, None);
        let icon = CreateIconIndirect(&ICONINFO {
            fIcon: true.into(),
            hbmMask: mask,
            hbmColor: color,
            ..Default::default()
        });
        let _ = DeleteObject(mask.into());
        let _ = DeleteObject(color.into());
        let _ = DeleteObject(font.into());
        let _ = DeleteDC(dc);
        icon.ok()
    }
}

/// Whether Windows has Segoe Fluent Icons (Windows 11).
fn fluent() -> bool {
    std::env::var_os("SystemRoot").is_some_and(|root| {
        std::path::Path::new(&root)
            .join(r"Fonts\SegoeIcons.ttf")
            .exists()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devices::device_icon;

    fn device(name: &str, icon: &'static str, battery: Option<u8>) -> Device {
        Device {
            id: name.into(),
            name: name.into(),
            icon,
            battery,
        }
    }

    #[test]
    fn only_controllers_are_in_the_tooltip() {
        let pad = device_icon("input-gaming");
        let mouse = device("Mouse", device_icon("input-mouse"), Some(50));
        assert_eq!(tip(&[]), None);
        assert_eq!(tip(std::slice::from_ref(&mouse)), None);
        assert_eq!(
            tip(&[
                mouse,
                device("Controle 1", pad, Some(85)),
                device("Controle 2", pad, None)
            ]),
            Some("Controle 1: 85% de bateria\nControle 2".into())
        );
    }

    #[test]
    fn the_gamepad_is_drawn() {
        for light in [false, true] {
            let icon = gamepad(24, light).expect("an icon");
            unsafe {
                let _ = DestroyIcon(icon);
            }
        }
    }
}
