// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 zickrian

use isle_assistant::provider::Provider;

use crate::clock::Seconds;
use crate::settings::{AutoHide, ClockFormat, Look, Monitor, Settings, Shape, UsageLayout};

/// A section on the left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Island,
    Pages,
    Calendar,
    /// What shows in the island on its own (GNOME Settings' Alerts page).
    Alerts,
    Usage,
    Assistant,
    About,
}

pub const SECTIONS: [Section; 7] = [
    Section::Island,
    Section::Pages,
    Section::Calendar,
    Section::Alerts,
    Section::Usage,
    Section::Assistant,
    Section::About,
];

impl Section {
    pub fn name(self) -> &'static str {
        match self {
            Self::Island => "Ilha",
            Self::Calendar => "Calendário",
            Self::Pages => "Páginas",
            Self::Alerts => "Alertas",
            Self::Usage => "Uso de IA",
            Self::Assistant => "Assistente",
            Self::About => "Sobre",
        }
    }
}

/// An AI plan the Usage page can show, as Settings names it (prefs.js's `usageProviders`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plan {
    Claude,
    Codex,
    Agy,
}

impl Plan {
    const ALL: [Plan; 3] = [Plan::Claude, Plan::Codex, Plan::Agy];

    pub fn id(self) -> &'static str {
        match self {
            Plan::Claude => "claude",
            Plan::Codex => "codex",
            Plan::Agy => "agy",
        }
    }

    fn of(id: &str) -> Option<Plan> {
        Self::ALL.into_iter().find(|plan| plan.id() == id)
    }

    fn title(self) -> &'static str {
        match self {
            Plan::Claude => "Claude",
            Plan::Codex => "ChatGPT",
            Plan::Agy => "Antigravity",
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Plan::Claude => "Conectado com o Claude Code",
            Plan::Codex => "Conectado com o Codex",
            Plan::Agy => "Lido com o agy quando a página Uso abre, no máximo a cada 30 minutos",
        }
    }
}

/// Each plan's place on the Usage page, as a choice; and the shares of a limit that warn (50 to 99, 50 to 100:
/// GNOME's spin rows, as a list to pick from).
const PLACES: [&str; 3] = ["Primeiro", "Segundo", "Terceiro"];
const PERCENTS: [&str; 51] = [
    "50%", "51%", "52%", "53%", "54%", "55%", "56%", "57%", "58%", "59%", "60%", "61%", "62%",
    "63%", "64%", "65%", "66%", "67%", "68%", "69%", "70%", "71%", "72%", "73%", "74%", "75%",
    "76%", "77%", "78%", "79%", "80%", "81%", "82%", "83%", "84%", "85%", "86%", "87%", "88%",
    "89%", "90%", "91%", "92%", "93%", "94%", "95%", "96%", "97%", "98%", "99%", "100%",
];

/// One setting a row changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Look,
    GlassTint,
    Shape,
    /// The second and third activities in pills of their own (GNOME's `split-pills`; the pill shape only).
    SplitPills,
    /// The capture button in the open island's header (GNOME's `capture-button`).
    CaptureButton,
    /// The tabs without their names (GNOME's `icon-only-tabs`).
    IconOnlyTabs,
    ClockFormat,
    /// Seconds on the clock (GNOME's `clock-seconds`).
    ClockSeconds,
    ShowAmPm,
    IslandClock,
    ShowDate,
    ReserveTop,
    /// The strip "Espaço próprio" keeps, from glass to black (GNOME's Top bar).
    TopBar,
    OpenOnHover,
    HideInFullscreen,
    /// Kept by Windows (your Run list), not in Isle's file.
    StartWithWindows,
    /// GNOME's Island page: the notch's height, the song's title on the closed island, how long the pointer rests
    /// before it opens, tabs turning on hover, hiding itself, its display, alerts over a full-screen app.
    SongTitle,
    HoverDelay,
    HoverTabs,
    AutoHide,
    AutoHideDelay,
    SmallTab,
    IslandMonitor,
    AlertsOverFullscreen,
    RevealInFullscreen,
    TrackPeek,
    /// A page's shortcut, by the page's name.
    PageShortcut(&'static str),
    CheckUpdates,
    /// The Calendar page's: alerts before events, how long before, and the world clocks.
    EventAlerts,
    EventAlertMinutes,
    WorldClocks,
    PrivacyIndicators,
    AppUsage,
    DevicesPage,
    /// A button: Isle forgets the app usage, once asked whether to.
    ClearAppUsage,
    /// The tabs back in Isle's own order, and every setting back to how Isle came.
    ResetPageOrder,
    ResetSettings,
    AlertPower,
    AlertBluetooth,
    AlertBluetoothBattery,
    Lyrics,
    LyricsNetease,
    UsageEnabled,
    /// A plan shown on the Usage page, and its place there.
    UsagePlan(Plan),
    UsageOrder(Plan),
    UsageLayout,
    UsageWarn,
    UsageCritical,
    ReplaceOsd,
    AlertNetwork,
    AlertCapsLock,
    SeekbarWave,
    Chimes,
    FocusDnd,
    WindowsBanners,
    TallNotifications,
    TallNotificationsFit,
    /// Other apps' notifications read from Windows' own list (an Isle Windows shares none with), and Isle left
    /// out of screenshots, recordings and shared screens.
    NotificationsDirect,
    HideFromCapture,
    CallActivity,
    CallPreview,
    /// A page's tab (GNOME's Pages → Tabs, `hidden-pages`), by its name there.
    PageTab(&'static str),
    /// A page's card on Home (GNOME's `home-cards`), by its name there; and the Home group's words.
    HomeCard(&'static str),
    HomeCardsNote,
    ClipboardHistory,
    /// Buttons: the clipboard's history cleared (once asked whether to); a program off the list of those whose
    /// copies are never kept, by its place there; and one of the programs open now onto it.
    ClearClipboard,
    IgnoredApp(usize),
    AddIgnoredApp,
    /// Answering Claude Code, and Codex, from the island (`agent-alerts-claude`, `agent-alerts-codex`).
    AgentClaude,
    AgentCodex,
    /// The assistant (GNOME's Assistant page).
    VoiceAssistant,
    VoiceShortcut,
    VoiceProvider,
    /// The model of the AI picked (Claude's when Automatic).
    VoiceModel,
    KeepChat,
    UseSelection,
    ReadNotifications,
    BotShape,
    BotColor,
    BotGlow,
    /// A button: the conversation gone now, here and the AI's copy (once asked whether to).
    ClearChat,
    /// What the Assistant page says about the AIs, a line each.
    AboutAi(u8),
    /// Where updating stands, with its button (Update, Check now, Try again); and the bug report, copied.
    Update,
    BugReport,
}

/// What Settings says that is not a setting, as Isle last noted it (`note`): where updating stands and the time it is
/// told by (seconds since 1970, and how far the clock here is ahead of UTC), whether the bug report was just copied.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Notes {
    pub update: crate::updating::UpdateNote,
    pub now: u64,
    pub offset: i64,
    pub report_copied: bool,
    pub chat: bool,
    pub agents_found: [bool; 2],
    pub agents_refused: [Option<String>; 2],
}

static NOTES: std::sync::Mutex<Option<Notes>> = std::sync::Mutex::new(None);

/// Notes what Settings says besides the settings; whether anything changed.
pub fn note(change: impl FnOnce(&mut Notes)) -> bool {
    let mut notes = NOTES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let before = notes.clone().unwrap_or_default();
    let mut next = before.clone();
    change(&mut next);
    let changed = next != before;
    *notes = Some(next);
    changed
}

/// What was last noted.
pub fn notes() -> Notes {
    NOTES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
        .unwrap_or_default()
}

/// Words made as Isle runs (a program's name, a version found) for a row, which holds its words for good: each
/// kept once, however often asked for. They are few: the programs on a list, the versions Isle hears of.
fn kept(words: &str) -> &'static str {
    static KEPT: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
    let mut kept = KEPT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(same) = kept.iter().find(|have| **have == words) {
        return same;
    }
    let made: &'static str = Box::leak(words.to_owned().into_boxed_str());
    kept.push(made);
    made
}

/// The AIs Isle on Windows asks, as prefs.js names them.
const PROVIDERS: [(&str, &str); 3] = [
    ("claude", "Claude Code"),
    ("codex", "Codex (ChatGPT)"),
    ("agy", "Antigravity"),
];

/// The AIs Settings offers: "auto" first, then only those of `installed` (their ids), as prefs.js offers only what is
/// on the computer; and the one picked in Settings even if it has since been removed.
pub fn offered_providers(installed: &[&str], picked: &str) -> Vec<(&'static str, &'static str)> {
    let mut offered = vec![("auto", "Automático")];
    offered.extend(
        PROVIDERS
            .iter()
            .filter(|(id, _)| installed.contains(id) || *id == picked)
            .copied(),
    );
    offered
}

/// Whether Windows shares no notifications with this Isle (it has no package identity), so reading Windows' own
/// list is Isle's to offer: said once as Isle starts (`notifications_turned_away`).
static TURNED_AWAY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn notifications_turned_away(away: bool) {
    TURNED_AWAY.store(away, std::sync::atomic::Ordering::Relaxed);
}

/// The AIs installed here, by their ids.
fn installed_ids() -> Vec<&'static str> {
    crate::ai::installed_here()
        .into_iter()
        .map(|provider| provider.id())
        .collect()
}

/// What Automatic is called: with the AI it will ask (`automatic`, its id), as prefs.js's "Automático (Claude Code)".
fn automatic_name(automatic: Option<&str>) -> &'static str {
    match automatic {
        Some("claude") => "Automático (Claude Code)",
        Some("codex") => "Automático (Codex)",
        Some("agy") => "Automático (Antigravity)",
        _ => "Automático",
    }
}

/// The AI that answers for Automatic here, by its id.
fn automatic_id() -> Option<&'static str> {
    crate::ai::automatic_here().map(|provider| provider.id())
}

/// `offered`'s names as a row's choices, Automatic with the AI it will ask (`automatic`).
fn provider_names(
    offered: &[(&'static str, &'static str)],
    automatic: Option<&str>,
) -> &'static [&'static str] {
    static KEPT: std::sync::Mutex<Vec<&'static [&'static str]>> = std::sync::Mutex::new(Vec::new());
    let names: Vec<&'static str> = offered
        .iter()
        .enumerate()
        .map(|(i, (_, name))| match (i, offered.len()) {
            (0, 1) => "Nenhum instalado",
            (0, _) => automatic_name(automatic),
            _ => *name,
        })
        .collect();
    let mut kept = KEPT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(same) = kept.iter().find(|list| **list == names.as_slice()) {
        return same;
    }
    let made: &'static [&'static str] = Box::leak(names.into_boxed_slice());
    kept.push(made);
    made
}
const KEEP: [(&str, &str); 3] = [
    ("day", "Até meia-noite"),
    ("idle-2h", "2 horas sem uma palavra"),
    ("idle-30m", "30 minutos sem uma palavra"),
];
const KEEP_NAMES: [&str; 3] = [
    "Até meia-noite",
    "2 horas sem uma palavra",
    "30 minutos sem uma palavra",
];
/// The bot's shapes as Settings names them (bot.js's and botMascots.js's labels, in their order).
const SHAPE_NAMES: [&str; 26] = [
    "Círculo",
    "Seixo",
    "Squircle",
    "Cápsula",
    "Nuvem",
    "Hexágono",
    "Gota",
    "Fantasma",
    "Gato",
    "Coelho",
    "Touro",
    "Estrela",
    "Escudo",
    "Foguete",
    "Balão de fala",
    "Lâmpada",
    "Cérebro",
    "Livro",
    "Caneca",
    "Lupa",
    "Controle",
    "Chapéu de bruxa",
    "Pincel",
    "Broto",
    "Regador",
    "Pedrisco",
];
/// Natural, then Isle's colours (bot.js's COLORS), then one of the user's own (prefs.js's `customColor`).
const COLOR_NAMES: [&str; 13] = [
    "Natural: as cores de cada objeto",
    "Nuvem",
    "Tinta",
    "Pêssego",
    "Coral",
    "Âmbar",
    "Menta",
    "Verde-azulado",
    "Céu",
    "Lavanda",
    "Rosa",
    "Grafite",
    "Sua própria cor",
];
const GLOW_NAMES: [&str; 3] = ["A cor dele", "Violeta a ciano", "Sua própria cor"];
/// The colour Windows' colour dialog starts at while none of the user's own is set (prefs.js's).
const OWN_COLOR_START: [u8; 3] = [0x8e, 0x7d, 0xff];

/// Whether choosing the `i`th of `key`'s row asks for a colour of the user's own (Windows' colour dialog) rather
/// than setting one: the Colour's last tile, the Glow's last choice.
pub fn asks_colour(key: Key, i: usize) -> bool {
    matches!(key, Key::BotColor if i == COLOR_NAMES.len() - 1)
        || matches!(key, Key::BotGlow if i == GLOW_NAMES.len() - 1)
}

/// The colour of the user's own `key`'s row has now, else the one the dialog starts at.
pub fn own_colour(settings: &Settings, key: Key) -> [u8; 3] {
    let now = if key == Key::BotGlow {
        &settings.bot_glow
    } else {
        &settings.bot_color
    };
    crate::bot::hex(now).map_or(OWN_COLOR_START, |rgb| {
        rgb.map(|v| (v * 255.0).round() as u8)
    })
}

