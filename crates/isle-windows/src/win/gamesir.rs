// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 zickrian

//! GameSir pads' battery over their vendor HID collection (usage page FF7A, usage 1, 65-byte reports): the Nova 2
//! and the Nova family on a 2.4 GHz receiver, which Windows shows as an XInput pad on a cable with no battery to
//! say. The question and the answer are from BatteryHub (github.com/ferloom/Wireless-Device-Battery-Monitor,
//! GPL-3.0, its `drivers/gamesir.rs`, captured and compared with GameSir's app):
//!   request  00 01 01 00 ...
//!   reply    00 [1] = 01, [2..8] the pad's address (zeros: nothing linked), [19] level %, FF while charging
//! The status frames streamed on the same collection (F4 ..) are skipped. Blocking: call off the island's thread.

use std::time::{Duration, Instant};

use windows::Devices::Enumeration::DeviceInformation;
use windows::Devices::HumanInterfaceDevice::HidDevice;
use windows::Win32::Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, WAIT_OBJECT_0};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING, ReadFile,
    WriteFile,
};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::core::HSTRING;

const VID: u16 = 0x3537;
/// The pads that answer it: the Nova 2 (1098), the Nova Vision receiver (10BD), and the others BatteryHub lists.
/// Not 1040: Caio's Nova Lite receivers never answer it (see `gamesir_pads`).
const PADS: [u16; 6] = [0x1098, 0x10BD, 0x100F, 0x1141, 0x105A, 0x10BE];
/// Of those, the ones whose level byte has the charging flag in bit 7.
const BIT7_PADS: [u16; 3] = [0x1141, 0x105A, 0x10BE];
const PAGE: u16 = 0xFF7A;
const WAIT: Duration = Duration::from_millis(600);

/// What a pad said: its level (0 to 100; None while it charges and gives none), and whether it charges.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading {
    pub percent: Option<u8>,
    pub charging: bool,
}

/// A status reply (report id already stripped): the reading, or None for another frame or a receiver with nothing
/// linked.
pub fn reply(r: &[u8], bit7: bool) -> Option<Reading> {
    if r.len() < 19 || r[0] != 0x01 || r[2..7].iter().all(|&b| b == 0) {
        return None;
    }
    let level = r[18];
    let (level, charging) = if bit7 {
        (level & 0x7F, level & 0x80 != 0)
    } else {
        (level, level == 0xFF)
    };
    match level {
        _ if !bit7 && charging => Some(Reading { percent: None, charging: true }),
        1..=100 => Some(Reading { percent: Some(level), charging }),
        _ => None,
    }
}

/// The reading of every GameSir pad linked now (one is enough to tell: the first).
pub fn read() -> Vec<Reading> {
    let mut readings = Vec::new();
    for pid in PADS {
        let Ok(selector) = HidDevice::GetDeviceSelectorVidPid(PAGE, 1, VID, pid) else {
            continue;
        };
        let Ok(found) = DeviceInformation::FindAllAsyncAqsFilter(&selector).and_then(|op| op.join()) else {
            continue;
        };
        for info in found {
            let Ok(path) = info.Id() else { continue };
            if let Some(reading) = ask(&path, BIT7_PADS.contains(&pid)) {
                readings.push(reading);
                break;
            }
        }
    }
    readings
}

/// Asks the collection at `path`.
fn ask(path: &HSTRING, bit7: bool) -> Option<Reading> {
    unsafe {
        let device = CreateFileW(
            path,
            GENERIC_READ.0 | GENERIC_WRITE.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_OVERLAPPED,
            None,
        )
        .ok()?;
        let event = CreateEventW(None, true, false, None).ok();
        let reading = event.and_then(|event| converse(device, event, bit7));
        if let Some(event) = event {
            let _ = CloseHandle(event);
        }
        let _ = CloseHandle(device);
        reading
    }
}

unsafe fn converse(device: HANDLE, event: HANDLE, bit7: bool) -> Option<Reading> {
    // The request: report id 0, then 01 01.
    let mut request = [0u8; 65];
    request[1] = 0x01;
    request[2] = 0x01;
    let mut overlapped = OVERLAPPED {
        hEvent: event,
        ..Default::default()
    };
    unsafe {
        if WriteFile(device, Some(&request), None, Some(&mut overlapped)).is_err()
            && !wait(device, event, &mut overlapped, WAIT)
        {
            return None;
        }
        let end = Instant::now() + WAIT;
        while let Some(left) = end.checked_duration_since(Instant::now()) {
            let mut report = [0u8; 65];
            overlapped = OVERLAPPED {
                hEvent: event,
                ..Default::default()
            };
            if ReadFile(device, Some(&mut report), None, Some(&mut overlapped)).is_err()
                && !wait(device, event, &mut overlapped, left)
            {
                return None;
            }
            if let Some(found) = reply(&report[1..], bit7) {
                return Some(found);
            }
        }
    }
    None
}

/// Waits for the pending call in `overlapped` for up to `limit`; cancelled if it does not finish.
pub(super) unsafe fn wait(device: HANDLE, event: HANDLE, overlapped: &mut OVERLAPPED, limit: Duration) -> bool {
    unsafe {
        if WaitForSingleObject(event, limit.as_millis() as u32) != WAIT_OBJECT_0 {
            let _ = CancelIoEx(device, Some(overlapped));
            return false;
        }
        let mut done = 0u32;
        GetOverlappedResult(device, overlapped, &mut done, false).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(level: u8) -> [u8; 64] {
        let mut r = [0u8; 64];
        r[..11].copy_from_slice(&[0x01, 0xC1, 0x77, 0xAB, 0x55, 0x03, 0x01, 0, 0, 0, 0x28]);
        r[16..19].copy_from_slice(&[0x04, 0x02, level]);
        r
    }

    #[test]
    fn a_pad_s_level_and_charging_are_read_from_the_reply() {
        // Captured at 22 %.
        assert_eq!(reply(&frame(22), false), Some(Reading { percent: Some(22), charging: false }));
        assert_eq!(reply(&frame(0xFF), false), Some(Reading { percent: None, charging: true }));
        assert_eq!(reply(&frame(0), false), None);
        assert_eq!(reply(&frame(0x80 | 55), true), Some(Reading { percent: Some(55), charging: true }));
    }

    #[test]
    fn another_frame_or_a_receiver_with_nothing_linked_says_nothing() {
        let mut streamed = frame(40);
        streamed[0] = 0xF4;
        assert_eq!(reply(&streamed, false), None);
        let mut empty = frame(40);
        empty[2..7].fill(0);
        assert_eq!(reply(&empty, false), None);
        assert_eq!(reply(&[1, 0], false), None);
    }
}
