// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 zickrian

//! The GameSir pads on their own 2.4 GHz receivers, and whether each is on. The receiver says so by what it shows
//! itself as: 3537:1040 (an Xbox 360 pad) while its pad is on, 3537:2106 while it is not. Windows' list of devices
//! is enough to tell, so nothing is opened or sent. The pads say no battery (looked for over XInput, the vendor's
//! HID channel and the USB traffic itself). They are numbered by the USB port each receiver is in.

use std::time::{Duration, Instant};

use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_GETIDLIST_FILTER_ENUMERATOR, CM_GETIDLIST_FILTER_PRESENT, CM_Get_Device_ID_List_SizeW,
    CM_Get_Device_ID_ListW, CR_SUCCESS,
};
use windows::core::{PCWSTR, w};

/// A receiver is away for a moment as its pad goes on or off: kept as it was for this long.
const AWAY: Duration = Duration::from_secs(9);

struct Receiver {
    port: (String, u32),
    on: bool,
    seen: Instant,
}

#[derive(Default)]
pub struct Pads(Vec<Receiver>);

impl Pads {
    /// Whether each pad is on now, in the order of their numbers.
    pub fn look(&mut self) -> Vec<bool> {
        let on = present(w!(r"USB\VID_3537&PID_1040"));
        let off = present(w!(r"USB\VID_3537&PID_2106"));
        self.merge(on, off, Instant::now())
    }

    fn merge(&mut self, on: Vec<String>, off: Vec<String>, now: Instant) -> Vec<bool> {
        let found = on.iter().map(|id| (id, true)).chain(off.iter().map(|id| (id, false)));
        for (id, on) in found {
            let Some(port) = port(id) else { continue };
            match self.0.iter_mut().find(|receiver| receiver.port == port) {
                Some(receiver) => (receiver.on, receiver.seen) = (on, now),
                None => self.0.push(Receiver { port, on, seen: now }),
            }
        }
        self.0.retain(|receiver| now.duration_since(receiver.seen) < AWAY);
        self.0.sort_by(|a, b| a.port.cmp(&b.port));
        self.0.iter().map(|receiver| receiver.on).collect()
    }
}

/// The hub and port in a device's id without a serial number (`USB\VID_…&PID_…\6&33C81247&0&11`).
fn port(id: &str) -> Option<(String, u32)> {
    let (hub, port) = id.rsplit('\\').next()?.rsplit_once('&')?;
    Some((hub.to_owned(), port.parse().ok()?))
}

/// The ids of the devices there now whose hardware id is `filter`.
fn present(filter: PCWSTR) -> Vec<String> {
    let flags = CM_GETIDLIST_FILTER_ENUMERATOR | CM_GETIDLIST_FILTER_PRESENT;
    let mut len = 0u32;
    unsafe {
        if CM_Get_Device_ID_List_SizeW(&mut len, filter, flags) != CR_SUCCESS || len == 0 {
            return Vec::new();
        }
        let mut ids = vec![0u16; len as usize];
        if CM_Get_Device_ID_ListW(filter, &mut ids, flags) != CR_SUCCESS {
            return Vec::new();
        }
        ids.split(|&c| c == 0)
            .filter(|id| !id.is_empty())
            .map(String::from_utf16_lossy)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(pid: &str, port: u32) -> String {
        format!(r"USB\VID_3537&PID_{pid}\6&33C81247&0&{port}")
    }

    #[test]
    fn pads_are_numbered_by_port_and_outlast_the_change() {
        let mut pads = Pads::default();
        let start = Instant::now();
        let at = |secs| start + Duration::from_secs(secs);
        // Port 7 is before port 11.
        assert_eq!(pads.merge(vec![id("1040", 11)], vec![id("2106", 7)], start), [false, true]);
        // Away between the two: as it was.
        assert_eq!(pads.merge(vec![], vec![id("2106", 7)], at(5)), [false, true]);
        assert_eq!(pads.merge(vec![], vec![id("2106", 7), id("2106", 11)], at(6)), [false, false]);
        // Pulled out: gone.
        assert_eq!(pads.merge(vec![id("1040", 7)], vec![], at(20)), [true]);
    }
}