/// `settings` with `rgb` as `key`'s colour of the user's own, stored as GNOME stores it ("#rrggbb").
pub fn with_own_colour(settings: &Settings, key: Key, [r, g, b]: [u8; 3]) -> Settings {
    let mut next = settings.clone();
    let hex = format!("#{r:02x}{g:02x}{b:02x}");
    match key {
        Key::BotColor => next.bot_color = hex,
        Key::BotGlow => next.bot_glow = hex,
        _ => {}
    }
    next
}

/// The place of `value` among `choices`' values (the first when it isn't one).
fn place(choices: &[(&str, &str)], value: &str) -> usize {
    choices.iter().position(|(v, _)| *v == value).unwrap_or(0)
}

/// The colours' ids in COLOR_NAMES' order.
fn color_ids() -> impl Iterator<Item = &'static str> {
    std::iter::once(crate::bot::NATURAL).chain(crate::bot::COLORS.iter().map(|c| c.id))
}

/// The AI whose model row shows: the one picked; for Automatic the one it will ask (`automatic`), Claude Code
/// while none is installed.
fn model_provider<'a>(settings: &'a Settings, automatic: Option<&'a str>) -> &'a str {
    match settings.voice_provider.as_str() {
        "auto" | "" => automatic.unwrap_or("claude"),
        other => other,
    }
}

/// The model row of the AI that answers (`ai::models::row`): its plan's models as last found, by their names.
fn model_row(settings: &Settings) -> (Provider, crate::ai::models::Row) {
    let id = model_provider(settings, automatic_id());
    let provider = Provider::from_id(id)
        .filter(|&provider| crate::ai::runs_here(provider))
        .unwrap_or(Provider::Claude);
    let found = crate::ai::found_here()
        .into_iter()
        .find(|found| found.provider == provider);
    let (installed, signed_in) = found.map_or((false, false), |f| (f.installed, f.signed_in));
    let picked = settings.model_for(provider.id());
    let row = crate::ai::models::read(|known| {
        crate::ai::models::row(known, provider, picked, installed, signed_in)
    });
    (provider, row)
}

/// `names` as a row's choices, kept for good as a row holds them: each list once, however often asked for. They are
/// few: one per plan's list of models seen while Isle runs.
fn kept_names(names: &[String]) -> &'static [&'static str] {
    static KEPT: std::sync::Mutex<Vec<&'static [&'static str]>> = std::sync::Mutex::new(Vec::new());
    let names: Vec<&'static str> = names.iter().map(|name| kept(name)).collect();
    let mut kept = KEPT
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(same) = kept.iter().find(|list| **list == names.as_slice()) {
        return same;
    }
    let made: &'static [&'static str] = Box::leak(names.into_boxed_slice());
    kept.push(made);
    made
}

/// The model rows drawn so far: each list of names with its AI and the model each name stands for. A pick from a
/// row's menu is the model it showed (`choose`), whatever list has come since.
type Drawn = Vec<(&'static [&'static str], Provider, Vec<String>)>;
static DRAWN: std::sync::Mutex<Drawn> = std::sync::Mutex::new(Vec::new());

/// The model row for drawing: its names kept (`kept_names`), and the models they stand for noted (`DRAWN`).
fn drawn_model_row(settings: &Settings) -> (&'static [&'static str], &'static str) {
    let (provider, row) = model_row(settings);
    let names = kept_names(&row.names);
    let mut drawn = DRAWN
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let same = |(list, by, _): &(&'static [&'static str], Provider, Vec<String>)| {
        std::ptr::eq(*list, names) && *by == provider
    };
    match drawn.iter_mut().find(|entry| same(entry)) {
        Some(entry) => entry.2.clone_from(&row.ids),
        None => drawn.push((names, provider, row.ids)),
    }
    (names, kept(&row.subtitle))
}

/// Settings' pick `model` for `provider`.
fn set_model(next: &mut Settings, provider: Provider, model: String) {
    match provider {
        Provider::Codex => next.voice_codex_model = model,
        Provider::Agy => next.voice_agy_model = model,
        _ => next.voice_claude_model = model,
    }
}

/// The settings with the `i`th of `names`, the choices a row's menu showed, picked: as `set`, except that a model is
/// the one the menu named, though the AI's list may have changed while it was open.
pub fn choose(settings: &Settings, key: Key, names: &'static [&'static str], i: usize) -> Settings {
    if key == Key::VoiceProvider {
        let mut next = settings.clone();
        next.voice_provider = PROVIDERS
            .iter()
            .find(|(_, name)| names.get(i).filter(|_| i > 0) == Some(name))
            .map_or("auto", |(id, _)| id)
            .into();
        return next;
    }
    if let Key::UsageOrder(plan) = key {
        let mut next = settings.clone();
        let listed = LISTED_PLANS.with_borrow(Clone::clone);
        next.usage_order = crate::usage::moved(&settings.usage_order, &listed, plan.id(), i);
        return next;
    }
    if key == Key::VoiceModel {
        let drawn = DRAWN
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let shown = drawn
            .iter()
            .find(|(list, _, _)| std::ptr::eq(*list, names))
            .and_then(|(_, provider, ids)| Some((*provider, ids.get(i)?.clone())));
        if let Some((provider, model)) = shown {
            let mut next = settings.clone();
            set_model(&mut next, provider, model);
            return next;
        }
    }
    set(settings, key, Value::Chosen(i))
}

/// The assistant's groups: the voice assistant itself, then its look (prefs.js's `_voicePage` and `lookGroup`).
fn assistant(settings: &Settings) -> Vec<Group> {
    let automatic = automatic_id();
    let (model_names, model_about) = drawn_model_row(settings);
    let offered = offered_providers(&installed_ids(), &settings.voice_provider);
    let chat = self::notes().chat;
    // What a person should know before asking (prefs.js's "About the AIs", said for Windows): which AIs Isle
    // works with here, how each is installed and signed in to, and whose plan pays for the answers.
    let installed = installed_ids();
    let how = |id: &str, found: &'static str, install: &'static str| {
        if installed.contains(&id) {
            found
        } else {
            install
        }
    };
    let mut notes = vec![
        Row {
            key: Key::AboutAi(0),
            title: "Três IAs funcionam com o Isle",
            subtitle: "Claude Code, Codex (ChatGPT) e Antigravity. Instale uma, entre na conta e o Isle a encontra",
            control: Control::Note,
        },
        Row {
            key: Key::AboutAi(1),
            title: "Claude Code",
            subtitle: how(
                "claude",
                "Instalado neste PC. Ainda não entrou? Execute claude em um terminal",
                "No PowerShell: irm https://claude.ai/install.ps1 | iex. Depois execute claude e entre na conta",
            ),
            control: Control::Note,
        },
        Row {
            key: Key::AboutAi(2),
            title: "Codex (ChatGPT)",
            subtitle: how(
                "codex",
                "Instalado neste PC. Ainda não entrou? Execute codex login em um terminal",
                "Instale o Node.js e, em um terminal: npm i -g @openai/codex. Depois execute codex login",
            ),
            control: Control::Note,
        },
        Row {
            key: Key::AboutAi(3),
            title: "Antigravity",
            subtitle: how(
                "agy",
                "Instalado neste PC. Ainda não entrou? Execute agy em um terminal",
                "Pegue o instalador em antigravity.google, depois execute agy e entre com o Google",
            ),
            control: Control::Note,
        },
        Row {
            key: Key::AboutAi(4),
            title: "Sua própria assinatura",
            subtitle: "O Isle não tem IA nem conta própria: as respostas usam o seu plano nessa IA e contam nele",
            control: Control::Note,
        },
        Row {
            key: Key::AboutAi(5),
            title: "O que sai deste computador",
            subtitle: "O que você pergunta e deixa ela ver vai para a IA escolhida, e para mais nenhum lugar",
            control: Control::Note,
        },
    ];
    if installed.contains(&"agy") {
        notes.push(Row {
            key: Key::AboutAi(6),
            title: "Termos do Antigravity",
            subtitle: "Os termos dele proíbem ferramentas de terceiros; o Isle só executa o agy oficial, por sua conta e risco",
            control: Control::Note,
        });
    }
    vec![
        Group {
            title: "Assistente",
            rows: vec![
                Row {
                    key: Key::VoiceAssistant,
                    title: "Assistente de IA",
                    subtitle: if installed.is_empty() {
                        "Desligado até o Isle encontrar uma IA: instale uma das três abaixo"
                    } else {
                        "O atalho e o \u{2726} na ilha aberta. Desligado: o Isle nunca consulta uma IA"
                    },
                    control: Control::Switch,
                },
                Row {
                    key: Key::VoiceShortcut,
                    title: "Atalho",
                    subtitle: "Abre o assistente, pronto para você digitar",
                    control: Control::Recorder,
                },
                Row {
                    key: Key::VoiceProvider,
                    title: "IA que responde",
                    subtitle: if offered.len() > 1 {
                        "Qual IA responde, com a sua conta"
                    } else {
                        "Instale o Claude Code, o Codex ou o Antigravity e entre"
                    },
                    control: Control::Choice(provider_names(&offered, automatic)),
                },
                Row {
                    key: Key::VoiceModel,
                    title: "Modelo",
                    subtitle: model_about,
                    control: Control::Choice(model_names),
                },
                Row {
                    key: Key::KeepChat,
                    title: "Manter a conversa",
                    subtitle: "No máximo um dia; depois é apagada, com a cópia da IA",
                    control: Control::Choice(&KEEP_NAMES),
                },
                // Clickable only while there is one (prefs.js's `clearChat`).
                Row {
                    key: Key::ClearChat,
                    title: "Limpar a conversa agora",
                    subtitle: if chat {
                        "Apaga aqui e a cópia dela na IA"
                    } else {
                        "Não há conversa para limpar"
                    },
                    control: if chat {
                        Control::Button("Limpar\u{2026}")
                    } else {
                        Control::Note
                    },
                },
                Row {
                    key: Key::UseSelection,
                    title: "Usar o texto selecionado",
                    subtitle: "A IA vê o que você seleciona; nunca de terminais ou gerenciadores de senha",
                    control: Control::Switch,
                },
                Row {
                    key: Key::ReadNotifications,
                    title: "Ler notificações",
                    subtitle: "Deixa a IA ler suas notificações recentes quando você perguntar sobre elas",
                    control: Control::Switch,
                },
            ],
        },
        Group {
            title: "Aparência",
            rows: vec![
                Row {
                    key: Key::BotShape,
                    title: "Forma",
                    subtitle: "Como o assistente aparece",
                    control: Control::Picker(&SHAPE_NAMES, Tiles::BotShape),
                },
                Row {
                    key: Key::BotColor,
                    title: "Cor",
                    subtitle: "O corpo dele e a luz que ele traz à ilha",
                    control: Control::Picker(&COLOR_NAMES, Tiles::BotColor),
                },
                Row {
                    key: Key::BotGlow,
                    title: "Brilho",
                    subtitle: "A luz na borda da ilha enquanto o assistente está aberto",
                    control: Control::Choice(&GLOW_NAMES),
                },
            ],
        },
        Group {
            title: "Sobre a IA",
            rows: notes,
        },
    ]
}

/// The clipboard's groups (prefs.js's Clipboard and "Never Keep Copies From"): the history and its clearing, then
/// the programs whose copies are never kept, each with a way off the list, and a way onto it.
fn clipboard(settings: &Settings) -> Vec<Group> {
    let mut never: Vec<Row> = settings
        .clipboard_ignored_apps
        .iter()
        .enumerate()
        .map(|(place, name)| Row {
            key: Key::IgnoredApp(place),
            title: kept(name),
            subtitle: "Cópias feitas nela nunca são guardadas",
            control: Control::Button("Remover"),
        })
        .collect();
    never.push(Row {
        key: Key::AddIgnoredApp,
        title: "Adicionar um app",
        subtitle: "Um que copiou recentemente, ou um aberto agora",
        control: Control::Button("Adicionar\u{2026}"),
    });
    vec![
        Group {
            title: "Área de transferência",
            rows: vec![
                Row {
                    key: Key::ClipboardHistory,
                    title: "Guardar o histórico da área de transferência",
                    subtitle: "O que você copia; senhas de gerenciadores de senha nunca são guardadas",
                    control: Control::Switch,
                },
                Row {
                    key: Key::ClearClipboard,
                    title: "Limpar histórico",
                    subtitle: "Itens fixados são mantidos",
                    control: Control::Button("Limpar\u{2026}"),
                },
            ],
        },
        Group {
            title: "Nunca guardar cópias de",
            rows: never,
        },
    ]
}

/// The About page's groups: where updating stands and the switch to look (prefs.js's `updateRows`), the bug
/// report, and the reset.
fn about(settings: &Settings) -> Vec<Group> {
    let notes = notes();
    let (title, subtitle, button) = crate::updating::update_row(
        &notes.update,
        settings.check_updates,
        notes.now,
        notes.offset,
    );
    vec![
        Group {
            title: "Atualizações",
            rows: vec![
                Row {
                    key: Key::Update,
                    title: kept(&title),
                    subtitle: kept(&subtitle),
                    control: button.map_or(Control::Note, Control::Button),
                },
                Row {
                    key: Key::CheckUpdates,
                    title: "Procurar novas versões",
                    subtitle: "Uma vez por dia, no GitHub; o Isle avisa e atualiza com um clique",
                    control: Control::Switch,
                },
            ],
        },
        Group {
            title: "Ajuda",
            rows: vec![Row {
                key: Key::BugReport,
                title: "Copiar um relatório de erro",
                subtitle: if notes.report_copied {
                    "Copiado: cole em uma nova issue em github.com/zickrian/isle/issues"
                } else {
                    "Versões, telas, ajustes, erros recentes; nada pessoal"
                },
                // Copied, the button leads to where it is pasted.
                control: Control::Button(if notes.report_copied {
                    "Abrir o GitHub"
                } else {
                    "Copiar"
                }),
            }],
        },
        Group {
            title: "Ajustes",
            rows: vec![Row {
                key: Key::ResetSettings,
                title: "Redefinir todos os ajustes",
                subtitle: "Volta ao jeito que o Isle veio; seus dados ficam",
                control: Control::Button("Redefinir"),
            }],
        },
    ]
}

