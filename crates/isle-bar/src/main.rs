//! Isle Bar: a glass pill floating just above the taskbar, with the open apps, the battery and the clock. It hides
//! while a full-screen window is in front. The native taskbar is left alone; the
//! icons it has beside the clock are shown here too (`tray`), and `isle-bar --watch` keeps the bar open (`watch`). The apps behave as in the macOS Dock:
//! they grow under the pointer, show their name above, and have a dot below (brighter for the one in front),
//! and hop when they open. Windows' flag, first, opens Start. Drawn into a 32-bit bitmap shown through a layered
//! window; only the texts are drawn by GDI.
//!
//! The glass is in the manner of Apple's Liquid Glass: it bends what is behind it towards its edges, like a thick
//! lens, splits the colours a little there, catches light on two opposite sides, and turns its words dark over a
//! bright background. Windows has no such effect, so the bar reads the screen behind it, and must therefore be left
//! out of screen captures (or it would see itself): screenshots don't show it. `isle-bar --still` reads the screen
//! once and stays in screenshots. The material (frost and fill,
//! tone curves, circular rim and its light) follows asimov-academy/liquid-glass-skill, itself after
//! Glass-HQ/liquid-glass (both MIT); reading the screen live is the idea of Ayoub-Yone/Lucent (MIT).

// No console window: it runs by itself, behind.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {
    eprintln!("Isle Bar is for Windows.");
}

#[cfg(windows)]
fn main() {
    if std::env::args().any(|arg| arg == "--watch") {
        watch::run();
    } else if std::env::args().any(|arg| arg == "--icons") {
        tray::print();
    } else {
        bar::run();
    }
}

#[cfg(windows)]
mod pins;
#[cfg(windows)]
mod quick;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod watch;

#[cfg(windows)]
mod bar {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::time::Instant;
    use std::collections::HashMap;
    use std::ffi::c_void;

