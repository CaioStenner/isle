//! The network and the sound, as the taskbar shows them: a glyph of Windows' icon font and its name for each.

use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender};
use windows::Win32::NetworkManagement::IpHelper::{GetBestInterface, GetIfEntry2, MIB_IF_ROW2};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};

/// A glyph and what it says when pointed at.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Sign {
    pub glyph: char,
    pub name: String,
}

/// The network and the sound now. COM must be ready on this thread.
pub fn read() -> [Sign; 2] {
    [network(way_out()), sound(volume())]
}

/// The kind of the interface that leads to the internet.
fn way_out() -> Option<u32> {
    let mut index = 0;
    // The way to 1.1.1.1 is only looked up in the routes: nothing is sent.
    if unsafe { GetBestInterface(u32::from_ne_bytes([1, 1, 1, 1]), &mut index) } != 0 {
        return None;
    }
    let mut row = MIB_IF_ROW2 { InterfaceIndex: index, ..Default::default() };
    unsafe { GetIfEntry2(&mut row) }.is_ok().then_some(row.Type)
}

fn network(kind: Option<u32>) -> Sign {
    const WIFI: u32 = 71;
    let (glyph, name) = match kind {
        Some(WIFI) => ('\u{E701}', "Wi-Fi"),
        Some(_) => ('\u{E839}', "Rede com fio"),
        None => ('\u{F384}', "Sem rede"),
    };
    Sign { glyph, name: name.to_owned() }
}

/// The default output's level (0 to 1), and whether it is muted.
fn volume() -> Option<(f32, bool)> {
    unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let output = devices.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
        let volume: IAudioEndpointVolume = output.Activate(CLSCTX_ALL, None).ok()?;
        Some((volume.GetMasterVolumeLevelScalar().ok()?, volume.GetMute().ok()?.as_bool()))
    }
}

fn sound(volume: Option<(f32, bool)>) -> Sign {
    let Some((level, muted)) = volume else {
        return Sign { glyph: '\u{E74F}', name: "Sem saída de som".to_owned() };
    };
    let percent = (level * 100.0).round() as u32;
    let glyph = match percent {
        _ if muted => '\u{E74F}',
        0 => '\u{E992}',
        1..=33 => '\u{E993}',
        34..=66 => '\u{E994}',
        _ => '\u{E995}',
    };
    Sign { glyph, name: if muted { "Som desligado".to_owned() } else { format!("Volume: {percent}%") } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sound_shows_its_level() {
        let glyph = |level, muted| sound(Some((level, muted))).glyph;
        assert_eq!([glyph(0.0, false), glyph(0.2, false), glyph(0.5, false), glyph(1.0, false)], ['\u{E992}', '\u{E993}', '\u{E994}', '\u{E995}']);
        assert_eq!(glyph(0.8, true), '\u{E74F}');
        assert_eq!(sound(Some((0.524, false))).name, "Volume: 52%");
    }

    #[test]
    fn the_network_shows_its_kind() {
        assert_eq!(network(Some(71)).name, "Wi-Fi");
        assert_eq!(network(Some(6)).name, "Rede com fio");
        assert_eq!(network(None).name, "Sem rede");
    }
}