/// What the top bar's row says of its shade (prefs.js's `topBarRow`).
fn top_bar_words(level: u8) -> &'static str {
    match level {
        0 => "Vidro transparente",
        100.. => "A ilha se mistura com a barra",
        _ => kept(&format!("{level}% preto")),
    }
}

/// How long before an event its alert comes: GNOME's 0 to 60 minutes (`event-alert-minutes`), as a choice; 0 is
/// only the alert at the start.
pub const EVENT_ALERT_MINUTES: [u32; 8] = [0, 1, 2, 5, 10, 15, 30, 60];
/// Settings → Seconds' choices, in `Seconds`' order (prefs.js's).
const SECONDS: [&str; 3] = ["Como o sistema", "Mostrar", "Ocultar"];

const EVENT_ALERT_NAMES: [&str; 8] = [
    "Só no início",
    "1 minuto",
    "2 minutos",
    "5 minutos",
    "10 minutos",
    "15 minutos",
    "30 minutos",
    "1 hora",
];

/// The choices for the rows of GNOME's spin buttons: the rest before opening (60 to 1000 ms), and how long the
/// closed island waits before hiding (1 to 60 s).
pub const HOVER_DELAYS: [u32; 7] = [60, 120, 200, 300, 500, 750, 1000];
const HOVER_DELAY_NAMES: [&str; 7] = [
    "60 ms", "120 ms", "200 ms", "300 ms", "500 ms", "750 ms", "1 segundo",
];
pub const AUTO_HIDE_DELAYS: [u32; 7] = [1, 2, 3, 5, 10, 30, 60];
const AUTO_HIDE_DELAY_NAMES: [&str; 7] = [
    "1 segundo",
    "2 segundos",
    "3 segundos",
    "5 segundos",
    "10 segundos",
    "30 segundos",
    "1 minuto",
];

/// The pages that can have a shortcut, by their names in Settings (`win/shortcuts.rs`' order), and their titles.
const SHORTCUT_PAGES: [(&str, &str); 9] = [
    ("music", "Música"),
    ("notifications", "Notificações"),
    ("focus", "Timer"),
    ("reminders", "Lembretes"),
    ("shelf", "Prateleira"),
    ("calendar", "Calendário"),
    ("apps", "Apps"),
    ("devices", "Dispositivos"),
    ("usage", "Uso"),
];

/// The choice nearest `value` in `choices`.
fn nearest(choices: &[u32], value: u32) -> usize {
    (0..choices.len())
        .min_by_key(|&i| choices[i].abs_diff(value))
        .unwrap_or(0)
}

/// How a row changes its setting.
#[derive(Debug, Clone, PartialEq)]
pub enum Control {
    Switch,
    /// One of these, by their names.
    Choice(&'static [&'static str]),
    /// On or off, with arrows to move its tab left or right (prefs.js's `pagesGroup`).
    Ordered,
    /// One of these, by their names, each shown as a picture of what it gives (prefs.js's `pickerRow`).
    Picker(&'static [&'static str], Tiles),
    /// 0 to 100, its ends named.
    Slider(&'static str, &'static str),
    /// A button with this word, which does something rather than set something.
    Button(&'static str),
    /// Nothing to press: the row only says something.
    Note,
    /// A question in place of a button (`questions.rs`): the button that does it, with this word, and Cancel.
    Asking(&'static str),
    /// A shortcut, set by pressing it (prefs.js's `shortcutRow`): clicked, the next keys pressed are it; Esc
    /// leaves it as it was, Backspace clears it.
    Recorder,
}

/// What a picker's tiles show: the island in each look, shape or size, or the assistant in each shape or colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tiles {
    Look,
    Shape,
    /// Where the island goes with more than one display, and when auto-hide tucks it away.
    Display,
    AutoHide,
    /// Windows under the island, or below it (the top kept for it).
    Space,
    BotShape,
    BotColor,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub key: Key,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub control: Control,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub title: &'static str,
    pub rows: Vec<Row>,
}

/// What a value of a row is now.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    On(bool),
    /// Which choice, by its place.
    Chosen(usize),
    Level(u8),
    /// A shortcut as Isle writes it ("Ctrl+Alt+M"); empty for none.
    Shortcut(String),
}

/// The groups of `section`, as they are with `settings` (glass's tint only while the island is glass).
pub fn groups(section: Section, settings: &Settings) -> Vec<Group> {
    let mut groups = listed(section, settings);
    // The clipboard's groups after the Pages' shortcuts.
    if section == Section::Pages {
        let at = groups.len().min(2);
        groups.splice(at..at, clipboard(settings));
    }
    groups
}

