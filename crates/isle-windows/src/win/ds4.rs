// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 zickrian

//! The battery of a DualShock 4 over Bluetooth, or of a pad that works as one (a GameSir Nova Lite started with
//! B + Home). It comes along with the buttons, in input report 0x11: its byte 32 has the level in the low half, 0 to
//! 10, and the cable in bit 4. Only ever listened to, and never asked: a Nova Lite stops answering anything, its Home
//! button too, once it is asked for a feature report. A pad left alone may send nothing. Blocking: call off the
//! island's thread.

use std::time::{Duration, Instant};

use windows::Devices::Enumeration::DeviceInformation;
use windows::Devices::HumanInterfaceDevice::HidDevice;
use windows::Win32::Foundation::{CloseHandle, GENERIC_READ, HANDLE};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING, ReadFile,
};
use windows::Win32::System::IO::OVERLAPPED;
use windows::Win32::System::Threading::CreateEventW;
use windows::core::{GUID, HSTRING, Interface};

use super::gamesir::wait;

const VID: u16 = 0x054C;
const PADS: [u16; 2] = [0x05C4, 0x09CC];
/// The longest input report it sends over Bluetooth.
const REPORT: usize = 547;
/// How long a pad is waited for: one left alone sends nothing, until a button or a stick moves.
const WAIT: Duration = Duration::from_secs(25);
/// How long it is listened to from its first report on.
const LISTEN: Duration = Duration::from_millis(800);
/// Reports enough to tell a level from the one beside it, between which it wavers.
const ENOUGH: u32 = 60;

/// The level (0 to 10) in an input report, its id first, and whether the pad is on a cable.
fn level(report: &[u8]) -> Option<(u8, bool)> {
    if report.len() < 78 || report[0] != 0x11 {
        return None;
    }
    let status = report[32];
    Some(((status & 0x0F).min(10), status & 0x10 != 0))
}

/// The percent to show for `level`, after `before`: a battery off the cable doesn't gain a step, it wavers.
pub fn percent(before: Option<u8>, (level, cable): (u8, bool)) -> u8 {
    let now = (level * 10 + 5).min(100);
    match before {
        Some(before) if !cable && now > before && now - before <= 10 => before,
        _ => now,
    }
}

/// What each pad connected says by itself now, by its container.
pub fn read() -> Vec<(GUID, (u8, bool))> {
    let mut pads = Vec::new();
    for pid in PADS {
        let Ok(selector) = HidDevice::GetDeviceSelectorVidPid(1, 5, VID, pid) else {
            continue;
        };
        let Ok(found) =
            DeviceInformation::FindAllAsyncAqsFilter(&selector).and_then(|op| op.join())
        else {
            continue;
        };
        for info in found {
            let Ok(path) = info.Id() else { continue };
            let Some(container) = container(&info) else {
                continue;
            };
            pads.push((container, path));
        }
    }
    // Side by side: each is waited for.
    std::thread::scope(|scope| {
        let listening: Vec<_> = pads
            .iter()
            .map(|(container, path)| (*container, scope.spawn(move || listen(path))))
            .collect();
        listening
            .into_iter()
            .filter_map(|(container, pad)| Some((container, pad.join().ok()??)))
            .collect()
    })
}

fn container(info: &DeviceInformation) -> Option<GUID> {
    let value = info
        .Properties()
        .ok()?
        .Lookup(&HSTRING::from("System.Devices.ContainerId"))
        .ok()?;
    value
        .cast::<windows::Foundation::IPropertyValue>()
        .ok()?
        .GetGuid()
        .ok()
}

/// The level most of the reports have that the pad at `path` sends in a moment, once it sends any.
fn listen(path: &HSTRING) -> Option<(u8, bool)> {
    unsafe {
        let device = CreateFileW(
            path,
            GENERIC_READ.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_OVERLAPPED,
            None,
        )
        .ok()?;
        let event = CreateEventW(None, true, false, None).ok();
        let reading = event.and_then(|event| most(device, event));
        if let Some(event) = event {
            let _ = CloseHandle(event);
        }
        let _ = CloseHandle(device);
        reading
    }
}

unsafe fn most(device: HANDLE, event: HANDLE) -> Option<(u8, bool)> {
    let mut counts = [0u32; 11];
    let mut on_cable = false;
    let mut end = Instant::now() + WAIT;
    while let Some(left) = end.checked_duration_since(Instant::now())
        && counts.iter().sum::<u32>() < ENOUGH
    {
        let mut report = [0u8; REPORT];
        let mut overlapped = OVERLAPPED {
            hEvent: event,
            ..Default::default()
        };
        unsafe {
            if ReadFile(device, Some(&mut report), None, Some(&mut overlapped)).is_err()
                && !wait(device, event, &mut overlapped, left)
            {
                break;
            }
        }
        if let Some((level, cable)) = level(&report) {
            if counts.iter().all(|&count| count == 0) {
                end = Instant::now() + LISTEN;
            }
            counts[usize::from(level)] += 1;
            on_cable = cable;
        }
    }
    let (level, count) = (0..).zip(counts).max_by_key(|(_, count)| *count)?;
    (count > 0).then_some((level, on_cable))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_level_is_read_from_a_full_report() {
        // As a Nova Lite sent it on 27/12/2026, its first 33 bytes.
        let mut report = [0u8; REPORT];
        report[..7].copy_from_slice(&[0x11, 0xC0, 0x00, 0x80, 0x7F, 0x80, 0x7F]);
        report[32] = 0x06;
        assert_eq!(level(&report), Some((6, false)));
        report[32] = 0x1B;
        assert_eq!(level(&report), Some((10, true)));
        report[0] = 0x01;
        assert_eq!(level(&report), None);
    }

    #[test]
    fn a_wavering_level_does_not_go_up() {
        assert_eq!(percent(None, (6, false)), 65);
        assert_eq!(percent(Some(65), (5, false)), 55);
        assert_eq!(percent(Some(55), (6, false)), 55);
        assert_eq!(percent(Some(55), (6, true)), 65);
        assert_eq!(percent(Some(55), (9, false)), 95);
        assert_eq!(percent(None, (10, false)), 100);
    }
}