    use windows::Win32::Foundation::{
        CloseHandle, COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, TRUE, WPARAM,
    };
    use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
    use windows::Win32::Graphics::Gdi::{
        AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
        CreateCompatibleDC, CreateDIBSection, CreateFontW, DIB_RGB_COLORS, DeleteDC, DeleteObject,
        BitBlt, SRCCOPY, GetMonitorInfoW, MONITORINFO, MONITOR_DEFAULTTOPRIMARY, MonitorFromPoint, GetDC, GetTextExtentPoint32W, HGDIOBJ, ReleaseDC, SelectObject, SetBkMode, SetTextCharacterExtra,
        SetTextColor, TRANSPARENT, TextOutW, ANTIALIASED_QUALITY, CLIP_DEFAULT_PRECIS,
        DEFAULT_CHARSET, FF_DONTCARE, FW_SEMIBOLD, OUT_DEFAULT_PRECIS, VARIABLE_PITCH,
    };
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    use windows::Win32::UI::HiDpi::{
        GetDpiForSystem, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    };
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, ReleaseCapture, SendInput, SetCapture, VIRTUAL_KEY, VK_ESCAPE, VK_LWIN,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, MF_GRAYED, MF_STRING, PostMessageW, TPM_BOTTOMALIGN, TPM_CENTERALIGN,
        TPM_RETURNCMD, TrackPopupMenu, WM_CAPTURECHANGED, WM_CLOSE, CS_DBLCLKS, WM_LBUTTONDBLCLK, WM_RBUTTONUP, SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WM_LBUTTONDOWN, DestroyIcon, GetClassNameW, GetCursorPos, GetForegroundWindow, GetSystemMetrics, SM_CYSCREEN, GetWindowRect, GetWindowTextW,
        PrivateExtractIconsW, SW_HIDE, WM_MOUSEMOVE, CreateWindowExW, DefWindowProcW, DispatchMessageW, DrawIconEx, EnumWindows, GCLP_HICON,
        GWL_EXSTYLE, GW_OWNER, GetClassLongPtrW, GetMessageW, GetWindow, GetWindowLongPtrW,
        GetWindowTextLengthW, GetWindowThreadProcessId, HICON, ICON_BIG, ICON_SMALL2, IsIconic,
        IsWindowVisible, KillTimer, LoadCursorW, MSG, PostQuitMessage, RegisterClassExW,
        SMTO_ABORTIFHUNG, SPI_GETWORKAREA, SW_RESTORE, SW_SHOWNOACTIVATE, SendMessageTimeoutW, SetForegroundWindow,
        SetTimer, ShowWindow, SystemParametersInfoW, TranslateMessage, UpdateLayeredWindow,
        ULW_ALPHA, WM_DESTROY, WM_GETICON, WM_LBUTTONUP, WM_NCHITTEST, WM_TIMER, WNDCLASSEXW,
        WS_EX_APPWINDOW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
        WS_POPUP, DI_NORMAL, IDC_ARROW, HTCLIENT,
    };
    use windows::Win32::UI::Shell::{AppVisibility, IAppVisibility};
    use windows::core::{BOOL, w};

    use crate::pins::{Pin, Program};

    /// What a click asks for: a program's window, or one of Windows' own panels, by the key it opens with (beside the
    /// Windows key; 0 is that key alone).
    #[derive(Clone, Copy, PartialEq)]
    enum Target {
        Window(HWND),
        /// A program kept in the bar and not open, by its `key`.
        Pin(isize),
        Panel(u8),
        /// An icon beside the clock, by its `key`.
        Tray(isize),
    }

    /// The buttons before the programs, their names and their panels.
    const BUTTONS: [(&str, u8); 3] = [("Iniciar", 0), ("Pesquisar", b'S'), ("Áreas de trabalho", DESKTOPS)];
    /// The Tab key: the task view, where desktops are made and changed.
    const DESKTOPS: u8 = 9;
    /// Windows' quick settings (network, sound, Bluetooth), and its calendar with the notifications.
    const QUICK: u8 = b'A';
    const CALENDAR: u8 = b'N';
    /// Not a panel: the place of Windows Security's shield, beside the network and the sound.
    const SHIELD: u8 = 1;
    /// Nor is this: the place of the controllers' icons (Isle's), beside the network, only while one is connected.
    const CONTROLS: u8 = 3;
    /// Nor is this: the arrow that shows the icons beside the clock and puts them away.
    const ARROW: u8 = 2;
    /// How long those stay out once the pointer has left the bar, in seconds.
    const OUT: u64 = 8;
    /// Between the network's glyph and the sound's.
    const APART: f64 = 12.0;

    const TICK: usize = 1;
    /// Runs only while the icons grow or shrink.
    const MOTION: usize = 2;
    /// Whether a full-screen window is in front.
    const WATCH: usize = 3;
    /// Reads what is behind the glass.
    const LIVE: usize = 4;

    /// Sizes before the display's scale: the pill, an app's icon and the space between two.
    const PILL: f64 = 56.0;
    const ICON: f64 = 32.0;
    const GAP: f64 = 8.0;
    const PAD: f64 = 36.0;
    /// An icon beside the clock, and the room it takes.
    const SMALL: f64 = 18.0;
    const SMALL_SLOT: f64 = 28.0;
    /// The box above the arrow that those icons are in: its height, the room at its ends, and that below it.
    const BOX: f64 = 40.0;
    const BOX_PAD: f64 = 10.0;
    const BOX_GAP: f64 = 8.0;
    /// Room around the pill, for icons that grow and the name above them.
    const HEAD: f64 = 52.0;
    /// Between the pill and the taskbar, where its shadow falls.
    const FOOT: f64 = 12.0;
    const SIDE: f64 = 60.0;
    /// How much the icon under the pointer grows, and how far (in icons) the others follow it.
    const GROWTH: f64 = 0.6;
    const REACH: f64 = 2.2;
    /// An app that opens hops: how long each hop takes, in seconds, and how high it goes.
    const HOPS: [(f64, f64); 3] = [(0.42, 18.0), (0.34, 10.0), (0.24, 4.0)];
    /// The side the icons are kept at, before they are drawn at the size they have in the pill.
    const KEPT: i32 = 96;

    /// The pixels of a `KEPT` picture.
    pub const PICTURE: usize = (KEPT * KEPT) as usize;

    /// One open window shown as an icon, or a pinned program that is not open.
    struct App {
        /// None for a pinned one.
        hwnd: HWND,
        /// None if it cannot be pinned.
        program: Option<Program>,
        title: String,
        /// `KEPT` x `KEPT`, premultiplied ARGB.
        picture: Rc<Vec<u32>>,
    }

    impl App {
        fn target(&self) -> Target {
            match &self.program {
                Some(program) if self.hwnd.0.is_null() => Target::Pin(crate::pins::key(&program.target)),
                _ => Target::Window(self.hwnd),
            }
        }
    }

    /// A pinned program's icon held by the pointer.
    struct Drag {
        /// Its program's `target`.
        target: String,
        from: i32,
        at: i32,
        /// Gone far enough not to be a click.
        moved: bool,
    }

    struct State {
        pins: Vec<Pin>,
        drag: Option<Drag>,
        /// Each window's program, asked once.
        programs: HashMap<isize, Option<Program>>,
        scale: f64,
        window: HWND,
        /// Where the pill is on the screen, what is behind it, and how it bends that.
        pill: RECT,
        behind: Option<Behind>,
        lens: Lens,
        /// Whether the screen can be read without seeing the bar itself, and whether it is read again and again.
        sees: bool,
        live: bool,
        /// Readings that found nothing new, in a row: the screen is then read less often.
        quiet: u32,
        /// The pictures of `BUTTONS`, light and dark.
        buttons: [[Vec<u32>; 3]; 2],
        /// The panel last opened from here, forgotten once none is in front, and the one that was open when the button
        /// went down: a click on the same one then closes it.
        opened: Option<(u8, Instant)>,
        pressed_on: Option<u8>,
        /// The windows whose icon is hopping, and since when.
        hops: HashMap<isize, Instant>,
        apps: Vec<App>,
        tray: Vec<crate::tray::Icon>,
        /// Whether those are shown, and since when the pointer is away: they go back by themselves.
        tray_out: Option<Instant>,
        /// The box they are in while shown, and where the pill begins, both in the window.
        tray_box: Option<RECT>,
        head: i32,
        shield: Option<crate::tray::Icon>,
        pads: Vec<crate::tray::Icon>,
        clock: String,
        battery: String,
        date: String,
        ram: String,
        /// The network and the sound.
        signs: [crate::quick::Sign; 2],
        /// Where each icon and text is in the pill, in pixels, for clicks.
        hits: Vec<(i32, i32, Target)>,
        /// The window in front, whose dot is brighter.
        front: HWND,
        /// The programs' own icons, read once for each window.
        pictures: HashMap<isize, Rc<Vec<u32>>>,
        /// Where the pointer is in the bar, and how far the icons have grown (0 to 1).
        pointer: (f64, f64),
        grown: f64,
        moving: bool,
        /// An icon was in the air at the last step: one more draw puts it down.
        hopped: bool,
        hidden: bool,
    }

    thread_local! {
        static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
    }

    fn px(state: &State, value: f64) -> i32 {
        (value * state.scale).round() as i32
    }

    pub fn run() {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let instance = GetModuleHandleW(None).expect("module");
            let class = w!("IsleBar");
            let wc = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                style: CS_DBLCLKS,
                lpfnWndProc: Some(proc),
                hInstance: instance.into(),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: class,
                ..Default::default()
            };
            RegisterClassExW(&wc);
            let window = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                class,
                w!("Isle Bar"),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                Some(instance.into()),
                None,
            )
            .expect("window");
            let scale = f64::from(GetDpiForSystem()) / 96.0;
            let still = std::env::args().any(|arg| arg == "--still");
            STATE.with(|s| {
                *s.borrow_mut() = Some(State {
                    pins: crate::pins::load(&crate::pins::folder()),
                    drag: None,
                    programs: HashMap::new(),
                    scale,
                    window,
                    pill: RECT::default(),
                    behind: None,
                    lens: Lens::default(),
                    sees: still || SetWindowDisplayAffinity(window, WDA_EXCLUDEFROMCAPTURE).is_ok(),
                    live: !still,
                    quiet: 0,
                    buttons: [false, true].map(|dark| [flag(dark), magnifier(dark), desktops(dark)]),
                    opened: None,
                    pressed_on: None,
                    hops: HashMap::new(),
                    apps: Vec::new(),
                    tray: Vec::new(),
                    tray_out: None,
                    tray_box: None,
                    head: 0,
                    shield: None,
                    pads: Vec::new(),
                    clock: String::new(),
                    battery: String::new(),
                    date: String::new(),
                    ram: String::new(),
                    signs: Default::default(),
                    hits: Vec::new(),
                    front: HWND::default(),
                    pictures: HashMap::new(),
                    pointer: (0.0, 0.0),
                    grown: 0.0,
                    moving: false,
                    hopped: false,
                    hidden: false,
                });
            });
            // Drawn first: the screen is read before the bar is on it.
            refresh();
            let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
            SetTimer(Some(window), TICK, 1000, None);
            SetTimer(Some(window), WATCH, 250, None);
            if !still {
                SetTimer(Some(window), LIVE, 33, None);
            }
            crate::tray::listen(picture);
            let mut message = MSG::default();
            while GetMessageW(&mut message, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }

    unsafe extern "system" fn proc(hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        unsafe {
            match message {
                WM_TIMER if wparam.0 == TICK => {
                    refresh();
                    LRESULT(0)
                }
                WM_TIMER if wparam.0 == WATCH => {
                    follow_fullscreen();
                    LRESULT(0)
                }
                WM_TIMER if wparam.0 == LIVE => {
                    look_behind();
                    LRESULT(0)
                }
                WM_TIMER if wparam.0 == MOTION => {
                    motion();
                    LRESULT(0)
                }
                WM_MOUSEMOVE => {
                    drag_to((lparam.0 & 0xffff) as i16 as i32);
                    STATE.with(|s| {
                        if let Some(state) = s.borrow_mut().as_mut() {
                            start_motion(state);
                        }
                    });
                    LRESULT(0)
                }
                WM_LBUTTONDOWN => {
                    pressed();
                    hold((lparam.0 & 0xffff) as i16 as i32, (lparam.0 >> 16) as i16 as i32);
                    LRESULT(0)
                }
                WM_LBUTTONUP | WM_RBUTTONUP | WM_LBUTTONDBLCLK => {
                    // The second press of two quick ones comes as this.
                    if message == WM_LBUTTONDBLCLK {
                        pressed();
                    }
                    let x = (lparam.0 & 0xffff) as i16 as i32;
                    if !(message == WM_LBUTTONUP && drop_held()) {
                        click(x, (lparam.0 >> 16) as i16 as i32, message);
                    }
                    LRESULT(0)
                }
                WM_CAPTURECHANGED => {
                    drop_held();
                    LRESULT(0)
                }
                WM_NCHITTEST => LRESULT(HTCLIENT as isize),
                WM_DESTROY => {
                    let _ = KillTimer(Some(hwnd), TICK);
                    PostQuitMessage(0);
                    LRESULT(0)
                }
                _ => DefWindowProcW(hwnd, message, wparam, lparam),
            }
        }
    }

    /// What is behind the pill.
    struct Behind {
        width: i32,
        height: i32,
        sharp: Vec<u32>,
        /// `sharp`, frosted: what shows through the flat middle.
        soft: Vec<u32>,
        /// Bright enough for dark words.
        bright: bool,
    }

    /// How the glass shows one of its pixels.
    #[derive(Clone, Copy)]
    struct Bend {
        /// The place seen through it, and how far apart red and blue are seen around it.
        from: (f32, f32),
        split: (f32, f32),
        /// 1 at the edge, 0 on the flat.
        rim: f32,
        /// The light it catches, and the dark line along its two ends.
        shine: f32,
        shade: f32,
        /// How much of the pixel is glass.
        cover: f32,
    }

    #[derive(Default)]
    struct Lens {
        width: i32,
        height: i32,
        bends: Vec<Bend>,
    }

    impl Lens {
        /// A capsule of thick glass: flat in the middle, and rounded over `DEPTH` towards its edge.
        fn new(width: i32, height: i32, scale: f64) -> Self {
            const DEPTH: f64 = 20.0;
            /// How far inside the glass its very edge sees.
            const PULL: f64 = 22.0;
            const SPLIT: f64 = 1.2;
            /// 0 to 1 as `along` goes from the cosine of `spread` to 1.
            fn towards(along: f64, spread: f64) -> f64 {
                ((along - spread.cos()) / (1.0 - spread.cos())).clamp(0.0, 1.0)
            }
            let (w, h) = (f64::from(width), f64::from(height));
            let radius = h / 2.0;
            let mut bends = Vec::with_capacity((width * height) as usize);
            for row in 0..height {
                for col in 0..width {
                    let (x, y) = (f64::from(col) + 0.5, f64::from(row) + 0.5);
                    let (dx, dy) = (x - x.max(radius).min(w - radius), y - radius);
                    let far = dx.hypot(dy);
                    let edge = far - radius;
                    let (nx, ny) = if far > 1e-6 { (dx / far, dy / far) } else { (0.0, 0.0) };
                    // The glass's height above the background, as a quarter of a circle.
                    let inward = (-edge / (DEPTH * scale)).clamp(0.0, 1.0);
                    let rim = 1.0 - (1.0 - (1.0 - inward).powi(2)).max(0.0).sqrt();
                    // The light comes from above and leaves below: a thin line there, and a glow under it.
                    let cover = (0.5 - edge).clamp(0.0, 1.0);
                    let depth = edge / scale;
                    let line = (edge + 0.9 * scale + 0.5).clamp(0.0, 1.0);
                    let line = towards(ny.abs(), 1.08).powf(1.25) * line;
                    let glow = (1.0 + depth / 4.5).clamp(0.0, 1.0).powi(2);
                    let glow = towards(ny.abs(), 0.70).powf(1.25) * glow * 0.18;
                    let ends = (1.0 - (depth + 0.8).abs() / 0.8).clamp(0.0, 1.0);
                    let shade = towards(nx.abs(), 0.98) * ends * 0.4;
                    let pull = rim * PULL * scale;
                    bends.push(Bend {
                        from: ((x - nx * pull - 0.5) as f32, (y - ny * pull - 0.5) as f32),
                        split: ((nx * rim * SPLIT * scale) as f32, (ny * rim * SPLIT * scale) as f32),
                        rim: rim as f32,
                        shine: (line / (1.0 + 0.5 * (1.0 - line)) + glow).min(1.0) as f32,
                        shade: shade as f32,
                        cover: cover as f32,
                    });
                }
            }
            Self { width, height, bends }
        }
    }

    impl Behind {
        fn new(width: i32, height: i32, sharp: Vec<u32>, scale: f64, was_bright: bool) -> Self {
            let blurred = |from: &[u32], radius: f64| {
                let mut to = from.to_vec();
                for _ in 0..3 {
                    soften(&mut to, width as usize, height as usize, (radius * scale).round() as usize);
                }
                to
            };
            let mut soft = blurred(&sharp, 5.0);
            let light = lightness(&soft);
            // Two thresholds, so that the words don't flicker between dark and white.
            let bright = light > if was_bright { 0.5 } else { 0.62 };
            // What stands out against the words' background is drawn towards the colour all around it.
            let around = blurred(&soft, 20.0);
            let share = if bright { 0.34 } else { 0.65 };
            for (near, far) in soft.iter_mut().zip(around) {
                *near = [16, 8, 0].iter().fold(0, |all, shift| {
                    let (a, b) = ((*near >> shift) & 0xff, (far >> shift) & 0xff);
                    let even = if bright { a.max(b) } else { a.min(b) };
                    let value = f64::from(a) + (f64::from(even) - f64::from(a)) * share;
                    (all << 8) | value.round() as u32
                });
            }
            Self { width, height, sharp, soft, bright }
        }

        /// One pixel of the glass, as opaque RGB.
        fn through(&self, bend: &Bend) -> u32 {
            let mut color = [0.0f32; 3];
            // At the edge the glass is clear; further in, what is behind must not compete with the words.
            let clear = 0.75 * bend.rim.powf(0.6);
            for (i, (value, shift)) in color.iter_mut().zip([16, 8, 0]).enumerate() {
                let apart = 1.0 - i as f32;
                let (x, y) = (bend.from.0 + bend.split.0 * apart, bend.from.1 + bend.split.1 * apart);
                let soft = read(&self.soft, self.width, self.height, x, y, shift);
                *value = if clear > 0.02 {
                    soft + (read(&self.sharp, self.width, self.height, x, y, shift) - soft) * clear
                } else {
                    soft
                };
            }
            // The glass's own tone, which keeps the words readable, and a little more colour.
            let (a, b, c, own, vivid) = if self.bright {
                (0.36, 0.67, -0.1113, 0.8, 1.25)
            } else {
                (0.105, 0.83, -0.2091, 0.9, 1.25)
            };
            for value in &mut color {
                let v = *value / 255.0;
                *value = own * (a + b * v + c * v * v) + (1.0 - own) * v;
            }
            let grey = color[0] * 0.2126 + color[1] * 0.7152 + color[2] * 0.0722;
            color.iter().fold(0, |all, value| {
                let value = (grey + (value - grey) * vivid) * (1.0 - bend.shade);
                let value = value + (1.0 - value) * bend.shine * if self.bright { 1.0 } else { 0.82 };
                (all << 8) | ((value * 255.0).round().clamp(0.0, 255.0) as u32)
            })
        }
    }

    /// One channel between the four nearest pixels; outside, the nearest one goes on.
    fn read(pixels: &[u32], width: i32, height: i32, x: f32, y: f32, shift: u32) -> f32 {
        let x = x.clamp(0.0, (width - 1) as f32);
        let y = y.clamp(0.0, (height - 1) as f32);
        let (left, top) = (x as i32, y as i32);
        let (right, bottom) = ((left + 1).min(width - 1), (top + 1).min(height - 1));
        let (u, v) = (x - left as f32, y - top as f32);
        let at = |col: i32, row: i32| ((pixels[(row * width + col) as usize] >> shift) & 0xff) as f32;
        let above = at(left, top) + (at(right, top) - at(left, top)) * u;
        let below = at(left, bottom) + (at(right, bottom) - at(left, bottom)) * u;
        above + (below - above) * v
    }

    /// The mean of the pixels around each, first along the rows and then along the columns.
    fn soften(pixels: &mut [u32], width: usize, height: usize, radius: usize) {
        let mut line = Vec::new();
        let mut run = |start: usize, step: usize, count: usize| {
            line.clear();
            line.extend((0..count).map(|i| pixels[start + i * step]));
            let near = |i: isize| line[i.clamp(0, count as isize - 1) as usize];
            let part = |pixel: u32| [(pixel >> 16) & 0xff, (pixel >> 8) & 0xff, pixel & 0xff];
            let reach = radius as isize;
            let mut sum = [0u32; 3];
            for i in -reach..=reach {
                for (all, one) in sum.iter_mut().zip(part(near(i))) {
                    *all += one;
                }
            }
            let taken = 2 * radius as u32 + 1;
            for i in 0..count {
                let mean = sum.map(|all| (all + taken / 2) / taken);
                pixels[start + i * step] = mean[0] << 16 | mean[1] << 8 | mean[2];
                let (new, old) = (part(near(i as isize + reach + 1)), part(near(i as isize - reach)));
                for c in 0..3 {
                    sum[c] = sum[c] + new[c] - old[c];
                }
            }
        };
        for row in 0..height {
            run(row * width, 1, width);
        }
        for col in 0..width {
            run(col, width, height);
        }
    }

    /// The mean light of the picture, 0 to 1.
    fn lightness(pixels: &[u32]) -> f64 {
        let sum: u64 = pixels
            .iter()
            .map(|p| u64::from(((p >> 16) & 0xff) * 2126 + ((p >> 8) & 0xff) * 7152 + (p & 0xff) * 722))
            .sum();
        sum as f64 / (pixels.len().max(1) as f64 * 2_550_000.0)
    }

    /// The screen in `rect`, without the windows left out of captures.
    fn read_screen(rect: RECT) -> Option<Vec<u32>> {
        let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
        if width <= 0 || height <= 0 {
            return None;
        }
        unsafe {
            let screen = GetDC(None);
            let dc = CreateCompatibleDC(Some(screen));
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bitmap = CreateDIBSection(Some(dc), &bitmap_info(width, height), DIB_RGB_COLORS, &mut bits, None, 0);
            let read = bitmap.ok().and_then(|bitmap| {
                let old = SelectObject(dc, HGDIOBJ(bitmap.0));
                let copied = BitBlt(dc, 0, 0, width, height, Some(screen), rect.left, rect.top, SRCCOPY).is_ok();
                let _ = windows::Win32::Graphics::Gdi::GdiFlush();
                let pixels = copied.then(|| {
                    let pixels = std::slice::from_raw_parts(bits.cast::<u32>(), (width * height) as usize);
                    pixels.iter().map(|pixel| pixel & 0x00ff_ffff).collect()
                });
                SelectObject(dc, old);
                let _ = DeleteObject(HGDIOBJ(bitmap.0));
                pixels
            });
            let _ = DeleteDC(dc);
            ReleaseDC(None, screen);
            read
        }
    }

    /// Reads the screen behind the pill again, and redraws the bar if it changed.
    fn look_behind() {
        STATE.with(|s| {
            let mut guard = s.borrow_mut();
            let Some(state) = guard.as_mut() else { return };
            // Still for a second: 6 readings a second are enough to notice that it moves again.
            state.quiet += 1;
            if state.hidden || !state.sees || (state.quiet > 30 && !state.quiet.is_multiple_of(5)) {
                return;
            }
            let Some(sharp) = read_screen(state.pill) else { return };
            if state.behind.as_ref().is_some_and(|behind| behind.sharp == sharp) {
                return;
            }
            state.quiet = 0;
            put_behind(state, sharp);
            // The icons' own motion draws it otherwise.
            if !state.moving {
                draw(state);
            }
        });
    }

    fn put_behind(state: &mut State, sharp: Vec<u32>) {
        let (width, height) = (state.pill.right - state.pill.left, state.pill.bottom - state.pill.top);
        let bright = state.behind.as_ref().is_some_and(|behind| behind.bright);
        state.behind = Some(Behind::new(width, height, sharp, state.scale, bright));
    }

    /// Starts the timer that redraws while something moves.
    fn start_motion(state: &mut State) {
        if !state.moving {
            state.moving = true;
            unsafe {
                SetTimer(Some(state.window), MOTION, 15, None);
            }
        }
    }

    /// A Store app known by its file on one side and by its place in the shell on the other gets the latter on both.
    fn settle(pins: &mut [Pin], apps: &mut [App]) {
        use crate::pins::settled;
        let mut changed = false;
        for pin in pins.iter_mut() {
            let open = apps.iter().filter_map(|app| app.program.as_ref()).map(|program| program.target.as_str());
            if let Some(target) = settled(&pin.program.target, open).map(str::to_owned) {
                pin.program.target = target;
                changed = true;
            }
        }
        for program in apps.iter_mut().filter_map(|app| app.program.as_mut()) {
            let kept = pins.iter().map(|pin| pin.program.target.as_str());
            if let Some(target) = settled(&program.target, kept).map(str::to_owned) {
                program.target = target;
            }
        }
        if changed {
            if let Err(error) = crate::pins::save(&crate::pins::folder(), pins) {
                eprintln!("pins: {error}");
            }
        }
    }

    /// The open windows, `apps`, among the pinned programs, `all`.
    fn in_order(all: &[Pin], apps: Vec<App>) -> Vec<App> {
        let pins: Vec<&str> = all.iter().map(|pin| pin.program.target.as_str()).collect();
        let targets: Vec<_> = apps.iter().map(|app| app.program.as_ref().map(|p| p.target.as_str())).collect();
        let order = crate::pins::arrange(&pins, &targets);
        let mut windows: Vec<Option<App>> = apps.into_iter().map(Some).collect();
        order
            .into_iter()
            .filter_map(|place| match place {
                Ok(window) => windows[window].take(),
                Err(pin) => {
                    let Pin { program, picture } = all[pin].clone();
                    let title = program.name.clone();
                    Some(App { hwnd: HWND::default(), program: Some(program), title, picture })
                }
            })
            .collect()
    }

    /// The button went down at `x`: a pinned program's icon there can now be moved.
    fn hold(x: i32, y: i32) {
        STATE.with(|s| {
            let mut guard = s.borrow_mut();
            let Some(state) = guard.as_mut() else { return };
            if tray_at(state, x, y).is_some() {
                return;
            }
            state.drag = pinned_at(state, x).map(|target| Drag { target, from: x, at: x, moved: false });
            if state.drag.is_some() {
                // It is followed outside the bar too.
                unsafe { SetCapture(state.window) };
            }
        });
    }

    /// Which icon of the box is at `x`, `y`; none is `Some(None)`, on the box between them.
    fn tray_at(state: &State, x: i32, y: i32) -> Option<Option<usize>> {
        let b = state.tray_box?;
        if x < b.left || x >= b.right || y < b.top || y >= b.bottom {
            return None;
        }
        let index = (x - b.left - px(state, BOX_PAD)).div_euclid(px(state, SMALL_SLOT).max(1));
        Some(usize::try_from(index).ok().filter(|index| *index < state.tray.len()))
    }

    /// The pinned program whose icon is at `x`.
    fn pinned_at(state: &State, x: i32) -> Option<String> {
        let target = state.hits.iter().find(|(left, right, _)| x >= *left && x < *right)?.2;
        let program = state.apps.iter().find(|app| app.target() == target)?.program.as_ref()?;
        state.pins.iter().any(|pin| pin.program.target == program.target).then(|| program.target.clone())
    }

    /// The held icon follows the pointer, and takes the place of the pinned one it comes over.
    fn drag_to(x: i32) {
        const CLICK: f64 = 6.0;
        STATE.with(|s| {
            let mut guard = s.borrow_mut();
            let Some(state) = guard.as_mut() else { return };
            let far = px(state, CLICK);
            let over = pinned_at(state, x);
            let Some(drag) = state.drag.as_mut() else { return };
            let right = x > drag.at;
            let still = x == drag.at;
            drag.at = x;
            drag.moved |= (x - drag.from).abs() > far;
            if !drag.moved || still {
                return;
            }
            let place = |target: &str| state.pins.iter().position(|pin| pin.program.target == target);
            if let (Some(from), Some(to)) = (place(&drag.target), over.as_deref().and_then(place)) {
                if swaps(from, to, right) {
                    let pin = state.pins.remove(from);
                    state.pins.insert(to, pin);
                    let mut apps = std::mem::take(&mut state.apps);
                    apps.retain(|app| !app.hwnd.0.is_null());
                    state.apps = in_order(&state.pins, apps);
                }
            }
            draw(state);
        });
    }

    /// Whether a pin at `from` goes to `to`: only the way the pointer goes, or one beside a program with several
    /// windows would jump to and fro.
    fn swaps(from: usize, to: usize, right: bool) -> bool {
        if right { to > from } else { to < from }
    }

    /// The held icon is let go. Whether it had moved: then it is no click.
    fn drop_held() -> bool {
        let moved = STATE.with(|s| {
            let mut guard = s.borrow_mut();
            let state = guard.as_mut()?;
            let drag = state.drag.take()?;
            if drag.moved {
                if let Err(error) = crate::pins::save(&crate::pins::folder(), &state.pins) {
                    eprintln!("pins: {error}");
                }
                draw(state);
            }
            Some(drag.moved)
        });
        // Asked with the state free: it comes back as a message.
        if moved.is_some() {
            unsafe {
                let _ = ReleaseCapture();
            }
        }
        moved == Some(true)
    }

    /// The button went down: which panel is open now.
    fn pressed() {
        let open = panel_in_front();
        STATE.with(|s| {
            if let Some(state) = s.borrow_mut().as_mut() {
                // Start hands over to search as one types in it: what was opened here says more.
                state.pressed_on = open.map(|panel| state.opened.map_or(panel, |(opened, _)| opened));
            }
        });
    }

    fn click(x: i32, y: i32, button: u32) {
        let mut close = false;
        let target = STATE.with(|s| {
            let mut guard = s.borrow_mut();
            let state = guard.as_mut()?;
            let target = match tray_at(state, x, y) {
                Some(index) => Target::Tray(state.tray.get(index?)?.key()),
                None => state.hits.iter().find(|(left, right, _)| x >= *left && x < *right)?.2,
            };
            // A double click is only for the icons beside the clock.
            if let Target::Tray(key) = target {
                let icon = state.tray.iter().chain(&state.shield).chain(&state.pads).find(|icon| icon.key() == key)?;
                crate::tray::click(icon, button == WM_RBUTTONUP, button == WM_LBUTTONDBLCLK);
                return None;
            }
            if button == WM_RBUTTONUP {
                return Some((target, true));
            }
            if button != WM_LBUTTONUP {
                return None;
            }
            if target == Target::Panel(ARROW) {
                state.tray_out = if state.tray_out.is_some() { None } else { Some(Instant::now()) };
                draw(state);
                return None;
            }
            state.hops.insert(key_of(target), Instant::now());
            start_motion(state);
            if let Target::Panel(panel) = target {
                if state.pressed_on.take() == Some(panel) {
                    state.opened = None;
                    close = true;
                } else {
                    state.opened = Some((panel, Instant::now()));
                }
                return Some((target, false));
            }
            Some((target, false))
        });
        // The bar takes no focus, so a click on it leaves the panel open. The keys that open it close it too, save for
        // Start and search, which they only open again.
        if close {
            match panel_in_front() {
                None => return,
                Some(0 | b'S') => {
                    std::thread::spawn(escape_search);
                    return;
                }
                Some(_) => {}
            }
        }
        match target {
            Some((target, true)) => menu(target),
            Some((Target::Panel(panel), _)) => open_panel(panel),
            Some((Target::Pin(_), _)) => {
                if let Some(program) = target.and_then(|(target, _)| program_at(target)) {
                    crate::pins::log(&format!("pin click: abrindo {}", program.target));
                    crate::pins::open(&program.target);
                } else {
                    crate::pins::log("pin click: sem programa para o alvo");
                }
            }
            Some((Target::Window(hwnd), _)) => unsafe {
                crate::pins::log(&format!("janela click: {:?} minimizada={}", hwnd.0, IsIconic(hwnd).as_bool()));
                // Like Windows' own bar: the window already in front goes down.
                if !IsIconic(hwnd).as_bool() && GetForegroundWindow() == hwnd {
                    let _ = ShowWindow(hwnd, windows::Win32::UI::WindowsAndMessaging::SW_MINIMIZE);
                    return;
                }
                if IsIconic(hwnd).as_bool() {
                    let _ = ShowWindow(hwnd, SW_RESTORE);
                }
                bring_forward(hwnd);
            },
            Some((Target::Tray(_), _)) | None => {}
        }
    }

    /// Brings `window` to the front though the bar is not the program in front (Windows refuses a plain
    /// `SetForegroundWindow` then): a tap of Alt and a link to the front window's input thread make it accept.
    unsafe fn bring_forward(window: HWND) {
        use windows::Win32::UI::Input::KeyboardAndMouse::{VK_MENU, keybd_event};
        use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
        unsafe {
            let front = GetForegroundWindow();
            let ours = GetCurrentThreadId();
            let theirs = if front.0.is_null() { 0 } else { GetWindowThreadProcessId(front, None) };
            let linked = theirs != 0 && theirs != ours && AttachThreadInput(ours, theirs, true).as_bool();
            keybd_event(VK_MENU.0 as u8, 0, Default::default(), 0);
            keybd_event(VK_MENU.0 as u8, 0, KEYEVENTF_KEYUP, 0);
            let _ = windows::Win32::UI::WindowsAndMessaging::BringWindowToTop(window);
            let _ = SetForegroundWindow(window);
            if linked {
                let _ = AttachThreadInput(ours, theirs, false);
            }
        }
    }

    fn program_at(target: Target) -> Option<Program> {
        STATE.with(|s| s.borrow().as_ref()?.apps.iter().find(|app| app.target() == target)?.program.clone())
    }

    /// The right button's menu on an app: kept in the bar or not, and closed.
    fn menu(target: Target) {
        const PIN: i32 = 1;
        const CLOSE: i32 = 2;
        if !matches!(target, Target::Window(_) | Target::Pin(_)) {
            return;
        }
        let program = program_at(target);
        // The state is free while the menu is open: the bar goes on.
        let Some((bar, pinned, top)) = STATE.with(|s| {
            let state = s.borrow();
            let state = state.as_ref()?;
            let pinned = program.as_ref().is_some_and(|p| state.pins.iter().any(|pin| pin.program.target == p.target));
            Some((state.window, pinned, state.pill.top))
        }) else {
            return;
        };
        let chosen = unsafe {
            let Ok(menu) = CreatePopupMenu() else { return };
            let words = match (&program, pinned) {
                (None, _) => w!("Este app não pode ser fixado"),
                (_, true) => w!("Desafixar da Isle Bar"),
                (_, false) => w!("Fixar na Isle Bar"),
            };
            let flags = if program.is_some() { MF_STRING } else { MF_STRING | MF_GRAYED };
            let _ = AppendMenuW(menu, flags, PIN as usize, words);
            if let Target::Window(_) = target {
                let _ = AppendMenuW(menu, MF_STRING, CLOSE as usize, w!("Fechar janela"));
            }
            let mut at = POINT::default();
            let _ = GetCursorPos(&mut at);
            let before = GetForegroundWindow();
            // Only a menu of the window in front closes on a click elsewhere.
            let _ = SetForegroundWindow(bar);
            let how = TPM_RETURNCMD | TPM_BOTTOMALIGN | TPM_CENTERALIGN;
            let chosen = TrackPopupMenu(menu, how, at.x, top, None, bar, None).0;
            let _ = DestroyMenu(menu);
            if GetForegroundWindow() == bar && !before.0.is_null() {
                let _ = SetForegroundWindow(before);
            }
            chosen
        };
        match (chosen, target, program) {
            (PIN, _, Some(program)) => switch_pin(program),
            (CLOSE, Target::Window(hwnd), _) => unsafe {
                let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            },
            _ => {}
        }
        refresh();
    }

    fn switch_pin(program: Program) {
        STATE.with(|s| {
            let mut guard = s.borrow_mut();
            let Some(state) = guard.as_mut() else { return };
            if let Some(at) = state.pins.iter().position(|pin| pin.program.target == program.target) {
                state.pins.remove(at);
            } else if let Some(app) = state.apps.iter().find(|app| app.program.as_ref() == Some(&program)) {
                let picture = app.picture.clone();
                state.pins.push(Pin { program, picture });
            }
            if let Err(error) = crate::pins::save(&crate::pins::folder(), &state.pins) {
                eprintln!("pins: {error}");
            }
        });
    }

    /// What tells `target`'s hop from the others': no window has so low a handle.
    fn key_of(target: Target) -> isize {
        match target {
            Target::Window(hwnd) => hwnd.0 as isize,
            Target::Panel(panel) => isize::from(panel),
            Target::Tray(key) | Target::Pin(key) => key,
        }
    }

    /// Closes Start or search. With something typed in it, the first Esc only clears that.
    fn escape_search() {
        for _ in 0..3 {
            if !matches!(panel_in_front(), Some(0 | b'S')) {
                return;
            }
            let key = |flags: KEYBD_EVENT_FLAGS| INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_ESCAPE, dwFlags: flags, ..Default::default() } },
            };
            unsafe { SendInput(&[key(KEYBD_EVENT_FLAGS(0)), key(KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32) };
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
    }

    /// Windows' own panel, by its keys.
    fn open_panel(panel: u8) {
        let key = |code: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: code, dwFlags: flags, ..Default::default() } },
        };
        let down = KEYBD_EVENT_FLAGS(0);
        let mut keys = vec![key(VK_LWIN, down), key(VK_LWIN, KEYEVENTF_KEYUP)];
        if panel != 0 {
            let letter = VIRTUAL_KEY(u16::from(panel));
            keys.splice(1..1, [key(letter, down), key(letter, KEYEVENTF_KEYUP)]);
        }
        unsafe {
            // Keys are refused while a program with more rights than the bar is in front.
            let mut pid = 0;
            GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
            match OpenProcess(PROCESS_QUERY_INFORMATION, false, pid) {
                Ok(process) => {
                    let _ = CloseHandle(process);
                }
                Err(_) => {
                    if let Some(bar) = STATE.with(|s| s.borrow().as_ref().map(|state| state.window)) {
                        let _ = SetForegroundWindow(bar);
                    }
                }
            }
            SendInput(&keys, size_of::<INPUT>() as i32);
        }
    }

    /// How high an icon is, `seconds` after it began to hop; none once it is over.
    fn hop(seconds: f64) -> Option<f64> {
        let mut from = 0.0;
        for (takes, height) in HOPS {
            if seconds < from + takes {
                let part = (seconds - from) / takes;
                return Some(height * 4.0 * part * (1.0 - part));
            }
            from += takes;
        }
        None
    }

    /// Windows' flag as it waved on the old Start button, in white and greys, or in
    /// blacks for a bright background: a `KEPT` picture.
    fn flag(dark: bool) -> Vec<u32> {
        // Each pane's grey: the light comes from the top left.
        const PANES: [[f64; 2]; 2] = [[255.0, 226.0], [214.0, 186.0]];
        let inside = |x: f64, y: f64| -> Option<f64> {
            let (left, right, top, bottom) = (0.08, 0.92, 0.17, 0.83);
            let along = (x - left) / (right - left);
            let down = y - 0.055 * (along * std::f64::consts::TAU).sin();
            if !(0.0..1.0).contains(&along) || down < top || down >= bottom {
                return None;
            }
            let (middle, half) = (0.5, 0.025);
            if (x - middle).abs() < half || (down - middle).abs() < half {
                return None;
            }
            Some(PANES[usize::from(down > middle)][usize::from(x > middle)])
        };
        painted(dark, inside)
    }

    /// A magnifying glass, in the flag's colours.
    fn magnifier(dark: bool) -> Vec<u32> {
        painted(dark, |x, y| {
            let (cx, cy, radius) = (0.43, 0.43, 0.25);
            let ring = ((x - cx).hypot(y - cy) - radius).abs() < 0.05;
            // The handle, from the ring down to the right, with a round end.
            let along = ((x - cx + y - cy) / 2.0).clamp(0.2, 0.39);
            let handle = (x - cx - along).hypot(y - cy - along) < 0.055;
            (ring || handle).then_some(240.0)
        })
    }

    /// Two desktops, one before the other, in the flag's colours.
    fn desktops(dark: bool) -> Vec<u32> {
        // How far a place is from a square with round corners: negative inside.
        let square = |x: f64, y: f64, cx: f64, cy: f64| {
            let (half, round) = (0.25, 0.07);
            let (dx, dy) = ((x - cx).abs() - half + round, (y - cy).abs() - half + round);
            dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - round
        };
        painted(dark, |x, y| {
            let before = square(x, y, 0.40, 0.59);
            let behind = square(x, y, 0.62, 0.39);
            if before < 0.0 {
                Some(240.0)
            } else {
                (before > 0.05 && behind < 0.0).then_some(165.0)
            }
        })
    }

    /// A `KEPT` picture in the greys `inside` gives for each place (0 to 1), turned over when `dark`.
    fn painted(dark: bool, inside: impl Fn(f64, f64) -> Option<f64>) -> Vec<u32> {
        const FINE: i32 = 4;
        let mut picture = Vec::with_capacity((KEPT * KEPT) as usize);
        for row in 0..KEPT {
            for col in 0..KEPT {
                let (mut light, mut count) = (0.0, 0.0);
                for i in 0..FINE * FINE {
                    let at = |pixel: i32, part: i32| {
                        (f64::from(pixel) + (f64::from(part) + 0.5) / f64::from(FINE)) / f64::from(KEPT)
                    };
                    if let Some(grey) = inside(at(col, i % FINE), at(row, i / FINE)) {
                        light += grey;
                        count += 1.0;
                    }
                }
                let grey = if count > 0.0 { (light / count) as u32 } else { 0 };
                let grey = if dark { 255 - grey } else { grey };
                picture.push(covered(grey << 16 | grey << 8 | grey, count / f64::from(FINE * FINE)));
            }
        }
        picture
    }

    /// Re-reads the clock, battery and open windows, then redraws.
    fn refresh() {
        let hidden = STATE.with(|s| s.borrow().as_ref().is_none_or(|state| state.hidden));
        if hidden {
            return;
        }
        let mut known = STATE.with(|s| s.borrow().as_ref().map(|state| state.pictures.clone()).unwrap_or_default());
        // Asked with the state free: other programs are waited for here.
        let open = open_windows();
        known.retain(|window, _| open.iter().any(|hwnd| hwnd.0 as isize == *window));
        let mut programs = STATE.with(|s| s.borrow().as_ref().map(|state| state.programs.clone()).unwrap_or_default());
        programs.retain(|window, _| open.iter().any(|hwnd| hwnd.0 as isize == *window));
        let mut apps: Vec<App> = open
            .into_iter()
            .filter_map(|hwnd| {
                let picture = picture_of(hwnd, &mut known)?;
                let title = title_of(hwnd);
                let program = programs.entry(hwnd.0 as isize).or_insert_with(|| crate::pins::program_of(hwnd, &title));
                Some(App { hwnd, program: program.clone(), title, picture })
            })
            .collect();
        let (mut shield, tray): (Vec<_>, Vec<_>) = crate::tray::icons().into_iter().partition(|icon| icon.is_shield());
        let (pads, tray): (Vec<_>, Vec<_>) = tray.into_iter().partition(|icon| icon.is_pad());
        let signs = crate::quick::read();
        STATE.with(|s| {
            let mut guard = s.borrow_mut();
            let Some(state) = guard.as_mut() else { return };
            // Each keeps its place, and a new one goes last: EnumWindows' order follows the focus.
            apps.sort_by_key(|app| state.apps.iter().position(|old| old.hwnd == app.hwnd).unwrap_or(usize::MAX));
            settle(&mut state.pins, &mut apps);
            apps = in_order(&state.pins, apps);
            apps.truncate(16);
            // New ones hop, but not those already open when the bar starts.
            if !state.apps.is_empty() {
                for app in apps.iter().filter(|app| !app.hwnd.0.is_null()) {
                    if !state.apps.iter().any(|old| old.hwnd == app.hwnd) {
                        state.hops.insert(app.hwnd.0 as isize, Instant::now());
                    }
                }
                if !state.hops.is_empty() {
                    start_motion(state);
                }
            }
            state.apps = apps;
            state.pictures = known;
            state.programs = programs;
            let front = unsafe { GetForegroundWindow() };
            // A click on the bar, or nothing in front for a moment, leaves the last one.
            if front != state.window && !front.0.is_null() && !is_shell(&class_of(front)) {
                state.front = front;
            }
            state.tray = tray;
            if state.grown > 0.0 {
                state.tray_out = state.tray_out.map(|_| Instant::now());
            }
            state.tray_out = state.tray_out.filter(|away| away.elapsed().as_secs() < OUT);
            state.shield = shield.pop();
            state.pads = pads;
            state.clock = clock_text();
            state.battery = battery_text();
            state.date = date_text();
            state.ram = ram_text();
            state.signs = signs;
            draw(state);
        });
    }

    /// Hides the bar while a full-screen window is in front, and shows it again after.
    fn follow_fullscreen() {
        let panel = panel_in_front();
        STATE.with(|s| {
            if let Some(state) = s.borrow_mut().as_mut() {
                // One just asked for takes a moment to come.
                let coming = state.opened.is_some_and(|(_, since)| since.elapsed().as_secs() < 3);
                if panel.is_none() && !coming {
                    state.opened = None;
                }
            }
        });
        let full = fullscreen_in_front();
        let shown_again = STATE.with(|s| {
            let mut guard = s.borrow_mut();
            let Some(state) = guard.as_mut() else { return false };
            if state.hidden == full {
                return false;
            }
            state.hidden = full;
            state.grown = 0.0;
            unsafe {
                let show = if full { SW_HIDE } else { SW_SHOWNOACTIVATE };
                let _ = ShowWindow(state.window, show);
            }
            !full
        });
        if shown_again {
            refresh();
        }
    }

    /// Which of Windows' panels is in front, by its program.
    fn panel_in_front() -> Option<u8> {
        let window = unsafe { GetForegroundWindow() };
        if window.0.is_null() {
            return None;
        }
        if start_is_open() {
            return Some(0);
        }
        // Once closed, it may still be the one in front, but it is not drawn.
        let mut cloaked = 0u32;
        let size = size_of::<u32>() as u32;
        let _ = unsafe { DwmGetWindowAttribute(window, DWMWA_CLOAKED, (&raw mut cloaked).cast(), size) };
        if cloaked != 0 {
            return None;
        }
        panel_of(&crate::pins::file_of(window)?)
    }

    fn start_is_open() -> bool {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            CoCreateInstance::<_, IAppVisibility>(&AppVisibility, None, CLSCTX_INPROC_SERVER)
                .and_then(|visibility| visibility.IsLauncherVisible())
                .is_ok_and(|open| open.as_bool())
        }
    }

    fn panel_of(program: &str) -> Option<u8> {
        match program.to_lowercase().rsplit('\\').next()? {
            "startmenuexperiencehost.exe" => Some(0),
            "searchhost.exe" => Some(b'S'),
            "shellhost.exe" => Some(QUICK),
            "shellexperiencehost.exe" => Some(CALENDAR),
            _ => None,
        }
    }

    /// Whether the window in front covers the whole main display, where the bar is.
    fn fullscreen_in_front() -> bool {
        unsafe {
            let window = GetForegroundWindow();
            if window.0.is_null() || !IsWindowVisible(window).as_bool() || IsIconic(window).as_bool() {
                return false;
            }
            if is_shell(&class_of(window)) {
                return false;
            }
            // Maximized is not full screen: with Windows' own taskbar hidden, a maximized window covers the whole
            // display too, and the bar would vanish (and with it every app button).
            if windows::Win32::UI::WindowsAndMessaging::IsZoomed(window).as_bool() {
                return false;
            }
            let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let mut rect = RECT::default();
            GetMonitorInfoW(MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY), &mut info).as_bool()
                && GetWindowRect(window, &mut rect).is_ok()
                && covers(rect, info.rcMonitor)
        }
    }

    fn class_of(window: HWND) -> String {
        let mut name = [0u16; 64];
        let length = unsafe { GetClassNameW(window, &mut name) }.max(0) as usize;
        String::from_utf16_lossy(&name[..length])
    }

    /// The class of Start's and search's windows.
    const START: &str = "Windows.UI.Core.CoreWindow";

    /// The desktop, Start, search and the task view are as large as the display, but are not full-screen apps.
    fn is_shell(class: &str) -> bool {
        matches!(
            class,
            "Progman" | "WorkerW" | "Shell_TrayWnd" | START | "XamlExplorerHostIslandWindow"
        )
    }

    fn covers(window: RECT, display: RECT) -> bool {
        window.left <= display.left
            && window.top <= display.top
            && window.right >= display.right
            && window.bottom >= display.bottom
    }

    /// One step of the icons growing or shrinking; the timer stops once they rest.
    fn motion() {
        let mut at = POINT::default();
        let mut bounds = RECT::default();
        STATE.with(|s| {
            let mut guard = s.borrow_mut();
            let Some(state) = guard.as_mut() else { return };
            let found = unsafe { GetCursorPos(&mut at).is_ok() && GetWindowRect(state.window, &mut bounds).is_ok() };
            let pointer = (f64::from(at.x - bounds.left), f64::from(at.y - bounds.top));
            // While grown, the icons reach a little above the pill.
            let top = f64::from(state.head) - if state.grown > 0.1 { 12.0 } else { 0.0 } * state.scale;
            // Down to the pill, so that the way from the arrow to the box is not outside.
            let in_box = state.tray_box.is_some_and(|b| {
                let (x, y) = (pointer.0 as i32, pointer.1 as i32);
                x >= b.left && x < b.right && y >= b.top && y < state.head
            });
            let inside = found
                && !state.hidden
                && (pointer.1 >= top || in_box)
                && at.y < bounds.bottom
                && at.x >= bounds.left
                && at.x < bounds.right;
            state.hops.retain(|_, since| hop(since.elapsed().as_secs_f64()).is_some());
            let hopping = !state.hops.is_empty() || std::mem::take(&mut state.hopped);
            state.hopped = !state.hops.is_empty();
            let goal = if inside { 1.0 } else { 0.0 };
            let step = (goal - state.grown) * 0.28;
            let resting = step.abs() < 0.004;
            let moved = inside && pointer != state.pointer;
            if resting && !moved && !hopping && state.grown == goal {
                if !inside {
                    state.moving = false;
                    unsafe {
                        let _ = KillTimer(Some(state.window), MOTION);
                    }
                }
                return;
            }
            state.grown = if resting { goal } else { state.grown + step };
            if inside {
                state.pointer = pointer;
            }
            draw(state);
        });
    }

    fn clock_text() -> String {
        use windows::Win32::System::SystemInformation::GetLocalTime;
        let t = unsafe { GetLocalTime() };
        format!("{:02}:{:02}", t.wHour, t.wMinute)
    }

    fn date_text() -> String {
        use windows::Win32::System::SystemInformation::GetLocalTime;
        const DAYS: [&str; 7] = ["dom", "seg", "ter", "qua", "qui", "sex", "sáb"];
        const MONTHS: [&str; 12] = ["jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez"];
        let t = unsafe { GetLocalTime() };
        format!("{}, {} {}", DAYS[t.wDayOfWeek as usize % 7], t.wDay, MONTHS[(t.wMonth as usize + 11) % 12])
    }

    fn ram_text() -> String {
        use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        let mut status = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        unsafe {
            if GlobalMemoryStatusEx(&mut status).is_err() {
                return String::new();
            }
        }
        format!("RAM {}%", status.dwMemoryLoad)
    }

    fn battery_text() -> String {
        let mut status = SYSTEM_POWER_STATUS::default();
        unsafe {
            if GetSystemPowerStatus(&mut status).is_err() || status.BatteryFlag == 128 || status.BatteryLifePercent == 255 {
                return String::new();
            }
        }
        format!("{}%", status.BatteryLifePercent)
    }

    /// The windows a taskbar would list: visible, unowned, titled, not cloaked, not tool windows, not this one.
    fn open_windows() -> Vec<HWND> {
        let mut list: Vec<HWND> = Vec::new();
        unsafe {
            let _ = EnumWindows(Some(listed), LPARAM(&raw mut list as isize));
        }
        list
    }

    fn title_of(hwnd: HWND) -> String {
        let mut text = [0u16; 256];
        let length = unsafe { GetWindowTextW(hwnd, &mut text) }.max(0) as usize;
        shortened(&String::from_utf16_lossy(&text[..length]))
    }

    fn shortened(title: &str) -> String {
        const MOST: usize = 42;
        if title.chars().count() <= MOST {
            return title.to_owned();
        }
        let cut: String = title.chars().take(MOST - 1).collect();
        format!("{}…", cut.trim_end())
    }

    /// The window's icon: its program's own, which is sharp when it grows, or else the one the window gives.
    fn picture_of(hwnd: HWND, known: &mut HashMap<isize, Rc<Vec<u32>>>) -> Option<Rc<Vec<u32>>> {
        let key = hwnd.0 as isize;
        if let Some(picture) = known.get(&key) {
            return Some(picture.clone());
        }
        if let Some(icon) = program_icon(hwnd) {
            let picture = picture(icon).map(Rc::new);
            unsafe {
                let _ = DestroyIcon(icon);
            }
            if let Some(picture) = picture {
                known.insert(key, picture.clone());
                return Some(picture);
            }
        }
        icon_of(hwnd).and_then(picture).map(Rc::new)
    }

    fn program_icon(hwnd: HWND) -> Option<HICON> {
        unsafe {
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut path = [0u16; 260];
            let mut length = path.len() as u32 - 1;
            let named = QueryFullProcessImageNameW(
                process,
                PROCESS_NAME_WIN32,
                windows::core::PWSTR(path.as_mut_ptr()),
                &mut length,
            );
            let _ = CloseHandle(process);
            named.ok()?;
            let program = String::from_utf16_lossy(&path[..length as usize]).to_lowercase();
            if hosts_others(program.rsplit('\\').next().unwrap_or_default()) {
                return None;
            }
            let mut icons = [HICON::default()];
            let found = PrivateExtractIconsW(&path, 0, KEPT, KEPT, Some(&mut icons), None, 0);
            (found == 1 && !icons[0].is_invalid()).then_some(icons[0])
        }
    }

    /// Programs whose windows belong to other apps (Store apps, Java games, web apps): the window's icon tells more.
    fn hosts_others(program: &str) -> bool {
        matches!(program, "applicationframehost.exe" | "javaw.exe" | "java.exe" | "chrome.exe" | "msedge.exe")
    }

    /// The icon at `KEPT` pixels. Drawn over black and over white, which tells its alpha, also for old icons that
    /// have only a mask.
    fn picture(icon: HICON) -> Option<Vec<u32>> {
        let on = |ground: u32| -> Option<Vec<u32>> {
            unsafe {
                let dc = CreateCompatibleDC(None);
                let mut bits: *mut c_void = std::ptr::null_mut();
                let bitmap = CreateDIBSection(Some(dc), &bitmap_info(KEPT, KEPT), DIB_RGB_COLORS, &mut bits, None, 0);
                let Ok(bitmap) = bitmap else {
                    let _ = DeleteDC(dc);
                    return None;
                };
                let old = SelectObject(dc, HGDIOBJ(bitmap.0));
                let pixels = std::slice::from_raw_parts_mut(bits.cast::<u32>(), (KEPT * KEPT) as usize);
                pixels.fill(ground);
                let drawn = DrawIconEx(dc, 0, 0, icon, KEPT, KEPT, 0, None, DI_NORMAL).is_ok();
                let copy = drawn.then(|| pixels.to_vec());
                SelectObject(dc, old);
                let _ = DeleteObject(HGDIOBJ(bitmap.0));
                let _ = DeleteDC(dc);
                copy
            }
        };
        let black = on(0)?;
        let white = on(0x00ff_ffff)?;
        Some(black.iter().zip(&white).map(|(&b, &w)| with_alpha(b, w)).collect())
    }

    /// A pixel drawn over black and over white, as premultiplied ARGB.
    fn with_alpha(black: u32, white: u32) -> u32 {
        let part = |pixel: u32, shift: u32| (pixel >> shift) & 0xff;
        let through = [0, 8, 16].map(|s| part(white, s).saturating_sub(part(black, s))).into_iter().min().unwrap_or(0);
        let alpha = 255 - through;
        let color = |shift: u32| part(black, shift).min(alpha) << shift;
        (alpha << 24) | color(16) | color(8) | color(0)
    }

    fn bitmap_info(width: i32, height: i32) -> BITMAPINFO {
        BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    unsafe extern "system" fn listed(window: HWND, list: LPARAM) -> BOOL {
        unsafe {
            let list = &mut *(list.0 as *mut Vec<HWND>);
            if !IsWindowVisible(window).as_bool() {
                return TRUE;
            }
            if GetWindow(window, GW_OWNER).is_ok_and(|owner| !owner.0.is_null()) {
                return TRUE;
            }
            let style = GetWindowLongPtrW(window, GWL_EXSTYLE) as u32;
            if style & WS_EX_TOOLWINDOW.0 != 0 && style & WS_EX_APPWINDOW.0 == 0 {
                return TRUE;
            }
            if GetWindowTextLengthW(window) == 0 {
                return TRUE;
            }
            let mut cloaked = 0u32;
            let _ = DwmGetWindowAttribute(
                window,
                DWMWA_CLOAKED,
                (&raw mut cloaked).cast::<c_void>(),
                size_of::<u32>() as u32,
            );
            if cloaked != 0 {
                return TRUE;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(window, Some(&mut pid));
            if pid == windows::Win32::System::Threading::GetCurrentProcessId() {
                return TRUE;
            }
            list.push(window);
            TRUE
        }
    }

    fn icon_of(hwnd: HWND) -> Option<HICON> {
        unsafe {
            for kind in [ICON_BIG, ICON_SMALL2] {
                let mut result = 0usize;
                SendMessageTimeoutW(
                    hwnd,
                    WM_GETICON,
                    WPARAM(kind as usize),
                    LPARAM(0),
                    SMTO_ABORTIFHUNG,
                    40,
                    Some(&mut result),
                );
                if result != 0 {
                    return Some(HICON(result as *mut c_void));
                }
            }
            let class = GetClassLongPtrW(hwnd, GCLP_HICON);
            (class != 0).then(|| HICON(class as *mut c_void))
        }
    }

    /// How far an icon follows the pointer: 1 under it, 0 from `REACH` icons away.
    fn nearness(distance: f64) -> f64 {
        if distance.abs() >= REACH {
            return 0.0;
        }
        0.5 + 0.5 * (std::f64::consts::PI * distance / REACH).cos()
    }

    /// The left edge and the width of each of `count` slots of `slot` pixels from `start`, grown around the pointer.
    /// What is under the pointer stays there: the others are pushed to both sides.
    fn dock(count: usize, slot: f64, start: f64, pointer: f64, grown: f64) -> Vec<(f64, f64)> {
        let widths: Vec<f64> = (0..count)
            .map(|i| {
                let center = start + (i as f64 + 0.5) * slot;
                slot * (1.0 + GROWTH * grown * nearness((pointer - center) / slot))
            })
            .collect();
        // How much was added to the left of the pointer.
        let before: f64 = widths
            .iter()
            .enumerate()
            .map(|(i, width)| (width - slot) * ((pointer - start) / slot - i as f64).clamp(0.0, 1.0))
            .sum();
        let mut x = start - before;
        widths
            .into_iter()
            .map(|width| {
                let left = x;
                x += width;
                (left, width)
            })
            .collect()
    }

    /// `over` (premultiplied) on `under` (premultiplied).
    fn blend(under: u32, over: u32) -> u32 {
        let rest = 255 - (over >> 24);
        let part = |shift: u32| {
            let sum = ((over >> shift) & 0xff) + (((under >> shift) & 0xff) * rest + 127) / 255;
            sum.min(255) << shift
        };
        part(24) | part(16) | part(8) | part(0)
    }

    /// `color` (opaque RGB) at `coverage`, premultiplied.
    fn covered(color: u32, coverage: f64) -> u32 {
        let alpha = (coverage.clamp(0.0, 1.0) * 255.0).round() as u32;
        let part = |shift: u32| (((color >> shift) & 0xff) * alpha / 255) << shift;
        (alpha << 24) | part(16) | part(8) | part(0)
    }

    /// The canvas everything is put on.
    struct Canvas<'a> {
        pixels: &'a mut [u32],
        width: i32,
        height: i32,
    }

    impl Canvas<'_> {
        /// A capsule filled by `color`, which is given each pixel's place and its distance to the edge, and
        /// tells its alpha too.
        fn capsule(&mut self, left: f64, top: f64, width: f64, height: f64, color: impl Fn(usize, f64) -> (u32, f64)) {
            let radius = width.min(height) / 2.0;
            for row in (top.floor() as i32).max(0)..((top + height).ceil() as i32).min(self.height) {
                for col in (left.floor() as i32).max(0)..((left + width).ceil() as i32).min(self.width) {
                    let (x, y) = (f64::from(col) + 0.5, f64::from(row) + 0.5);
                    // Not `clamp`: in a circle rounding can put the lower bound above the upper one.
                    let dx = x - x.max(left + radius).min(left + width - radius);
                    let dy = y - y.max(top + radius).min(top + height - radius);
                    let edge = dx.hypot(dy) - radius;
                    if edge < 0.5 {
                        let at = (row * self.width + col) as usize;
                        let (color, alpha) = color(at, edge);
                        let over = covered(color, (0.5 - edge).clamp(0.0, 1.0) * alpha);
                        self.pixels[at] = blend(self.pixels[at], over);
                    }
                }
            }
        }

        /// A `KEPT` picture drawn `side` pixels wide, smoothed.
        fn picture(&mut self, picture: &[u32], left: f64, top: f64, side: f64) {
            let ratio = f64::from(KEPT) / side;
            // Smaller than it is kept: a few samples for each pixel, so that thin lines stay.
            let samples = (ratio.ceil() as i32).clamp(1, 4);
            for row in (top.floor() as i32).max(0)..((top + side).ceil() as i32).min(self.height) {
                for col in (left.floor() as i32).max(0)..((left + side).ceil() as i32).min(self.width) {
                    let mut sum = [0.0f64; 4];
                    for sy in 0..samples {
                        for sx in 0..samples {
                            let part = |s: i32| (f64::from(s) + 0.5) / f64::from(samples);
                            let u = (f64::from(col) + part(sx) - left) * ratio - 0.5;
                            let v = (f64::from(row) + part(sy) - top) * ratio - 0.5;
                            sample(picture, u, v, &mut sum);
                        }
                    }
                    let count = f64::from(samples * samples);
                    let over = sum.iter().enumerate().fold(0u32, |all, (i, value)| {
                        all | (((value / count).round() as u32).min(255) << (8 * i as u32))
                    });
                    if over >> 24 != 0 {
                        let at = (row * self.width + col) as usize;
                        self.pixels[at] = blend(self.pixels[at], over);
                    }
                }
            }
        }
    }

    /// Adds the picture's color between its four nearest pixels; outside it there is nothing.
    fn sample(picture: &[u32], u: f64, v: f64, sum: &mut [f64; 4]) {
        let (x, y) = (u.floor(), v.floor());
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let (px, py) = (x as i32 + dx, y as i32 + dy);
            if px < 0 || py < 0 || px >= KEPT || py >= KEPT {
                continue;
            }
            let near = |at: f64, base: f64, d: i32| if d == 0 { 1.0 - (at - base) } else { at - base };
            let weight = near(u, x, dx) * near(v, y, dy);
            let pixel = picture[(py * KEPT + px) as usize];
            for (i, value) in sum.iter_mut().enumerate() {
                *value += f64::from((pixel >> (8 * i as u32)) & 0xff) * weight;
            }
        }
    }

    /// Lays the bar out, draws it and puts it above the taskbar.
    fn draw(state: &mut State) {
        unsafe {
            let screen = GetDC(None);
            let memory = CreateCompatibleDC(Some(screen));
            let make_font = |size: f64| {
                CreateFontW(
                    -px(state, size),
                    0,
                    0,
                    0,
                    FW_SEMIBOLD.0 as i32,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET,
                    OUT_DEFAULT_PRECIS,
                    CLIP_DEFAULT_PRECIS,
                    ANTIALIASED_QUALITY,
                    (VARIABLE_PITCH.0 | FF_DONTCARE.0) as u32,
                    w!("Segoe UI"),
                )
            };
            let font = make_font(14.0);
            let old_font = SelectObject(memory, HGDIOBJ(font.0));
            let measure = |text: &str| -> SIZE {
                let wide: Vec<u16> = text.encode_utf16().collect();
                let mut size = SIZE::default();
                let _ = GetTextExtentPoint32W(memory, &wide, &mut size);
                size
            };

            let scale = state.scale;
            let head = px(state, if state.tray_out.is_some() { HEAD + BOX } else { HEAD });
            state.head = head;
            let side = px(state, SIDE);
            let pill = px(state, PILL);
            let pad = px(state, PAD);
            let divider = px(state, 14.0);
            // Right side, right to left: clock, date, battery, memory. Left side: the open apps.
            let glyphs = CreateFontW(
                -px(state, 16.0),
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
                w!("Segoe Fluent Icons"),
            );
            let apart = px(state, APART);
            let mut right: Vec<(String, u32, i32, Option<u8>)> = Vec::new();
            let shown = if state.tray_out.is_some() { state.tray.len() } else { 0 };
            let is_glyph = |panel: Option<u8>| matches!(panel, Some(QUICK | ARROW));
            let arrow = if shown > 0 { '\u{e70d}' } else { '\u{e70e}' };
            for (text, color, panel) in [
                (state.tray.first().map(|_| arrow).into_iter().collect(), 0x00f0_f1f4u32, Some(ARROW)),
                (state.battery.clone(), 0x00f0_f1f4, None),
                (state.ram.clone(), 0x00c4_c6cc, None),
                (state.shield.iter().map(|_| ' ').collect(), 0, Some(SHIELD)),
                (state.pads.iter().map(|_| ' ').collect(), 0, Some(CONTROLS)),
                (state.signs.iter().map(|sign| sign.glyph).collect(), 0x00f0_f1f4, Some(QUICK)),
                (state.date.clone(), 0x00f0_f1f4, Some(CALENDAR)),
                (state.clock.clone(), 0x00ff_ffff, Some(CALENDAR)),
            ] {
                if !text.is_empty() {
                    let glyph = is_glyph(panel);
                    SelectObject(memory, HGDIOBJ(if glyph { glyphs.0 } else { font.0 }));
                    SetTextCharacterExtra(memory, if glyph { apart } else { 0 });
                    // The space after the last glyph is not part of it.
                    let w = if panel == Some(SHIELD) {
                        px(state, SMALL)
                    } else if panel == Some(CONTROLS) {
                        let n = state.pads.len() as i32;
                        n * px(state, SMALL) + (n - 1) * px(state, 4.0)
                    } else {
                        measure(&text).cx - if glyph { apart } else { 0 }
                    };
                    right.push((text, color, w, panel));
                }
            }
            // The network and the sound go with the memory: closer to it, and with no line between.
            let together = px(state, 14.0);
            let between = |panel: Option<u8>| if matches!(panel, Some(SHIELD | CONTROLS | QUICK)) { together } else { divider * 2 + 1 };
            let right_w: i32 = right.iter().map(|(_, _, w, _)| *w).sum::<i32>()
                + right.iter().skip(1).map(|(_, _, _, panel)| between(*panel)).sum::<i32>();
            // The programs' icons, before the words.
            let small = px(state, SMALL_SLOT);
            let slot = (ICON + GAP) * scale;
            let apps_w = ((state.apps.len() + BUTTONS.len()) as f64 * slot).round() as i32;
            let base = (pad * 2 + apps_w + right_w + px(state, 48.0)).max(px(state, 760.0));
            let (width, height) = (base + side * 2, head + pill + px(state, FOOT));
            let mut work = RECT::default();
            let _ = SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                Some((&raw mut work).cast::<c_void>()),
                Default::default(),
            );
            let left = (work.left + work.right - width) / 2;
            // With Windows' taskbar hidden, it takes that one's place.
            let bottom = if crate::watch::alone() { GetSystemMetrics(SM_CYSCREEN) } else { work.bottom };
            let top = bottom - height;
            let place = RECT {
                left: left + side,
                top: top + head,
                right: left + side + base,
                bottom: top + head + pill,
            };
            if place != state.pill {
                state.pill = place;
                // Read at once: the picture there was is of another place. A bar that sees itself keeps the first.
                if state.sees && (state.live || state.behind.is_none()) {
                    if let Some(sharp) = read_screen(place) {
                        put_behind(state, sharp);
                    }
                }
            }
            if (state.lens.width, state.lens.height) != (base, pill) {
                state.lens = Lens::new(base, pill, scale);
            }
            let behind = state.behind.as_ref().filter(|behind| (behind.width, behind.height) == (base, pill));
            let bright = behind.is_some_and(|behind| behind.bright);

            let mut bits: *mut c_void = std::ptr::null_mut();
            let info = bitmap_info(width, height);
            let Ok(bitmap) = CreateDIBSection(Some(memory), &info, DIB_RGB_COLORS, &mut bits, None, 0) else {
                SelectObject(memory, old_font);
                let _ = DeleteObject(HGDIOBJ(font.0));
            let _ = DeleteObject(HGDIOBJ(glyphs.0));
                let _ = DeleteDC(memory);
                ReleaseDC(None, screen);
                return;
            };
            let old_bitmap = SelectObject(memory, HGDIOBJ(bitmap.0));
            let buffer = std::slice::from_raw_parts_mut(bits.cast::<u32>(), (width * height) as usize);
            buffer.fill(0);

            // Where the apps are, grown around the pointer.
            let start = f64::from(side + pad) - GAP * scale / 2.0;
            // Over the box, the programs below it rest.
            let over_tray = tray_at(state, state.pointer.0 as i32, state.pointer.1 as i32);
            let grown = if over_tray.is_some() { 0.0 } else { state.grown };
            let slots = dock(state.apps.len() + BUTTONS.len(), slot, start, state.pointer.0, grown);
            let under = slots.iter().filter(|_| over_tray.is_none()).position(|(left, w)| state.pointer.0 >= *left && state.pointer.0 < left + w);
            state.hits = slots
                .iter()
                .zip(
                    BUTTONS
                        .iter()
                        .map(|(_, panel)| Target::Panel(*panel))
                        .chain(state.apps.iter().map(App::target)),
                )
                .map(|((left, w), target)| (left.round() as i32, (left + w).round() as i32, target))
                .collect();

            // The texts first, white on black: how light a pixel is tells how much the text covers it.
            SetTextColor(memory, COLORREF(0x00ff_ffff));
            SetBkMode(memory, TRANSPARENT);
            let middle = head + pill / 2;
            let mut x = side + base - pad - right_w;
            let mut dividers = Vec::new();
            let mut signs_at = (0, 0);
            let mut arrow_at = (0, 0);
            let mut shield_x = 0;
            let mut pads_x = 0;
            let mut inks = Vec::new();
            for (index, (text, color, w, panel)) in right.iter().enumerate() {
                if index > 0 {
                    if !matches!(panel, Some(SHIELD | CONTROLS | QUICK)) {
                        dividers.push(x + divider);
                    }
                    x += between(*panel);
                }
                if *panel == Some(CONTROLS) {
                    pads_x = x;
                    let step = px(state, SMALL) + px(state, 4.0);
                    let keys: Vec<isize> = state.pads.iter().map(|icon| icon.key()).collect();
                    for (i, key) in keys.into_iter().enumerate() {
                        let left = x + i as i32 * step;
                        state.hits.push((left - px(state, 2.0), left + px(state, SMALL) + px(state, 2.0), Target::Tray(key)));
                    }
                    x += *w;
                    continue;
                }
                if *panel == Some(SHIELD) {
                    shield_x = x;
                    if let Some(icon) = &state.shield {
                        state.hits.push((x - together / 2, x + *w + together / 2, Target::Tray(icon.key())));
                    }
                    x += *w;
                    continue;
                }
                inks.push((x, x + *w, *color));
                if let Some(panel) = panel {
                    let before = if *panel == QUICK { together / 2 } else { divider };
                    state.hits.push((x - before, x + *w + divider, Target::Panel(*panel)));
                }
                let glyph = is_glyph(*panel);
                match *panel {
                    Some(QUICK) => signs_at = (x, *w),
                    Some(ARROW) => arrow_at = (x, *w),
                    _ => {}
                }
                SetTextCharacterExtra(memory, if glyph { apart } else { 0 });
                SelectObject(memory, HGDIOBJ(if glyph { glyphs.0 } else { font.0 }));
                let top = middle - px(state, if glyph { 8.0 } else { 10.0 });
                let wide: Vec<u16> = text.encode_utf16().collect();
                let _ = TextOutW(memory, x, top, &wide);
                x += *w;
            }
            SelectObject(memory, HGDIOBJ(font.0));
            SetTextCharacterExtra(memory, 0);
            // The name of the app under the pointer, once it has grown.
            let mut label = None;
            let box_w = shown as i32 * small + px(state, BOX_PAD) * 2;
            let box_x = (arrow_at.0 + arrow_at.1 / 2 - box_w / 2).clamp(side, (side + base - box_w).max(side));
            let box_y = head - px(state, BOX_GAP + BOX);
            state.tray_box = (shown > 0).then(|| RECT {
                left: box_x,
                top: box_y,
                right: box_x + box_w,
                bottom: box_y + px(state, BOX),
            });
            let tray_x = box_x + px(state, BOX_PAD);
            let over_icon = over_tray.map(|index| index.and_then(|index| state.tray.get(index).map(|icon| (index, icon))));
            let named = match (under, over_icon) {
                (Some(index), _) => {
                    let title = BUTTONS
                        .get(index)
                        .map_or_else(|| state.apps[index - BUTTONS.len()].title.as_str(), |(name, _)| name);
                    Some((title.to_owned(), slots[index]))
                }
                (None, Some(Some((index, icon)))) if !icon.tip.is_empty() => {
                    let place = (f64::from(tray_x + index as i32 * small), f64::from(small));
                    Some((shortened(icon.tip.lines().next().unwrap_or_default()), place))
                }
                // Not what is below the box.
                (None, Some(_)) => None,
                _ if !state.pads.is_empty() && {
                    let step = px(state, SMALL) + px(state, 4.0);
                    let at = state.pointer.0 as i32 - pads_x;
                    at >= 0 && at < state.pads.len() as i32 * step && at % step < px(state, SMALL)
                } => {
                    let step = px(state, SMALL) + px(state, 4.0);
                    let index = ((state.pointer.0 as i32 - pads_x) / step) as usize;
                    let tip = state.pads.get(index).map(|icon| icon.tip.lines().next().unwrap_or_default()).unwrap_or_default();
                    let tip = if tip.is_empty() { "Controle" } else { tip };
                    Some((shortened(tip), (f64::from(pads_x + index as i32 * step), SMALL * scale)))
                }
                _ if state.shield.is_some() && (0..px(state, SMALL)).contains(&(state.pointer.0 as i32 - shield_x)) => {
                    let tip = state.shield.as_ref().map(|icon| icon.tip.lines().next().unwrap_or_default());
                    let tip = tip.filter(|tip| !tip.is_empty()).unwrap_or("Segurança do Windows");
                    Some((shortened(tip), (f64::from(shield_x), SMALL * scale)))
                }
                _ if (arrow_at.0..arrow_at.0 + arrow_at.1).contains(&(state.pointer.0 as i32)) => {
                    let name = if shown > 0 { "Esconder ícones" } else { "Mostrar ícones escondidos" };
                    Some((name.to_owned(), (f64::from(arrow_at.0), f64::from(arrow_at.1))))
                }
                _ => {
                    let (left, half) = (f64::from(signs_at.0), f64::from(signs_at.1) / 2.0);
                    let index = ((state.pointer.0 - left) / half).floor();
                    let sign = if index == 0.0 || index == 1.0 { state.signs.get(index as usize) } else { None };
                    sign.map(|sign| (sign.name.clone(), (left + index * half, half)))
                }
            };
            if let Some((title, (left, w))) = named.filter(|_| state.grown > 0.6 && !state.drag.as_ref().is_some_and(|drag| drag.moved)) {
                let title = title.as_str();
                let size = measure(title);
                let (label_w, label_h) = (size.cx + px(state, 24.0), px(state, 28.0));
                let label_x = ((left + w / 2.0).round() as i32 - label_w / 2).clamp(0, (width - label_w).max(0));
                // Above the pill, or above the box.
                let above = if over_tray.is_some() { HEAD + BOX - 12.0 } else { HEAD - 4.0 };
                let label_y = head - px(state, above);
                let wide: Vec<u16> = title.encode_utf16().collect();
                let _ = TextOutW(memory, label_x + px(state, 12.0), label_y + (label_h - size.cy) / 2, &wide);
                label = Some((label_x, label_y, label_w, label_h));
            }
            let _ = windows::Win32::Graphics::Gdi::GdiFlush();
            let texts = buffer.to_vec();
            buffer.fill(0);

            let mut canvas = Canvas { pixels: buffer, width, height };
            let half = px(state, 12.0);
            // Its shadow, then the glass itself. Without a view of the screen it is dark.
            let shadow = f64::from(head) + 3.0 * scale;
            for (grow, alpha) in [(7.0, 0.025), (5.0, 0.03), (3.0, 0.04), (1.5, 0.05)] {
                let grow = grow * scale;
                canvas.capsule(
                    f64::from(side) - grow,
                    shadow - grow,
                    f64::from(base) + grow * 2.0,
                    f64::from(pill) + grow * 2.0,
                    |_, _| (0, alpha),
                );
            }
            for (at, bend) in state.lens.bends.iter().enumerate().filter(|(_, bend)| bend.cover > 0.0) {
                let (col, row) = (at as i32 % base, at as i32 / base);
                let color = behind.map_or(0x0016_171c, |behind| behind.through(bend));
                let slot = ((row + head) * width + col + side) as usize;
                canvas.pixels[slot] = blend(canvas.pixels[slot], covered(color, f64::from(bend.cover)));
            }
            let line = covered(if bright { 0 } else { 0x00ff_ffff }, 0.2);
            for x in dividers {
                for row in middle - half..middle + half {
                    let slot = (row * width + x) as usize;
                    canvas.pixels[slot] = blend(canvas.pixels[slot], line);
                }
            }
            for (from, to, color) in inks {
                let color = if bright { 0x0014_151a } else { color };
                for row in head..head + pill {
                    for col in from.max(0)..to.min(width) {
                        let at = (row * width + col) as usize;
                        let ink = covered(color, f64::from(texts[at] & 0xff) / 255.0);
                        canvas.pixels[at] = blend(canvas.pixels[at], ink);
                    }
                }
            }
            let size = SMALL * scale;
            let places = (0..).map(|index| f64::from(tray_x + index * small) + (f64::from(small) - size) / 2.0);
            if let Some(b) = state.tray_box {
                let (w, h) = (f64::from(b.right - b.left), f64::from(b.bottom - b.top));
                canvas.capsule(f64::from(b.left), f64::from(b.top), w, h, |_, edge| {
                    if edge > -1.3 { (0x0048_484c, 1.0) } else { (0x001e_1e20, 0.96) }
                });
            }
            // The box is always dark, the pill as what is behind it.
            let box_middle = f64::from(box_y) + BOX * scale / 2.0;
            let boxed = state.tray[..shown].iter().zip(places).map(|(icon, left)| (icon, left, box_middle, false));
            let shield = state.shield.iter().map(|icon| (icon, f64::from(shield_x), f64::from(middle), bright));
            let pad_step = px(state, SMALL) + px(state, 4.0);
            let pads = state
                .pads
                .iter()
                .enumerate()
                .map(|(i, icon)| (icon, f64::from(pads_x + i as i32 * pad_step), f64::from(middle), bright));
            for (icon, left, middle, bright) in boxed.chain(shield).chain(pads) {
                if let Some(pictures) = &icon.pictures {
                    let picture = &pictures[usize::from(bright)];
                    canvas.picture(picture, left, middle - size / 2.0, size);
                }
            }
            let floor = f64::from(middle) + ICON * scale / 2.0 - 2.0 * scale;
            for (index, (left, w)) in slots.iter().enumerate() {
                let app = index.checked_sub(BUTTONS.len()).map(|app| &state.apps[app]);
                let hwnd = app.map_or(HWND::default(), |app| app.hwnd);
                let target = app.map_or_else(|| Target::Panel(BUTTONS[index].1), App::target);
                let up = state.hops.get(&key_of(target)).and_then(|since| hop(since.elapsed().as_secs_f64()));
                // The held one is under the pointer, and its place stays empty.
                let held = state.drag.as_ref().filter(|drag| {
                    drag.moved && app.and_then(|app| app.program.as_ref()).is_some_and(|p| p.target == drag.target)
                });
                let left = &held.map_or(*left, |drag| f64::from(drag.at) - w / 2.0);
                let size = w * ICON / (ICON + GAP);
                let picture = match app {
                    Some(app) => &*app.picture,
                    None => &state.buttons[usize::from(bright)][index],
                };
                canvas.picture(picture, left + (w - size) / 2.0, floor - size - up.unwrap_or(0.0) * scale, size);
                if !hwnd.0.is_null() {
                    let dot = 4.0 * scale;
                    let ink = if bright { 0x0014_151a } else { 0x00ff_ffff };
                    let alpha = if hwnd == state.front { 1.0 } else { 0.45 };
                    canvas.capsule(left + (w - dot) / 2.0, floor + 4.0 * scale, dot, dot, |_, _| (ink, alpha));
                }
            }
            if let Some((x, y, w, h)) = label {
                canvas.capsule(f64::from(x), f64::from(y), f64::from(w), f64::from(h), |at, edge| {
                    let text = texts[at] & 0x00ff_ffff;
                    if edge > -1.3 {
                        (0x0048_484c, 1.0)
                    } else {
                        // The brighter of the two, channel by channel: the text is white on black.
                        let part = |s: u32| ((text >> s) & 0xff).max((0x001e_1e20 >> s) & 0xff) << s;
                        (part(16) | part(8) | part(0), 1.0)
                    }
                });
            }

            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let _ = UpdateLayeredWindow(
                state.window,
                Some(screen),
                Some(&POINT { x: left, y: top }),
                Some(&SIZE { cx: width, cy: height }),
                Some(memory),
                Some(&POINT { x: 0, y: 0 }),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );

            SelectObject(memory, old_bitmap);
            SelectObject(memory, old_font);
            let _ = DeleteObject(HGDIOBJ(bitmap.0));
            let _ = DeleteObject(HGDIOBJ(font.0));
            let _ = DeleteObject(HGDIOBJ(glyphs.0));
            let _ = DeleteDC(memory);
            ReleaseDC(None, screen);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn icons_at_rest_keep_their_places() {
            assert_eq!(dock(3, 40.0, 10.0, 50.0, 0.0), [(10.0, 40.0), (50.0, 40.0), (90.0, 40.0)]);
        }

        #[test]
        fn the_icon_under_the_pointer_grows_most_and_stays_under_it() {
            for pointer in [12.0, 70.0, 95.0, 205.0] {
                let slots = dock(5, 40.0, 10.0, pointer, 1.0);
                let under = slots.iter().position(|(l, w)| pointer >= *l && pointer < l + w).unwrap();
                assert_eq!(under, ((pointer - 10.0) / 40.0) as usize);
                assert!(slots.iter().all(|(_, w)| *w <= slots[under].1 && *w >= 40.0));
                assert!(slots.windows(2).all(|p| (p[0].0 + p[0].1 - p[1].0).abs() < 1e-9));
            }
        }

        #[test]
        fn full_screen_covers_the_display_and_a_maximized_window_does_not() {
            let rect = |left, top, right, bottom| RECT { left, top, right, bottom };
            let display = rect(0, 0, 2560, 1440);
            assert!(covers(display, display));
            assert!(!covers(rect(-8, -8, 2568, 1400), display));
            assert!(is_shell("Progman") && !is_shell("UnrealWindow"));
        }

        #[test]
        fn alpha_is_told_from_black_and_white() {
            assert_eq!(with_alpha(0, 0x00ff_ffff), 0);
            assert_eq!(with_alpha(0x0012_3456, 0x0012_3456), 0xff12_3456);
        }

        #[test]
        fn a_dot_is_drawn_wherever_it_is() {
            let mut pixels = vec![0; 60 * 20];
            for step in 0..5000 {
                let mut canvas = Canvas { pixels: &mut pixels, width: 60, height: 20 };
                let at = f64::from(step) * 0.0137;
                canvas.capsule(at, at / 5.0, 4.0, 4.0, |_, _| (0x00ff_ffff, 1.0));
            }
            assert!(pixels.iter().any(|&p| p == 0xffff_ffff));
        }

        #[test]
        fn a_hop_starts_and_ends_on_the_floor() {
            assert_eq!(hop(0.0), Some(0.0));
            assert!((hop(0.21).unwrap() - 18.0).abs() < 1e-9);
            assert!(hop(0.42).unwrap() < 1e-9);
            assert_eq!(hop(1.01), None);
        }

        #[test]
        fn the_grown_icons_stay_in_the_pill() {
            for pointer in 0..500 {
                let slots = dock(11, 40.0, 32.0, f64::from(pointer), 1.0);
                assert!(slots[0].0 + slots[0].1 * 0.1 > 4.0, "{pointer}: {:?}", slots[0]);
            }
        }

        #[test]
        fn glass_is_clear_in_the_middle_and_bends_inwards_at_its_edge() {
            let lens = Lens::new(200, 56, 1.0);
            let middle = &lens.bends[28 * 200 + 100];
            assert!(middle.rim < 0.01 && (middle.from.0 - 100.0).abs() < 0.1);
            let top = &lens.bends[200 + 100];
            assert!(top.from.1 > 10.0 && top.from.1 < 40.0, "{}", top.from.1);
            assert_eq!(lens.bends[0].cover, 0.0);
        }

        #[test]
        fn softening_keeps_a_plain_picture_and_its_light() {
            let mut plain = vec![0x0080_4020; 40 * 10];
            soften(&mut plain, 40, 10, 3);
            assert!(plain.iter().all(|&p| p == 0x0080_4020));
            assert!((lightness(&[0x00ff_ffff; 4]) - 1.0).abs() < 1e-9);
        }

        #[test]
        fn words_turn_dark_over_a_bright_background() {
            assert!(Behind::new(8, 8, vec![0x00ff_ffff; 64], 1.0, false).bright);
            assert!(!Behind::new(8, 8, vec![0x0020_2020; 64], 1.0, true).bright);
        }

        #[test]
        fn a_held_icon_moves_only_the_way_the_pointer_goes() {
            assert!(swaps(0, 2, true) && swaps(2, 1, false));
            assert!(!swaps(1, 0, true) && !swaps(0, 1, false) && !swaps(1, 1, true));
        }

        #[test]
        fn panels_are_told_by_their_program() {
            assert_eq!(panel_of(r"C:\W\StartMenuExperienceHost.exe"), Some(0));
            assert_eq!(panel_of(r"C:\W\SearchHost.exe"), Some(b'S'));
            assert_eq!(panel_of(r"C:\Windows\explorer.exe"), None);
        }

        #[test]
        fn long_titles_are_cut() {
            assert_eq!(shortened("Spotify"), "Spotify");
            assert_eq!(shortened(&"a".repeat(60)).chars().count(), 42);
        }
    }
}