fn listed(section: Section, settings: &Settings) -> Vec<Group> {
    match section {
        Section::Island => {
            let mut look = vec![Row {
                key: Key::Look,
                title: "Ilha",
                subtitle: "Preto, ou vidro que mostra o que está atrás, desfocado",
                control: Control::Picker(&["Preto", "Vidro"], Tiles::Look),
            }];
            if settings.look == Look::Glass {
                look.push(Row {
                    key: Key::GlassTint,
                    title: "Vidro",
                    subtitle: "Do vidro claro ao vidro fumê escuro",
                    control: Control::Slider("Claro", "Escuro"),
                });
            }
            look.push(Row {
                key: Key::Shape,
                title: "Forma",
                subtitle: "Colada ao topo da tela, ou flutuando solta",
                control: Control::Picker(&["Notch", "Pílula"], Tiles::Shape),
            });
            // Only a floating pill splits (prefs.js's `split.visible = !notch`).
            if settings.shape == Shape::Pill {
                look.push(Row {
                    key: Key::SplitPills,
                    title: "Pílulas divididas",
                    subtitle: "Mostra cada atividade na própria pílula, até três",
                    control: Control::Switch,
                });
            }
            // No Size and no Island height on Windows: the island follows Windows' scale for its display, at
            // most OPEN_SHARE of its width (docs/platforms.md). What came after main's rows follows them.
            look.push(Row {
                key: Key::CaptureButton,
                title: "Botão de captura",
                subtitle: "Um botão na ilha aberta para tirar uma captura de tela",
                control: Control::Switch,
            });
            look.push(Row {
                key: Key::IconOnlyTabs,
                title: "Abas só com ícones",
                subtitle: "As abas mostram só os ícones, para uma ilha limpa e simples",
                control: Control::Switch,
            });
            let mut behaviour = vec![Row {
                key: Key::OpenOnHover,
                title: "Abrir ao passar o mouse",
                subtitle: "Descanse o ponteiro na ilha para abri-la; um clique sempre abre",
                control: Control::Switch,
            }];
            if settings.open_on_hover {
                behaviour.push(Row {
                    key: Key::HoverDelay,
                    title: "Atraso ao passar o mouse",
                    subtitle: "Quanto tempo o ponteiro descansa antes de a ilha abrir",
                    control: Control::Choice(&HOVER_DELAY_NAMES),
                });
            }
            behaviour.push(Row {
                key: Key::HoverTabs,
                title: "Trocar de aba ao passar o mouse",
                subtitle: "Descanse o ponteiro numa aba para ir à página dela",
                control: Control::Switch,
            });
            behaviour.push(Row {
                key: Key::ReserveTop,
                title: "Janelas e a ilha",
                subtitle: "Espaço próprio: as janelas ficam abaixo da ilha, como abaixo de um notch",
                control: Control::Picker(&["Sobre as janelas", "Espaço próprio"], Tiles::Space),
            });
            // Only while there is a strip to shade, right below the choice that keeps it.
            if settings.reserve_top {
                behaviour.push(Row {
                    key: Key::TopBar,
                    title: "Barra superior",
                    subtitle: top_bar_words(settings.top_bar_opacity),
                    control: Control::Slider("Vidro", "Preto"),
                });
            }
            behaviour.push(Row {
                key: Key::AutoHide,
                title: "Ocultar automático",
                subtitle: "Oculta a ilha fechada; aponte para o lugar dela para trazê-la de volta",
                control: Control::Picker(&["Desligado", "Sempre", "Janela no topo"], Tiles::AutoHide),
            });
            // The wait counts wherever the island hides on its own (prefs.js's `hideDelay`).
            if settings.auto_hide != AutoHide::Off {
                behaviour.push(Row {
                    key: Key::AutoHideDelay,
                    title: "Ocultar depois de",
                    subtitle: "Quanto tempo a ilha fechada espera com o ponteiro longe",
                    control: Control::Choice(&AUTO_HIDE_DELAY_NAMES),
                });
                behaviour.push(Row {
                    key: Key::SmallTab,
                    title: "Aba pequena",
                    subtitle: "Deixa uma aba pequena no topo quando a ilha se oculta",
                    control: Control::Switch,
                });
            }
            behaviour.push(Row {
                key: Key::IslandMonitor,
                title: "Tela",
                subtitle: "Com mais de uma tela, onde fica a ilha",
                control: Control::Picker(
                    &["Tela principal", "Tela em uso", "Todas as telas"],
                    Tiles::Display,
                ),
            });
            behaviour.push(Row {
                key: Key::HideInFullscreen,
                title: "Ocultar em tela cheia",
                subtitle: "Sai da frente de jogos, vídeos e de tudo em tela cheia",
                control: Control::Switch,
            });
            if settings.hide_in_fullscreen {
                behaviour.push(Row {
                    key: Key::RevealInFullscreen,
                    title: "Revelar em tela cheia",
                    subtitle: "Empurre o ponteiro contra o topo de um app em tela cheia para mostrar a ilha",
                    control: Control::Switch,
                });
                behaviour.push(Row {
                    key: Key::AlertsOverFullscreen,
                    title: "Alertas sobre apps em tela cheia",
                    subtitle: "Notificações, chamadas e timers aparecem sobre um vídeo ou um jogo",
                    control: Control::Switch,
                });
            }
            // Every clock row together: the format, then the island's clock and its day (prefs.js's order).
            let mut clock = vec![Row {
                key: Key::ClockFormat,
                title: "Formato da hora",
                subtitle: "12 ou 24 horas, onde o Isle mostrar a hora",
                control: Control::Choice(&["Como o Windows", "24-hour", "12-hour"]),
            }];
            clock.push(Row {
                key: Key::ClockSeconds,
                title: "Segundos",
                subtitle: "Se o relógio mostra segundos",
                control: Control::Choice(&SECONDS),
            });
            // As Windows, its own format says whether AM or PM shows.
            if settings.clock_format == ClockFormat::Twelve {
                clock.push(Row {
                    key: Key::ShowAmPm,
                    title: "Mostrar AM/PM",
                    subtitle: "Ao lado de um relógio de 12 horas",
                    control: Control::Switch,
                });
            }
            clock.push(Row {
                key: Key::IslandClock,
                title: "Relógio na ilha",
                subtitle: "Desligado: uma ilha escura lisa; a ilha aberta ainda mostra a hora",
                control: Control::Switch,
            });
            if settings.island_clock {
                clock.push(Row {
                    key: Key::ShowDate,
                    title: "Mostrar a data",
                    subtitle: "O dia ao lado da hora na ilha fechada, como \u{201c}Qui 26\u{201d}",
                    control: Control::Switch,
                });
            }
            clock.push(Row {
                key: Key::SongTitle,
                title: "Título da música na ilha fechada",
                subtitle: "Enquanto toca música, o título e o artista tomam o lugar do relógio",
                control: Control::Switch,
            });
            vec![
                Group {
                    title: "Aparência",
                    rows: look,
                },
                Group {
                    title: "Relógio",
                    rows: clock,
                },
                Group {
                    title: "Comportamento",
                    rows: behaviour,
                },
                Group {
                    title: "Privacidade e início",
                    rows: vec![
                        Row {
                            key: Key::PrivacyIndicators,
                            title: "Indicadores de privacidade",
                            subtitle: "Pontos quando a câmera ou o microfone está em uso",
                            control: Control::Switch,
                        },
                        Row {
                            key: Key::HideFromCapture,
                            title: "Ocultar o Isle das capturas de tela",
                            subtitle: "Fica de fora de capturas, gravações e telas compartilhadas",
                            control: Control::Switch,
                        },
                        Row {
                            key: Key::StartWithWindows,
                            title: "Iniciar com o Windows",
                            subtitle: "O Isle espera na área de notificação, no canto inferior direito",
                            control: Control::Switch,
                        },
                    ],
                },
            ]
        }
        Section::Calendar => {
            // GNOME's Alerts → Calendar and Timer, and Pages → World Clocks; the minutes only while alerts are on.
            let mut alerts = vec![Row {
                key: Key::EventAlerts,
                title: "Eventos do calendário",
                subtitle: "Antes de cada evento com hora, com Entrar para um link do Meet, Zoom ou Teams",
                control: Control::Switch,
            }];
            if settings.event_alerts {
                alerts.push(Row {
                    key: Key::EventAlertMinutes,
                    title: "Minutos antes de um evento",
                    subtitle: "Quando o alerta dele aparece, e de novo quando começa",
                    control: Control::Choice(&EVENT_ALERT_NAMES),
                });
            }
            vec![
                Group {
                    title: "Alertas",
                    rows: alerts,
                },
                Group {
                    title: "Relógios do mundo",
                    rows: vec![Row {
                        key: Key::WorldClocks,
                        title: "Mostrar relógios do mundo",
                        subtitle: "Relógios extras do Windows, sob os eventos do dia; clique para mais",
                        control: Control::Switch,
                    }],
                },
            ]
        }
        // GNOME's Pages: the Apps and Devices pages' own switches with the tabs, and what the Apps page keeps (the
        // clipboard's groups come after the shortcuts: `groups`).
        Section::Pages => vec![
            Group {
                title: "Abas",
                rows: tab_rows(settings, page_rows()),
            },
            // A switch per page that can have a card, greyed while its tab is off (`enabled`; prefs.js's
            // `homeCardsGroup`, its description the first row here).
            Group {
                title: "Home",
                rows: std::iter::once(Row {
                    key: Key::HomeCardsNote,
                    title: "O que a Home mostra",
                    subtitle: "Escolha menos para uma ilha mais limpa",
                    control: Control::Note,
                })
                // Each titled as its Tabs row (its icon too: `win/settings_window.rs`), in Isle's own order.
                .chain(page_rows().into_iter().filter_map(|row| {
                    let name =
                        tab_name(row.key).filter(|name| !["home", "shelf"].contains(name))?;
                    Some(Row {
                        key: Key::HomeCard(name),
                        title: row.title,
                        subtitle: "",
                        control: Control::Switch,
                    })
                }))
                .collect(),
            },
            Group {
                title: "Atalhos",
                rows: SHORTCUT_PAGES
                    .iter()
                    .map(|(name, title)| Row {
                        key: Key::PageShortcut(name),
                        title,
                        subtitle: "Abre a ilha nesta página; pressionado de novo, fecha",
                        control: Control::Recorder,
                    })
                    .collect(),
            },
            Group {
                title: "Apps",
                rows: vec![Row {
                    key: Key::ClearAppUsage,
                    title: "Limpar uso dos apps",
                    subtitle: "Esquece todos os dias registrados até agora",
                    control: Control::Button("Limpar\u{2026}"),
                }],
            },
            // The Timer's group (`_addTimer`): what a focus session does besides counting.
            Group {
                title: "Timer",
                rows: vec![Row {
                    key: Key::FocusDnd,
                    title: "Não incomodar durante o foco",
                    // Windows lets an app switch its Do Not Disturb only with a token from Microsoft (see focus.rs).
                    subtitle: "Os alertas do Isle esperam durante o foco; apps não ligam o do Windows",
                    control: Control::Switch,
                }],
            },
        ],
        Section::Alerts => {
            // Only the AIs found on this computer; none, and the group is not there at all (prefs.js's AI Agents).
            let notes = notes();
            let agents: Vec<Row> = crate::agents::Agent::ALL
                .into_iter()
                .zip(notes.agents_found)
                .zip(notes.agents_refused)
                .filter(|&((_, found), _)| found)
                .map(|((agent, _), refused)| {
                    let (title, subtitle) = agent.row();
                    let subtitle = refused.as_deref().map_or(subtitle, kept);
                    Row {
                        key: match agent {
                            crate::agents::Agent::Claude => Key::AgentClaude,
                            crate::agents::Agent::Codex => Key::AgentCodex,
                        },
                        title,
                        subtitle,
                        control: Control::Switch,
                    }
                })
                .collect();
            let mut calls = vec![Row {
                key: Key::CallActivity,
                title: "Chamadas na ilha",
                subtitle: "A duração da chamada, silenciar e um caminho de volta a ela",
                control: Control::Switch,
            }];
            // Only with calls in the island, as GNOME's row is only sensitive then.
            if settings.call_activity {
                calls.push(Row {
                    key: Key::CallPreview,
                    title: "Prévia ao vivo",
                    subtitle: "Veja você e quem você chama, ao vivo na ilha aberta",
                    control: Control::Switch,
                });
            }
            // GNOME's Alerts → Music: the new song, the lyrics, and NetEase only
            // while they are looked up at all.
            let mut music = vec![Row {
                key: Key::TrackPeek,
                title: "Mostrar a nova música",
                subtitle: "Mostra brevemente a nova música quando a faixa muda",
                control: Control::Switch,
            }];
            music.push(Row {
                key: Key::Lyrics,
                title: "Letras",
                subtitle: "Busca a letra da música que toca no LRCLIB",
                control: Control::Switch,
            });
            if settings.lyrics_online {
                music.push(Row {
                    key: Key::LyricsNetease,
                    title: "Letras também da NetEase",
                    subtitle: "Quando o LRCLIB não tem; envia título e artista a music.163.com",
                    control: Control::Switch,
                });
            }
            music.push(Row {
                key: Key::SeekbarWave,
                title: "A barra de progresso se move com a música",
                subtitle: "A parte tocada pulsa com a música, enquanto o player está aberto",
                control: Control::Switch,
            });
            let mut notifications = vec![Row {
                key: Key::WindowsBanners,
                // GNOME's `gnome-banners`, in its own words.
                title: "Deixar as notificações para os avisos do próprio Windows",
                subtitle: "Sem alertas na ilha; a página Notificações ainda as lista",
                control: Control::Switch,
            }];
            notifications.push(Row {
                key: Key::TallNotifications,
                title: "Página mais alta",
                subtitle: "Mostra até três notificações a mais na metade de cima da tela",
                control: Control::Switch,
            });
            if settings.tall_notifications {
                // GNOME's prefs.js, in its own words.
                notifications.push(Row {
                    key: Key::TallNotificationsFit,
                    title: "Só tão alta quanto o necessário",
                    subtitle: "Cresce só com as notificações que existem; desligado, sempre na altura máxima",
                    control: Control::Switch,
                });
            }
            // Only where Windows shares none with this Isle (not signed): with its identity, Windows' own
            // privacy settings are the switch.
            if TURNED_AWAY.load(std::sync::atomic::Ordering::Relaxed) {
                notifications.insert(
                    0,
                    Row {
                        key: Key::NotificationsDirect,
                        title: "Mostrar notificações dos seus apps",
                        subtitle: "Lidas da lista de notificações do próprio Windows neste PC; nada sai dele",
                        control: Control::Switch,
                    },
                );
            }
            let mut groups = vec![
                Group {
                    title: "Notificações",
                    rows: notifications,
                },
                Group {
                    title: "Música",
                    rows: music,
                },
                // GNOME's Alerts → System, as far as Windows has them.
                Group {
                    title: "Sistema",
                    rows: vec![
                        Row {
                            key: Key::ReplaceOsd,
                            title: "Volume e brilho",
                            // Windows has no way for an app to hide its own volume and brightness flyout.
                            subtitle: "Mostrados também na ilha: os do Windows não podem ser ocultados por apps",
                            control: Control::Switch,
                        },
                        Row {
                            key: Key::AlertNetwork,
                            title: "Rede",
                            subtitle: "Quando a conexão cai",
                            control: Control::Switch,
                        },
                        Row {
                            key: Key::AlertCapsLock,
                            title: "Caps Lock",
                            subtitle: "Quando liga ou desliga",
                            control: Control::Switch,
                        },
                        Row {
                            key: Key::AlertPower,
                            title: "Carregamento e bateria",
                            subtitle: "Ligado na tomada, desligado, cheia e baixa",
                            control: Control::Switch,
                        },
                        Row {
                            key: Key::AlertBluetooth,
                            title: "Bluetooth",
                            subtitle: "Dispositivos conectando, com a bateria deles",
                            control: Control::Switch,
                        },
                        Row {
                            key: Key::AlertBluetoothBattery,
                            title: "Bateria do Bluetooth",
                            subtitle: "Bateria de um dispositivo baixa, em 20, 10 e 5%",
                            control: Control::Switch,
                        },
                    ],
                },
                Group {
                    title: "Chamadas",
                    rows: calls,
                },
                Group {
                    title: "Calendário e Timer",
                    rows: vec![Row {
                        key: Key::Chimes,
                        title: "Sons",
                        subtitle: "Toque quando uma sessão de foco ou pausa termina, e nos lembretes",
                        control: Control::Switch,
                    }],
                },
            ];
            if !agents.is_empty() {
                groups.push(Group {
                    title: "Agentes de IA",
                    rows: agents,
                });
            }
            groups
        }
        Section::Usage => usage_groups(settings, &crate::usage::found_here()),
        Section::Assistant => assistant(settings),
        Section::About => about(settings),
    }
}

/// The Tabs group's rows in Isle's own order (`tab_rows` puts them in the user's): one per page.
fn page_rows() -> Vec<Row> {
    vec![
        Row {
            key: Key::PageTab("home"),
            title: "Home",
            subtitle: "Os cartões que você escolhe em Home abaixo; a ilha abre nela",
            control: Control::Ordered,
        },
        Row {
            key: Key::PageTab("music"),
            title: "Música",
            subtitle: "A música tocando, a letra e os controles",
            control: Control::Ordered,
        },
        Row {
            key: Key::PageTab("notifications"),
            title: "Notificações",
            subtitle: "O que os apps disseram, os mais novos primeiro",
            control: Control::Ordered,
        },
        Row {
            key: Key::PageTab("focus"),
            title: "Timer",
            subtitle: "Sessões de foco e pausas",
            control: Control::Ordered,
        },
        Row {
            key: Key::PageTab("reminders"),
            title: "Lembretes",
            subtitle: "Uma lista de coisas a fazer",
            control: Control::Ordered,
        },
        Row {
            key: Key::PageTab("shelf"),
            title: "Prateleira",
            subtitle: "Histórico, bandeja de arquivos e compartilhamento com o celular",
            control: Control::Ordered,
        },
        Row {
            key: Key::PageTab("calendar"),
            title: "Calendário",
            subtitle: "O mês, os eventos do dia e os relógios do mundo",
            control: Control::Ordered,
        },
        Row {
            key: Key::AppUsage,
            title: "Apps",
            subtitle: "Tempo gasto em cada app, guardado neste computador por 30 dias",
            control: Control::Ordered,
        },
        Row {
            key: Key::DevicesPage,
            title: "Dispositivos",
            subtitle: "Dispositivos Bluetooth e controles conectados, com a bateria",
            control: Control::Ordered,
        },
        Row {
            key: Key::UsageEnabled,
            title: "Uso de IA",
            subtitle: "Limites dos seus planos de IA e avisos perto do fim",
            control: Control::Ordered,
        },
    ]
}

/// The tabs' rows in the order the tabs go (the top one leftmost), then, once the order is not Isle's own, a way
/// back to it (prefs.js's `pagesGroup`).
fn tab_rows(settings: &Settings, rows: Vec<Row>) -> Vec<Row> {
    let mut ordered: Vec<Row> = crate::settings::page_order(&settings.page_order)
        .into_iter()
        .filter_map(|name| {
            rows.iter()
                .find(|row| tab_name(row.key) == Some(name))
                .cloned()
        })
        .collect();
    if !settings.page_order.is_empty() {
        ordered.push(Row {
            key: Key::ResetPageOrder,
            title: "Redefinir a ordem",
            subtitle: "Volta as abas à ordem original do Isle",
            control: Control::Button("Redefinir"),
        });
    }
    ordered
}

/// Whether `key`'s row can be changed with `settings`: a Home card's only while its page has a tab (prefs.js's
/// `row.sensitive`); every other row always.
pub fn enabled(key: Key, settings: &Settings) -> bool {
    match key {
        Key::HomeCard("apps") => settings.app_usage,
        Key::HomeCard("devices") => settings.devices_page,
        Key::HomeCard("usage") => settings.usage_enabled,
        Key::HomeCard(name) => !settings.hidden_pages.iter().any(|page| page == name),
        _ => true,
    }
}

/// The row that turns `name`'s tab on or off, the other way round from `tab_name`.
pub fn tab_key(name: &'static str) -> Key {
    match name {
        "apps" => Key::AppUsage,
        "devices" => Key::DevicesPage,
        "usage" => Key::UsageEnabled,
        name => Key::PageTab(name),
    }
}

/// The page whose tab `key`'s row turns on or off, by its name in `page-order`.
pub fn tab_name(key: Key) -> Option<&'static str> {
    match key {
        Key::PageTab(name) => Some(name),
        Key::AppUsage => Some("apps"),
        Key::DevicesPage => Some("devices"),
        Key::UsageEnabled => Some("usage"),
        _ => None,
    }
}

/// `settings` with `key`'s tab moved one place left (`step` -1) or right (1).
pub fn move_tab(settings: &Settings, key: Key, step: i32) -> Settings {
    let mut next = settings.clone();
    if let Some(name) = tab_name(key) {
        next.page_order = crate::settings::move_page(&settings.page_order, name, step);
    }
    next
}

/// Whether `key`'s tab can move `step` (-1 left, 1 right): not past either end.
pub fn tab_can_move(settings: &Settings, key: Key, step: i32) -> bool {
    let order = crate::settings::page_order(&settings.page_order);
    tab_name(key)
        .and_then(|name| order.iter().position(|n| *n == name))
        .is_some_and(|at| {
            let to = at as i32 + step;
            to >= 0 && (to as usize) < order.len()
        })
}

/// The plans Settings lists (prefs.js's `usageProviders`): those `found` on this computer, and Antigravity while its
/// switch is on, which only the user turns on, so a plan they chose never seems to switch itself off.
fn usage_listed(settings: &Settings, found: &[&str]) -> Vec<&'static str> {
    let mut listed: Vec<&'static str> = Plan::ALL
        .iter()
        .map(|plan| plan.id())
        .filter(|id| found.contains(id))
        .collect();
    if settings.usage_agy && !listed.contains(&"agy") {
        listed.push("agy");
    }
    listed
}

/// The AI Usage section (prefs.js's `_usagePage`), the plans `found` signed in on this computer listed (and one turned
/// on but not found now, saying so): the switch, then while it is on each plan, how they show, their order.
fn usage_groups(settings: &Settings, found: &[&str]) -> Vec<Group> {
    let listed = usage_listed(settings, found);
    let mut show = vec![Row {
        key: Key::UsageEnabled,
        title: "Mostrar o uso de IA",
        subtitle: if listed.is_empty() {
            "Entre no Claude Code, no Codex ou no Antigravity para ver o seu plano"
        } else {
            "A página Uso e os avisos dela"
        },
        control: Control::Switch,
    }];
    if !settings.usage_enabled || listed.is_empty() {
        return vec![Group {
            title: "Mostrar",
            rows: show,
        }];
    }
    let plans: Vec<Plan> = listed.iter().filter_map(|id| Plan::of(id)).collect();
    show.extend(plans.iter().map(|&plan| Row {
        key: Key::UsagePlan(plan),
        title: plan.title(),
        subtitle: if found.contains(&plan.id()) {
            plan.subtitle()
        } else {
            "Não instalado agora: instale o Antigravity (agy) e os limites dele voltam a aparecer"
        },
        control: Control::Switch,
    }));
    let mut groups = vec![
        Group {
            title: "Mostrar",
            rows: show,
        },
        Group {
            title: "Disposição",
            rows: vec![Row {
                key: Key::UsageLayout,
                title: "Vários planos",
                subtitle: "Como a página Uso mostra mais de um plano",
                control: Control::Choice(&["Um por vez", "Todos, em linhas", "Todos, lado a lado"]),
            }],
        },
    ];
    // With one plan there is nothing to put in order; the plans listed in the order the page shows them.
    if plans.len() > 1 {
        LISTED_PLANS.set(plans.iter().map(|plan| plan.id()).collect());
        let order = crate::usage::provider_order(&settings.usage_order);
        let rows = order
            .iter()
            .filter_map(|id| Plan::of(id).filter(|plan| plans.contains(plan)))
            .map(|plan| Row {
                key: Key::UsageOrder(plan),
                title: plan.title(),
                subtitle: "O lugar dele na página Uso",
                control: Control::Choice(&PLACES[..plans.len()]),
            })
            .collect();
        groups.push(Group {
            title: "Ordem",
            rows,
        });
    }
    groups.push(Group {
        title: "Avisos",
        rows: vec![
            Row {
                key: Key::UsageWarn,
                title: "Avisar em",
                subtitle: "Um alerta quando um plano usou tanto do limite",
                control: Control::Choice(&PERCENTS[..50]),
            },
            Row {
                key: Key::UsageCritical,
                title: "Avisar de novo em",
                subtitle: "Um segundo alerta, mais perto do limite",
                control: Control::Choice(&PERCENTS),
            },
        ],
    });
    groups
}

thread_local! {
    /// The plans the Usage order's rows were last drawn with: a place picked from a row's menu is among those
    /// (`choose`), whoever has signed in or out while it was open.
    static LISTED_PLANS: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Where `plan` is among the plans found, in the page's order.
fn usage_place(settings: &Settings, plan: Plan) -> usize {
    let found = usage_listed(settings, &crate::usage::found_here());
    crate::usage::provider_order(&settings.usage_order)
        .into_iter()
        .filter(|id| found.contains(id))
        .position(|id| id == plan.id())
        .unwrap_or(0)
}

/// `key`'s value with `settings` (and whether Isle starts with Windows, which Windows keeps).
pub fn value(key: Key, settings: &Settings, starts_with_windows: bool) -> Value {
    match key {
        Key::Look => Value::Chosen(usize::from(settings.look == Look::Glass)),
        Key::GlassTint => Value::Level(settings.glass_tint.min(100)),
        Key::Shape => Value::Chosen(usize::from(settings.shape == Shape::Pill)),
        Key::SplitPills => Value::On(settings.split_pills),
        Key::CaptureButton => Value::On(settings.capture_button),
        Key::IconOnlyTabs => Value::On(settings.icon_only_tabs),
        Key::ClockFormat => Value::Chosen(match settings.clock_format {
            ClockFormat::Windows => 0,
            ClockFormat::TwentyFour => 1,
            ClockFormat::Twelve => 2,
        }),
        Key::ClockSeconds => Value::Chosen(match settings.clock_seconds {
            Seconds::System => 0,
            Seconds::Show => 1,
            Seconds::Hide => 2,
        }),
        Key::ShowAmPm => Value::On(settings.show_am_pm),
        Key::IslandClock => Value::On(settings.island_clock),
        Key::ReserveTop => Value::Chosen(usize::from(settings.reserve_top)),
        Key::TopBar => Value::Level(settings.top_bar_opacity),
        Key::ShowDate => Value::On(settings.show_date),
        Key::OpenOnHover => Value::On(settings.open_on_hover),
        Key::SongTitle => Value::On(settings.song_title),
        Key::HoverDelay => Value::Chosen(nearest(&HOVER_DELAYS, settings.hover_delay_ms)),
        Key::HoverTabs => Value::On(settings.hover_tabs),
        Key::AutoHide => Value::Chosen(match settings.auto_hide {
            AutoHide::Off => 0,
            AutoHide::Always => 1,
            AutoHide::Windows => 2,
        }),
        Key::AutoHideDelay => Value::Chosen(nearest(&AUTO_HIDE_DELAYS, settings.auto_hide_delay_s)),
        Key::SmallTab => Value::On(settings.small_tab),
        Key::TallNotifications => Value::On(settings.tall_notifications),
        Key::TallNotificationsFit => Value::On(settings.tall_notifications_fit),
        Key::HomeCard(name) => Value::On(settings.home_cards.iter().any(|page| page == name)),
        Key::IslandMonitor => Value::Chosen(match settings.island_monitor {
            Monitor::Primary => 0,
            Monitor::Active => 1,
            Monitor::All => 2,
        }),
        Key::AlertsOverFullscreen => Value::On(settings.alerts_over_fullscreen),
        Key::RevealInFullscreen => Value::On(settings.reveal_in_fullscreen),
        Key::TrackPeek => Value::On(settings.new_song_alert),
        Key::PageShortcut(page) => {
            Value::Shortcut(settings.shortcuts.get(page).cloned().unwrap_or_default())
        }
        Key::HideInFullscreen => Value::On(settings.hide_in_fullscreen),
        Key::StartWithWindows => Value::On(starts_with_windows),
        Key::CheckUpdates => Value::On(settings.check_updates),
        Key::EventAlerts => Value::On(settings.event_alerts),
        // A number set by hand shows as the nearest choice.
        Key::EventAlertMinutes => Value::Chosen(
            (0..EVENT_ALERT_MINUTES.len())
                .min_by_key(|&i| EVENT_ALERT_MINUTES[i].abs_diff(settings.event_alert_minutes))
                .unwrap_or(2),
        ),
        Key::WorldClocks => Value::On(settings.world_clocks),
        Key::PrivacyIndicators => Value::On(settings.privacy_indicators),
        Key::AppUsage => Value::On(settings.app_usage),
        Key::DevicesPage => Value::On(settings.devices_page),
        // A button holds nothing, nor does a row that only says something.
        Key::ClearAppUsage
        | Key::ResetPageOrder
        | Key::ResetSettings
        | Key::ClearClipboard
        | Key::IgnoredApp(_)
        | Key::AddIgnoredApp
        | Key::ClearChat
        | Key::AboutAi(_)
        | Key::HomeCardsNote
        | Key::Update
        | Key::BugReport => Value::On(false),
        Key::AlertPower => Value::On(settings.alert_power),
        Key::AlertBluetooth => Value::On(settings.alert_bluetooth),
        Key::AlertBluetoothBattery => Value::On(settings.alert_bluetooth_battery),
        Key::ReplaceOsd => Value::On(settings.replace_osd),
        Key::AlertNetwork => Value::On(settings.alert_network),
        Key::AlertCapsLock => Value::On(settings.alert_caps_lock),
        Key::SeekbarWave => Value::On(settings.seekbar_wave),
        Key::Chimes => Value::On(settings.chimes),
        Key::FocusDnd => Value::On(settings.focus_dnd),
        Key::Lyrics => Value::On(settings.lyrics_online),
        Key::LyricsNetease => Value::On(settings.lyrics_netease),
        Key::UsageEnabled => Value::On(settings.usage_enabled),
        Key::UsagePlan(plan) => Value::On(match plan {
            Plan::Claude => settings.usage_claude,
            Plan::Codex => settings.usage_codex,
            Plan::Agy => settings.usage_agy,
        }),
        Key::UsageOrder(plan) => Value::Chosen(usage_place(settings, plan)),
        Key::UsageLayout => Value::Chosen(match settings.usage_layout {
            UsageLayout::Single => 0,
            UsageLayout::Rows => 1,
            UsageLayout::Columns => 2,
        }),
        Key::UsageWarn => Value::Chosen(usize::from(settings.usage_warn.saturating_sub(50))),
        Key::UsageCritical => {
            Value::Chosen(usize::from(settings.usage_critical.saturating_sub(50)))
        }
        Key::WindowsBanners => Value::On(settings.windows_banners),
        Key::NotificationsDirect => Value::On(settings.notifications_direct),
        Key::HideFromCapture => Value::On(settings.hide_from_capture),
        Key::CallActivity => Value::On(settings.call_activity),
        Key::CallPreview => Value::On(settings.call_preview),
        Key::PageTab(name) => Value::On(!settings.hidden_pages.iter().any(|page| page == name)),
        Key::ClipboardHistory => Value::On(settings.clipboard_history),
        Key::AgentClaude => Value::On(settings.agent_alerts_claude),
        Key::AgentCodex => Value::On(settings.agent_alerts_codex),
        // Off while no AI is found, whatever is kept: on by itself once one is installed.
        Key::VoiceAssistant => Value::On(settings.voice_assistant && !installed_ids().is_empty()),
        Key::VoiceShortcut => Value::Shortcut(settings.voice_shortcut.clone()),
        Key::VoiceProvider => Value::Chosen(place(
            &offered_providers(&installed_ids(), &settings.voice_provider),
            &settings.voice_provider,
        )),
        Key::VoiceModel => {
            let (provider, row) = model_row(settings);
            Value::Chosen(row.place(provider, settings.model_for(provider.id())))
        }
        Key::KeepChat => Value::Chosen(place(&KEEP, &settings.voice_keep_chat)),
        Key::UseSelection => Value::On(settings.voice_use_selection),
        Key::ReadNotifications => Value::On(settings.voice_read_notifications),
        Key::BotShape => Value::Chosen(
            crate::bot::shapes()
                .iter()
                .position(|s| s.id == settings.bot_shape)
                .unwrap_or(0),
        ),
        Key::BotColor => Value::Chosen(
            color_ids()
                .position(|id| id == settings.bot_color)
                .unwrap_or(if crate::bot::hex(&settings.bot_color).is_some() {
                    COLOR_NAMES.len() - 1
                } else {
                    1
                }),
        ),
        Key::BotGlow => Value::Chosen(match settings.bot_glow.as_str() {
            "classic" => 1,
            glow if crate::bot::hex(glow).is_some() => 2,
            _ => 0,
        }),
    }
}

/// `settings` with `key` set to `value` (a value of the wrong kind leaves it as it is). Starting with Windows is
/// not in `settings`: its caller asks Windows.
pub fn set(settings: &Settings, key: Key, value: Value) -> Settings {
    let mut next = settings.clone();
    match (key, value) {
        (Key::ResetPageOrder, _) => next.page_order = Vec::new(),
        // Its Remove button: off the list (a place past its end is no row).
        (Key::IgnoredApp(place), _) => {
            if place < next.clipboard_ignored_apps.len() {
                next.clipboard_ignored_apps.remove(place);
            }
        }
        (Key::Look, Value::Chosen(i)) => next.look = if i == 1 { Look::Glass } else { Look::Black },
        (Key::GlassTint, Value::Level(level)) => next.glass_tint = level.min(100),
        (Key::CaptureButton, Value::On(on)) => next.capture_button = on,
        (Key::IconOnlyTabs, Value::On(on)) => next.icon_only_tabs = on,
        (Key::Shape, Value::Chosen(i)) => {
            next.shape = if i == 1 { Shape::Pill } else { Shape::Notch }
        }
        (Key::SplitPills, Value::On(on)) => next.split_pills = on,
        (Key::ClockFormat, Value::Chosen(i)) => {
            next.clock_format = [
                ClockFormat::Windows,
                ClockFormat::TwentyFour,
                ClockFormat::Twelve,
            ][i.min(2)];
        }
        (Key::ClockSeconds, Value::Chosen(i)) => {
            next.clock_seconds = [Seconds::System, Seconds::Show, Seconds::Hide][i.min(2)];
        }
        (Key::ShowAmPm, Value::On(on)) => next.show_am_pm = on,
        (Key::IslandClock, Value::On(on)) => next.island_clock = on,
        (Key::ReserveTop, Value::Chosen(i)) => next.reserve_top = i == 1,
        (Key::TopBar, Value::Level(level)) => {
            next.top_bar_opacity = crate::settings::top_bar(level)
        }
        (Key::ShowDate, Value::On(on)) => next.show_date = on,
        (Key::OpenOnHover, Value::On(on)) => next.open_on_hover = on,
        (Key::SongTitle, Value::On(on)) => next.song_title = on,
        (Key::HoverDelay, Value::Chosen(i)) => {
            next.hover_delay_ms = HOVER_DELAYS[i.min(HOVER_DELAYS.len() - 1)]
        }
        (Key::HoverTabs, Value::On(on)) => next.hover_tabs = on,
        (Key::AutoHide, Value::Chosen(i)) => {
            next.auto_hide = [AutoHide::Off, AutoHide::Always, AutoHide::Windows][i.min(2)]
        }
        (Key::AutoHideDelay, Value::Chosen(i)) => {
            next.auto_hide_delay_s = AUTO_HIDE_DELAYS[i.min(AUTO_HIDE_DELAYS.len() - 1)]
        }
        (Key::IslandMonitor, Value::Chosen(i)) => {
            next.island_monitor = match i {
                1 => Monitor::Active,
                2 => Monitor::All,
                _ => Monitor::Primary,
            }
        }
        (Key::AlertsOverFullscreen, Value::On(on)) => next.alerts_over_fullscreen = on,
        (Key::RevealInFullscreen, Value::On(on)) => next.reveal_in_fullscreen = on,
        (Key::TrackPeek, Value::On(on)) => next.new_song_alert = on,
        (Key::PageShortcut(page), Value::Shortcut(text)) => {
            if text.is_empty() {
                next.shortcuts.remove(page);
            } else {
                next.shortcuts.insert(page.to_owned(), text);
            }
        }
        (Key::HideInFullscreen, Value::On(on)) => next.hide_in_fullscreen = on,
        (Key::CheckUpdates, Value::On(on)) => next.check_updates = on,
        (Key::EventAlerts, Value::On(on)) => next.event_alerts = on,
        (Key::EventAlertMinutes, Value::Chosen(i)) => {
            next.event_alert_minutes = EVENT_ALERT_MINUTES[i.min(EVENT_ALERT_MINUTES.len() - 1)];
        }
        (Key::WorldClocks, Value::On(on)) => next.world_clocks = on,
        (Key::PrivacyIndicators, Value::On(on)) => next.privacy_indicators = on,
        (Key::AppUsage, Value::On(on)) => next.app_usage = on,
        (Key::DevicesPage, Value::On(on)) => next.devices_page = on,
        (Key::AlertPower, Value::On(on)) => next.alert_power = on,
        (Key::AlertBluetooth, Value::On(on)) => next.alert_bluetooth = on,
        (Key::AlertBluetoothBattery, Value::On(on)) => next.alert_bluetooth_battery = on,
        (Key::ReplaceOsd, Value::On(on)) => next.replace_osd = on,
        (Key::AlertNetwork, Value::On(on)) => next.alert_network = on,
        (Key::AlertCapsLock, Value::On(on)) => next.alert_caps_lock = on,
        (Key::SeekbarWave, Value::On(on)) => next.seekbar_wave = on,
        (Key::Chimes, Value::On(on)) => next.chimes = on,
        (Key::FocusDnd, Value::On(on)) => next.focus_dnd = on,
        (Key::Lyrics, Value::On(on)) => next.lyrics_online = on,
        (Key::LyricsNetease, Value::On(on)) => next.lyrics_netease = on,
        (Key::UsageEnabled, Value::On(on)) => next.usage_enabled = on,
        (Key::UsagePlan(plan), Value::On(on)) => match plan {
            Plan::Claude => next.usage_claude = on,
            Plan::Codex => next.usage_codex = on,
            Plan::Agy => next.usage_agy = on,
        },
        (Key::UsageOrder(plan), Value::Chosen(i)) => {
            next.usage_order = crate::usage::moved(
                &settings.usage_order,
                &usage_listed(settings, &crate::usage::found_here()),
                plan.id(),
                i,
            );
        }
        (Key::UsageLayout, Value::Chosen(i)) => {
            next.usage_layout =
                [UsageLayout::Single, UsageLayout::Rows, UsageLayout::Columns][i.min(2)];
        }
        // The second warning never comes before the first (prefs.js keeps them so).
        (Key::UsageWarn, Value::Chosen(i)) => {
            next.usage_warn = (50 + i.min(49)) as u8;
            next.usage_critical = next.usage_critical.max(next.usage_warn);
        }
        (Key::UsageCritical, Value::Chosen(i)) => {
            next.usage_critical = (50 + i.min(50)) as u8;
            next.usage_warn = next.usage_warn.min(next.usage_critical);
        }
        (Key::WindowsBanners, Value::On(on)) => next.windows_banners = on,
        (Key::TallNotifications, Value::On(on)) => next.tall_notifications = on,
        (Key::TallNotificationsFit, Value::On(on)) => next.tall_notifications_fit = on,
        (Key::SmallTab, Value::On(on)) => next.small_tab = on,
        (Key::HomeCard(name), Value::On(on)) => {
            next.home_cards.retain(|page| page != name);
            if on {
                next.home_cards.push(name.into());
            }
        }
        (Key::NotificationsDirect, Value::On(on)) => next.notifications_direct = on,
        (Key::HideFromCapture, Value::On(on)) => next.hide_from_capture = on,
        (Key::CallActivity, Value::On(on)) => next.call_activity = on,
        (Key::CallPreview, Value::On(on)) => next.call_preview = on,
        (Key::ClipboardHistory, Value::On(on)) => next.clipboard_history = on,
        (Key::AgentClaude, Value::On(on)) => next.agent_alerts_claude = on,
        (Key::AgentCodex, Value::On(on)) => next.agent_alerts_codex = on,
        // With no AI found it stays off, and what is kept stays as it was.
        (Key::VoiceAssistant, Value::On(on)) => {
            if !installed_ids().is_empty() {
                next.voice_assistant = on;
            }
        }
        (Key::VoiceShortcut, Value::Shortcut(text)) => next.voice_shortcut = text,
        (Key::VoiceProvider, Value::Chosen(i)) => {
            let offered = offered_providers(&installed_ids(), &settings.voice_provider);
            next.voice_provider = offered[i.min(offered.len() - 1)].0.into()
        }
        (Key::VoiceModel, Value::Chosen(i)) => {
            let (provider, row) = model_row(settings);
            if let Some(id) = row.ids.get(i).cloned() {
                set_model(&mut next, provider, id);
            }
        }
        (Key::KeepChat, Value::Chosen(i)) => {
            next.voice_keep_chat = KEEP[i.min(KEEP.len() - 1)].0.into()
        }
        (Key::UseSelection, Value::On(on)) => next.voice_use_selection = on,
        (Key::ReadNotifications, Value::On(on)) => next.voice_read_notifications = on,
        (Key::BotShape, Value::Chosen(i)) => {
            if let Some(shape) = crate::bot::shapes().get(i) {
                next.bot_shape = shape.id.clone();
            }
        }
        (Key::BotColor, Value::Chosen(i)) => {
            // "Sua própria cor" keeps the one already set: it is asked for (`asks_colour`).
            if let Some(id) = color_ids().nth(i) {
                next.bot_color = id.into();
            }
        }
        // "Sua própria cor" keeps the colour already set: it is asked for (`asks_colour`).
        (Key::BotGlow, Value::Chosen(i)) if i < 2 => next.bot_glow = ["match", "classic"][i].into(),
        (Key::PageTab(name), Value::On(on)) => {
            next.hidden_pages.retain(|page| page != name);
            if !on {
                next.hidden_pages.push(name.into());
            }
        }
        _ => {}
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pick_from_a_menu_is_what_the_menu_showed() {
        let settings = Settings::default();
        // The AIs as the menu listed them, whatever is installed now.
        let names: &'static [&'static str] = &["Automático", "Claude Code", "Antigravity"];
        let next = choose(&settings, Key::VoiceProvider, names, 2);
        assert_eq!(next.voice_provider, "agy");
        assert_eq!(
            choose(&next, Key::VoiceProvider, names, 0).voice_provider,
            "auto"
        );
        // A place among the plans the Usage page's rows listed, whatever is signed in now.
        let _ = usage_groups(
            &Settings {
                usage_enabled: true,
                ..settings.clone()
            },
            &["claude", "agy"],
        );
        let next = choose(&settings, Key::UsageOrder(Plan::Agy), &PLACES[..2], 0);
        let order = crate::usage::provider_order(&next.usage_order);
        let place = |id| order.iter().position(|o| *o == id);
        assert!(place("agy") < place("claude"), "{order:?}");
    }

    #[test]
    fn the_look_and_notifications_switches_map_to_their_settings() {
        let settings = Settings::default();
        assert_eq!(
            value(Key::TallNotificationsFit, &settings, false),
            Value::On(true)
        );
        let off = set(&settings, Key::TallNotificationsFit, Value::On(false));
        assert!(!off.tall_notifications_fit);
        // The fit's row only with Taller page on, after it in the same group.
        let titles = |settings: &Settings| {
            groups(Section::Alerts, settings)
                .iter()
                .filter(|g| g.title == "Notificações")
                .flat_map(|g| g.rows.iter().map(|r| (r.title, r.key)))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            titles(&settings),
            [
                (
                    "Deixar as notificações para os avisos do próprio Windows",
                    Key::WindowsBanners
                ),
                ("Página mais alta", Key::TallNotifications),
                ("Só tão alta quanto o necessário", Key::TallNotificationsFit),
            ]
        );
        let off = set(&settings, Key::TallNotifications, Value::On(false));
        assert_eq!(
            titles(&off),
            [
                (
                    "Deixar as notificações para os avisos do próprio Windows",
                    Key::WindowsBanners
                ),
                ("Página mais alta", Key::TallNotifications),
            ]
        );
        // The Look group as 1.8.3 had it (the island, the glass, the shape), then what came since: the capture
        // button. No Size.
        let island = groups(Section::Island, &settings);
        let look = island.iter().find(|g| g.title == "Aparência").unwrap();
        let keys: Vec<_> = look.rows.iter().map(|r| r.key).collect();
        assert_eq!(
            keys,
            [Key::Look, Key::Shape, Key::CaptureButton, Key::IconOnlyTabs]
        );
        let row = &look.rows[keys.len() - 1];
        assert_eq!(
            (row.title, row.subtitle),
            (
                "Abas só com ícones",
                "As abas mostram só os ícones, para uma ilha limpa e simples"
            )
        );
        assert_eq!(value(Key::IconOnlyTabs, &settings, false), Value::On(false));
        assert!(set(&settings, Key::IconOnlyTabs, Value::On(true)).icon_only_tabs);
        let at = |key| keys.iter().position(|k| *k == key).unwrap();
        let row = &look.rows[at(Key::CaptureButton)];
        assert_eq!(row.title, "Botão de captura");
        assert_eq!(
            value(Key::CaptureButton, &settings, false),
            Value::On(false)
        );
        assert!(set(&settings, Key::CaptureButton, Value::On(true)).capture_button);
        // Split pills: a row of its own only with the pill shape, right after Shape.
        let pill = set(&settings, Key::Shape, Value::Chosen(1));
        assert_eq!(value(Key::SplitPills, &settings, false), Value::On(false));
        let on = set(&settings, Key::SplitPills, Value::On(true));
        assert!(on.split_pills);
        let island = groups(Section::Island, &pill);
        let keys: Vec<_> = island
            .iter()
            .find(|g| g.title == "Aparência")
            .unwrap()
            .rows
            .iter()
            .map(|r| (r.key, r.title))
            .collect();
        let at = |key| keys.iter().position(|(k, _)| *k == key);
        assert_eq!(
            keys[at(Key::SplitPills).unwrap()],
            (Key::SplitPills, "Pílulas divididas")
        );
        assert_eq!(at(Key::SplitPills), at(Key::Shape).map(|i| i + 1));
        let island = groups(Section::Island, &settings);
        assert!(
            !island
                .iter()
                .find(|g| g.title == "Aparência")
                .unwrap()
                .rows
                .iter()
                .any(|r| r.key == Key::SplitPills),
            "a notch has no Split pills row"
        );
    }

    #[test]
    fn only_the_ais_installed_are_offered() {
        let ids = |installed: &[&str], picked: &str| -> Vec<&'static str> {
            offered_providers(installed, picked)
                .iter()
                .map(|(id, _)| *id)
                .collect()
        };
        // None installed: Automatic alone, and the row says so.
        assert_eq!(ids(&[], "auto"), ["auto"]);
        assert_eq!(
            provider_names(&offered_providers(&[], "auto"), None),
            ["Nenhum instalado"]
        );
        // Those installed, in Settings' own order whatever order they were found in; Automatic names its AI.
        assert_eq!(ids(&["agy", "claude"], "auto"), ["auto", "claude", "agy"]);
        assert_eq!(
            provider_names(
                &offered_providers(&["agy", "claude"], "auto"),
                Some("claude")
            ),
            ["Automático (Claude Code)", "Claude Code", "Antigravity"]
        );
        assert_eq!(
            provider_names(&offered_providers(&["agy"], "auto"), Some("agy")),
            ["Automático (Antigravity)", "Antigravity"]
        );
        // One picked and since removed is still shown, so the row says what is set.
        assert_eq!(ids(&["claude"], "codex"), ["auto", "claude", "codex"]);
        // The same list is one list, however often it is asked for.
        let once = provider_names(&offered_providers(&["codex"], "auto"), Some("codex"));
        assert!(std::ptr::eq(
            once,
            provider_names(&offered_providers(&["codex"], "auto"), Some("codex"))
        ));
        // The model row is the AI's that will answer.
        let mut settings = Settings::default();
        assert_eq!(model_provider(&settings, None), "claude");
        assert_eq!(model_provider(&settings, Some("codex")), "codex");
        settings.voice_provider = "agy".into();
        assert_eq!(model_provider(&settings, Some("codex")), "agy");
        // An older Isle's pick of an AI Isle on Windows doesn't ask: Automatic, its model row Automatic's.
        let older = Settings::parse(r#"{"voice_provider": "grok"}"#);
        let offered = offered_providers(&["codex"], &older.voice_provider);
        assert_eq!(place(&offered, &older.voice_provider), 0);
        assert_eq!(model_provider(&older, Some("codex")), "codex");
    }

    #[test]
    fn a_model_picked_is_the_one_its_menu_showed() {
        // A row drawn while Codex's list said this; its list has changed since (here: no list at all).
        let names = kept_names(&[
            "Codex\u{2019}s default".to_owned(),
            "Gpt-6-astra \u{b7} not on your plan (drawn)".to_owned(),
        ]);
        DRAWN.lock().unwrap().push((
            names,
            Provider::Codex,
            vec![String::new(), "gpt-6-astra".to_owned()],
        ));
        let settings = Settings::default();
        let picked = choose(&settings, Key::VoiceModel, names, 1);
        assert_eq!(picked.voice_codex_model, "gpt-6-astra");
        assert_eq!(picked.voice_claude_model, settings.voice_claude_model);
    }

    #[test]
    fn every_row_reads_back_what_it_sets() {
        let mut settings = Settings {
            look: Look::Glass,
            reserve_top: true,
            ..Settings::default()
        };
        for section in SECTIONS {
            for group in groups(section, &settings) {
                for row in group.rows {
                    let values: Vec<Value> = match row.control {
                        Control::Switch | Control::Ordered => {
                            vec![Value::On(true), Value::On(false)]
                        }
                        Control::Choice(names) | Control::Picker(names, _) => {
                            (0..names.len()).map(Value::Chosen).collect()
                        }
                        Control::Slider(..) => {
                            vec![Value::Level(0), Value::Level(55), Value::Level(100)]
                        }
                        Control::Button(_) | Control::Note | Control::Asking(_) => vec![],
                        Control::Recorder => vec![
                            Value::Shortcut("Win+Ctrl+F7".into()),
                            Value::Shortcut(String::new()),
                        ],
                    };
                    for v in values {
                        // Its choices follow the AI picked a row before (tested on its own).
                        if row.key == Key::StartWithWindows || row.key == Key::VoiceModel {
                            continue;
                        }
                        // A colour of one's own is asked for, not set (tested on its own).
                        if matches!(v, Value::Chosen(i) if asks_colour(row.key, i)) {
                            continue;
                        }
                        settings = set(&settings, row.key, v.clone());
                        // The assistant's switch stays off on a computer with no AI to ask.
                        let wanted = match (row.key, &v) {
                            (Key::VoiceAssistant, Value::On(_)) if installed_ids().is_empty() => {
                                Value::On(false)
                            }
                            _ => v,
                        };
                        assert_eq!(value(row.key, &settings, false), wanted, "{:?}", row.key);
                    }
                }
            }
        }
    }

    #[test]
    fn home_has_a_group_of_its_own_a_switch_per_card_greyed_without_its_tab() {
        let settings = Settings::default();
        let pages = groups(Section::Pages, &settings);
        let titles: Vec<_> = pages.iter().map(|group| group.title).collect();
        // Right after Tabs; no flat "Home cards" any more.
        assert_eq!(titles[..2], ["Abas", "Home"]);
        assert!(!titles.contains(&"Home cards"));
        let home = &pages[1].rows;
        // Its words first, then a switch per page that can have a card, in the tabs' order: no Shelf, no Call.
        assert_eq!(
            (home[0].title, home[0].subtitle, &home[0].control),
            (
                "O que a Home mostra",
                "Escolha menos para uma ilha mais limpa",
                &Control::Note
            )
        );
        assert_eq!(
            home[1..].iter().map(|row| row.key).collect::<Vec<_>>(),
            [
                Key::HomeCard("music"),
                Key::HomeCard("notifications"),
                Key::HomeCard("focus"),
                Key::HomeCard("reminders"),
                Key::HomeCard("calendar"),
                Key::HomeCard("apps"),
                Key::HomeCard("devices"),
                Key::HomeCard("usage"),
            ]
        );
        assert!(home[1..].iter().all(|row| row.control == Control::Switch));
        // Home's own four on until said; a switch adds or takes its card, in the tabs' order whatever the order.
        let on = |s: &Settings, name| value(Key::HomeCard(name), s, false) == Value::On(true);
        assert!(on(&settings, "reminders") && on(&settings, "focus") && !on(&settings, "music"));
        let more = set(&settings, Key::HomeCard("usage"), Value::On(true));
        assert!(on(&more, "usage"));
        let fewer = set(&more, Key::HomeCard("reminders"), Value::On(false));
        assert_eq!(
            fewer.home_cards,
            ["notifications", "focus", "calendar", "usage"]
        );
        // Greyed while its page has no tab: by `hidden-pages`, or the Apps, Devices and Usage pages' own switches.
        assert!(enabled(Key::HomeCard("reminders"), &settings));
        let hidden = set(&settings, Key::PageTab("reminders"), Value::On(false));
        assert!(!enabled(Key::HomeCard("reminders"), &hidden));
        let apps = Settings {
            app_usage: false,
            ..Settings::default()
        };
        assert!(!enabled(Key::HomeCard("apps"), &apps));
        assert!(enabled(
            Key::HomeCard("apps"),
            &Settings {
                app_usage: true,
                ..apps
            }
        ));
        // Every other row as before.
        assert!(enabled(Key::CaptureButton, &hidden));
        // The Home tab says where its cards come from.
        let tabs = &pages[0].rows;
        let home_tab = tabs
            .iter()
            .find(|row| row.key == Key::PageTab("home"))
            .unwrap();
        assert_eq!(
            home_tab.subtitle,
            "Os cartões que você escolhe em Home abaixo; a ilha abre nela"
        );
    }

    #[test]
    fn the_never_keep_list_has_a_row_for_each_program_and_a_way_off_it() {
        let settings = Settings {
            clipboard_ignored_apps: vec!["A.exe".into(), "B.exe".into()],
            ..Settings::default()
        };
        let rows = groups(Section::Pages, &settings)
            .into_iter()
            .find(|group| group.title == "Nunca guardar cópias de")
            .unwrap()
            .rows;
        assert_eq!(
            rows.iter().map(|row| row.title).collect::<Vec<_>>(),
            ["A.exe", "B.exe", "Adicionar um app"]
        );
        let next = set(&settings, Key::IgnoredApp(0), Value::On(true));
        assert_eq!(next.clipboard_ignored_apps, ["B.exe"]);
        // A place past the list's end is no row: nothing goes.
        assert_eq!(set(&next, Key::IgnoredApp(7), Value::On(true)), next);
        // The same name is the same words, kept once.
        assert!(std::ptr::eq(kept("A.exe"), kept("A.exe")));
    }

    #[test]
    fn about_and_the_assistant_say_what_isle_noted() {
        // The only test that notes anything: the others read whatever is noted.
        note(|notes| {
            notes.update.updating = crate::updating::Updating::Out("9.9.9".into());
            notes.chat = true;
            notes.report_copied = false;
        });
        let settings = Settings::default();
        let row = |section, key| {
            groups(section, &settings)
                .into_iter()
                .flat_map(|group| group.rows)
                .find(|row| row.key == key)
                .unwrap()
        };
        let update = row(Section::About, Key::Update);
        assert_eq!(update.title, "O Isle 9.9.9 saiu");
        assert_eq!(update.control, Control::Button("Atualizar"));
        assert_eq!(
            row(Section::About, Key::BugReport).control,
            Control::Button("Copiar")
        );
        assert_eq!(
            row(Section::Assistant, Key::ClearChat).control,
            Control::Button("Limpar\u{2026}")
        );
        assert!(!note(|notes| notes.chat = true));
        assert!(note(|notes| {
            notes.chat = false;
            notes.report_copied = true;
            notes.update.updating = crate::updating::Updating::Downloading("9.9.9".into());
        }));
        // Nothing to press while it downloads, nor with no conversation; the report's button leads to GitHub.
        assert_eq!(row(Section::About, Key::Update).control, Control::Note);
        assert_eq!(
            row(Section::Assistant, Key::ClearChat).control,
            Control::Note
        );
        assert_eq!(
            row(Section::About, Key::BugReport).control,
            Control::Button("Abrir o GitHub")
        );
        // The AIs found here have their rows, whatever the settings say; why a hook couldn't go in, in its own.
        let refused =
            "Claude Code\u{2019}s settings file has a mistake. Isle connects once it is fixed.";
        note(|notes| {
            notes.agents_found = [true, false];
            notes.agents_refused = [Some(refused.into()), None];
        });
        assert_eq!(row(Section::Alerts, Key::AgentClaude).subtitle, refused);
        assert!(
            groups(Section::Alerts, &settings)
                .into_iter()
                .flat_map(|group| group.rows)
                .all(|row| row.key != Key::AgentCodex)
        );
    }

    #[test]
    fn the_live_preview_only_with_calls() {
        let rows = |s: &Settings| {
            groups(Section::Alerts, s)
                .into_iter()
                .flat_map(|g| g.rows)
                .map(|r| r.key)
                .collect::<Vec<_>>()
        };
        let on = Settings::default();
        assert!(rows(&on).contains(&Key::CallPreview));
        let off = Settings {
            call_activity: false,
            ..on
        };
        assert!(!rows(&off).contains(&Key::CallPreview));
        assert!(rows(&off).contains(&Key::CallActivity));
    }

    #[test]
    fn the_assistant_s_rows_are_gnome_s() {
        // Each shape's name is the label bot.js and botMascots.js give it.
        let labels: Vec<&str> = crate::bot::shapes()
            .iter()
            .map(|s| s.label.as_str())
            .collect();
        assert_eq!(labels, SHAPE_NAMES);
        let colors: Vec<&str> = crate::bot::COLORS.iter().map(|c| c.label).collect();
        assert_eq!(&COLOR_NAMES[1..COLOR_NAMES.len() - 1], colors);
        let settings = Settings::default();
        assert_eq!(value(Key::VoiceModel, &settings, false), Value::Chosen(1));
        assert_eq!(
            value(Key::VoiceShortcut, &settings, false),
            Value::Shortcut("Win+Alt+I".into())
        );
        let none = set(
            &settings,
            Key::VoiceShortcut,
            Value::Shortcut(String::new()),
        );
        assert_eq!(none.voice_shortcut, "");
        let music = set(
            &settings,
            Key::PageShortcut("music"),
            Value::Shortcut("Ctrl+Alt+F5".into()),
        );
        assert_eq!(
            value(Key::PageShortcut("music"), &music, false),
            Value::Shortcut("Ctrl+Alt+F5".into())
        );
        let cleared = set(
            &music,
            Key::PageShortcut("music"),
            Value::Shortcut(String::new()),
        );
        assert!(!cleared.shortcuts.contains_key("music"));
        let own = Settings {
            bot_color: "#123456".into(),
            ..Settings::default()
        };
        assert_eq!(value(Key::BotColor, &own, false), Value::Chosen(12));
        assert_eq!(
            set(&own, Key::BotColor, Value::Chosen(12)).bot_color,
            "#123456"
        );
    }

    #[test]
    fn the_assistant_s_colour_is_chosen_as_on_gnome_and_kept() {
        let look = |s: &Settings| groups(Section::Assistant, s);
        let control = |s: &Settings, key| {
            look(s)
                .into_iter()
                .flat_map(|g| g.rows)
                .find(|r| r.key == key)
                .map(|r| r.control)
        };
        // As GNOME comes: Cloud, the glow its colour; a colour of one's own offered before there is one.
        let start = Settings::default();
        assert_eq!(
            (start.bot_color.as_str(), start.bot_glow.as_str()),
            ("cloud", "match")
        );
        assert_eq!(value(Key::BotColor, &start, false), Value::Chosen(1));
        assert_eq!(value(Key::BotGlow, &start, false), Value::Chosen(0));
        assert_eq!(
            control(&start, Key::BotColor),
            Some(Control::Picker(&COLOR_NAMES, Tiles::BotColor))
        );
        assert_eq!(COLOR_NAMES.last(), Some(&"Sua própria cor"));
        assert_eq!(
            control(&start, Key::BotGlow),
            Some(Control::Choice(&GLOW_NAMES))
        );
        assert_eq!(GLOW_NAMES.last(), Some(&"Sua própria cor"));

        // Each of Natural and Isle's eleven, saved to settings.json and read back, is the one shown chosen.
        let dir =
            std::env::temp_dir().join(format!("isle-windows-bot-color-{}", std::process::id()));
        let path = dir.join("settings.json");
        for i in 0..COLOR_NAMES.len() - 1 {
            assert!(!asks_colour(Key::BotColor, i));
            let next = set(&start, Key::BotColor, Value::Chosen(i));
            next.save(&path).unwrap();
            let (read, _) = Settings::load(&path);
            assert_eq!(read.bot_color, color_ids().nth(i).unwrap());
            assert_eq!(value(Key::BotColor, &read, false), Value::Chosen(i));
        }
        // The last asks for one's own (Windows' colour dialog), then it is kept and shown as one's own.
        assert!(asks_colour(Key::BotColor, 12) && asks_colour(Key::BotGlow, 2));
        assert!(!asks_colour(Key::BotGlow, 1) && !asks_colour(Key::BotShape, 12));
        assert_eq!(own_colour(&start, Key::BotColor), [0x8e, 0x7d, 0xff]);
        let own = with_own_colour(&start, Key::BotColor, [0x12, 0xab, 0xef]);
        let glowing = with_own_colour(&own, Key::BotGlow, [0xff, 0x00, 0x80]);
        glowing.save(&path).unwrap();
        let (read, _) = Settings::load(&path);
        assert_eq!(
            (read.bot_color.as_str(), read.bot_glow.as_str()),
            ("#12abef", "#ff0080")
        );
        assert_eq!(value(Key::BotColor, &read, false), Value::Chosen(12));
        assert_eq!(value(Key::BotGlow, &read, false), Value::Chosen(2));
        assert_eq!(own_colour(&read, Key::BotColor), [0x12, 0xab, 0xef]);
        assert_eq!(own_colour(&read, Key::BotGlow), [0xff, 0x00, 0x80]);
        let palette = crate::bot::palette_for(&read.bot_color, &read.bot_glow, &read.bot_shape);
        assert_eq!(palette.body.base, crate::bot::hex("#12abef").unwrap());
        // Choosing "Sua própria cor" sets nothing by itself: the colour already there stays.
        assert_eq!(set(&read, Key::BotColor, Value::Chosen(12)), read);
        assert_eq!(set(&read, Key::BotGlow, Value::Chosen(2)), read);
        // The glow's two others, as GNOME stores them.
        for (i, glow) in [(0, "match"), (1, "classic")] {
            assert_eq!(set(&read, Key::BotGlow, Value::Chosen(i)).bot_glow, glow);
        }
        let _ = std::fs::remove_dir_all(dir);

        // An older file without the keys: the defaults, everything else in it as it was.
        let old =
            Settings::parse(r#"{"shape": "pill", "bot_shape": "cat", "voice_language": "id"}"#);
        assert_eq!(
            (old.bot_color.as_str(), old.bot_glow.as_str()),
            ("cloud", "match")
        );
        assert_eq!((old.shape, old.bot_shape.as_str()), (Shape::Pill, "cat"));
        assert_eq!(old.voice_language, "id");
        // A colour this Isle doesn't know (a newer one's, a slip by hand): shown and drawn as the default, and
        // written back as it was, never reset, nor anything else with it.
        let odd = Settings::parse(
            r#"{"shape": "pill", "bot_color": "ultraviolet", "bot_glow": "aurora", "bot_shape": "cat"}"#,
        );
        assert_eq!(value(Key::BotColor, &odd, false), Value::Chosen(1));
        assert_eq!(value(Key::BotGlow, &odd, false), Value::Chosen(0));
        let slip = Settings::parse(r##"{"bot_color": "#12ab", "bot_glow": "#zzzzzz"}"##);
        assert_eq!(value(Key::BotColor, &slip, false), Value::Chosen(1));
        assert_eq!(value(Key::BotGlow, &slip, false), Value::Chosen(0));
        assert_eq!(own_colour(&slip, Key::BotColor), [0x8e, 0x7d, 0xff]);
        assert_eq!(slip.bot_color, "#12ab");
        assert_eq!(
            crate::bot::palette_for(&odd.bot_color, &odd.bot_glow, &odd.bot_shape),
            crate::bot::palette_for("cloud", "match", "cat")
        );
        assert_eq!(odd.shape, Shape::Pill);
        let text = serde_json::to_string(&odd).unwrap();
        assert!(text.contains(r#""bot_color":"ultraviolet""#), "{text}");
        assert!(text.contains(r#""bot_glow":"aurora""#), "{text}");
    }

    #[test]
    fn no_rows_for_speech() {
        // Isle to 1.8.2 listened on Windows: what it kept for that stays in the file, and nothing else in it changes.
        let old = Settings::parse(
            r#"{"shape": "pill", "voice_speech_model": "base", "voice_language": "id"}"#,
        );
        let titles: Vec<&str> = groups(Section::Assistant, &old)
            .into_iter()
            .flat_map(|g| g.rows)
            .map(|r| r.title)
            .collect();
        assert!(!titles.contains(&"Language"), "{titles:?}");
        assert!(!titles.contains(&"Speech recognition"), "{titles:?}");
        assert_eq!(
            (old.shape, old.voice_language.as_str()),
            (Shape::Pill, "id")
        );
        let text = serde_json::to_string(&old).unwrap();
        assert!(text.contains(r#""voice_speech_model":"base""#), "{text}");
    }

    #[test]
    fn the_glass_slider_only_with_glass() {
        let black = Settings::default();
        let rows = |s: &Settings| {
            groups(Section::Island, s)
                .into_iter()
                .flat_map(|g| g.rows)
                .map(|r| r.key)
                .collect::<Vec<_>>()
        };
        assert!(!rows(&black).contains(&Key::GlassTint));
        assert!(
            rows(&Settings {
                look: Look::Glass,
                ..black
            })
            .contains(&Key::GlassTint)
        );
    }

    #[test]
    fn the_top_bar_only_with_its_own_space_right_after_it() {
        let rows = |reserve_top| {
            groups(
                Section::Island,
                &Settings {
                    reserve_top,
                    ..Settings::default()
                },
            )
            .into_iter()
            .flat_map(|g| g.rows)
            .map(|r| r.key)
            .collect::<Vec<_>>()
        };
        assert!(!rows(false).contains(&Key::TopBar));
        let kept = rows(true);
        let at = kept.iter().position(|&k| k == Key::ReserveTop).unwrap();
        assert_eq!(kept.get(at + 1), Some(&Key::TopBar));
        // In steps of 5, and what the row says with each.
        let set = |level| set(&Settings::default(), Key::TopBar, Value::Level(level));
        assert_eq!(set(37).top_bar_opacity, 35);
        assert_eq!(set(100).top_bar_opacity, 100);
        assert_eq!(top_bar_words(0), "Vidro transparente");
        assert_eq!(top_bar_words(35), "35% preto");
        assert_eq!(top_bar_words(100), "A ilha se mistura com a barra");
    }

    #[test]
    fn am_pm_only_with_a_12_hour_clock_right_after_it() {
        let rows = |clock_format| {
            groups(
                Section::Island,
                &Settings {
                    clock_format,
                    ..Settings::default()
                },
            )
            .into_iter()
            .flat_map(|g| g.rows)
            .map(|r| r.key)
            .collect::<Vec<_>>()
        };
        let twelve = rows(ClockFormat::Twelve);
        let at = twelve.iter().position(|&k| k == Key::ClockFormat).unwrap();
        // Seconds right after the format, as GNOME's; then AM/PM.
        assert_eq!(twelve[at + 1..at + 3], [Key::ClockSeconds, Key::ShowAmPm]);
        let settings = Settings::default();
        assert_eq!(value(Key::ClockSeconds, &settings, false), Value::Chosen(0));
        let show = set(&settings, Key::ClockSeconds, Value::Chosen(1));
        assert_eq!(show.clock_seconds, Seconds::Show);
        assert_eq!(
            set(&show, Key::ClockSeconds, Value::Chosen(2)).clock_seconds,
            Seconds::Hide
        );
        assert!(!rows(ClockFormat::Windows).contains(&Key::ShowAmPm));
        assert!(!rows(ClockFormat::TwentyFour).contains(&Key::ShowAmPm));
        let off = set(&Settings::default(), Key::ShowAmPm, Value::On(false));
        assert!(!off.show_am_pm);
        assert_eq!(value(Key::ShowAmPm, &off, false), Value::On(false));
    }

    #[test]
    fn ai_usage_lists_the_plans_found_while_it_is_on() {
        let keys = |s: &Settings, found: &[&str]| {
            usage_groups(s, found)
                .into_iter()
                .flat_map(|g| g.rows)
                .map(|r| r.key)
                .collect::<Vec<_>>()
        };
        // On by default, as GNOME's; turned off, the switch alone.
        let off = Settings {
            usage_enabled: false,
            ..Settings::default()
        };
        assert_eq!(keys(&off, &["claude", "codex"]), [Key::UsageEnabled]);
        let on = Settings {
            usage_enabled: true,
            usage_order: vec!["codex".into(), "claude".into()],
            ..off.clone()
        };
        assert_eq!(
            keys(&on, &["claude", "codex"]),
            [
                Key::UsageEnabled,
                Key::UsagePlan(Plan::Claude),
                Key::UsagePlan(Plan::Codex),
                Key::UsageLayout,
                Key::UsageOrder(Plan::Codex),
                Key::UsageOrder(Plan::Claude),
                Key::UsageWarn,
                Key::UsageCritical,
            ]
        );
        // One plan: nothing to order.
        assert!(!keys(&on, &["claude"]).contains(&Key::UsageOrder(Plan::Claude)));
        // The second warning never before the first.
        let raised = set(&on, Key::UsageWarn, Value::Chosen(48));
        assert_eq!((raised.usage_warn, raised.usage_critical), (98, 98));
        let lowered = set(&on, Key::UsageCritical, Value::Chosen(10));
        assert_eq!((lowered.usage_warn, lowered.usage_critical), (60, 60));
        // NetEase only while lyrics are looked up at all.
        let lyrics = |s: &Settings| {
            groups(Section::Alerts, s)
                .into_iter()
                .flat_map(|g| g.rows)
                .any(|r| r.key == Key::LyricsNetease)
        };
        assert!(lyrics(&off));
        assert!(!lyrics(&Settings {
            lyrics_online: false,
            ..Settings::default()
        }));
    }

    #[test]
    fn a_plan_turned_on_stays_listed_while_it_is_not_found_and_says_why() {
        let plan_rows = |s: &Settings, found: &[&str]| {
            usage_groups(s, found)
                .into_iter()
                .flat_map(|g| g.rows)
                .filter(|r| matches!(r.key, Key::UsagePlan(_)))
                .map(|r| (r.key, r.subtitle))
                .collect::<Vec<_>>()
        };
        let on = Settings {
            usage_enabled: true,
            usage_agy: true,
            ..Settings::default()
        };
        let gone = "Não instalado agora: instale o Antigravity (agy) e os limites dele voltam a aparecer";
        assert_eq!(
            plan_rows(&on, &["claude"]),
            [
                (Key::UsagePlan(Plan::Claude), "Conectado com o Claude Code"),
                (Key::UsagePlan(Plan::Agy), gone),
            ]
        );
        // The only plan on: still listed, with its order kept in the menu's count.
        assert_eq!(plan_rows(&on, &[]), [(Key::UsagePlan(Plan::Agy), gone)]);
        assert_eq!(usage_listed(&on, &["claude"]), ["claude", "agy"]);
        // Claude's and ChatGPT's switches are on from the start, not by the user: not found, not listed (prefs.js
        // lists only a switch the user turned on).
        assert!(plan_rows(&on, &["agy"]).len() == 1);
        // Antigravity off: not listed while not found.
        let off = Settings {
            usage_agy: false,
            ..on.clone()
        };
        assert!(plan_rows(&off, &["claude"]).len() == 1);
    }

    #[test]
    fn no_subtitle_is_cut_short() {
        // The words beside a row's control have the Settings window's width less the control's room (as
        // `settings_window::draw_row` takes it): about 530 DIP less the room, at any scale.
        let most = |control: &Control| {
            let room = match control {
                Control::Switch => 100.0,
                Control::Ordered => 172.0,
                Control::Recorder => 190.0,
                Control::Slider(..) => 280.0,
                Control::Button(_) => 134.0,
                Control::Asking(_) => 240.0,
                Control::Choice(_) => return 61,
                Control::Picker(..) | Control::Note => 0.0,
            };
            ((530.0 - room) / 5.5) as usize
        };
        let shown = Settings {
            look: Look::Glass,
            shape: Shape::Pill,
            reserve_top: true,
            auto_hide: AutoHide::Always,
            clock_format: ClockFormat::Twelve,
            ..Settings::default()
        };
        let mut too_long: Vec<String> = Vec::new();
        for settings in [Settings::default(), shown] {
            for section in SECTIONS {
                for group in groups(section, &settings) {
                    for row in &group.rows {
                        let length = row.subtitle.chars().count();
                        if length > most(&row.control) {
                            too_long.push(format!(
                                "{}: {length}/{} letters, \"{}\"",
                                row.title,
                                most(&row.control),
                                row.subtitle
                            ));
                        }
                    }
                }
            }
        }
        too_long.sort();
        too_long.dedup();
        assert!(too_long.is_empty(), "{}", too_long.join("\n"));
    }
}
