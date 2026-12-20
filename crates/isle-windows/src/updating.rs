// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 zickrian

/// Why an update did not go in, as Settings says it (prefs.js's `updateFailure`, for what can go wrong on Windows).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// GitHub did not answer, or the download stopped.
    Network,
    /// The release has no checksum yet: its files are still being uploaded.
    NotUploaded,
    /// What came is not what was published (its SHA-256 differs), twice.
    Damaged,
    /// Not signed by the publisher this Isle is signed by.
    Unsigned,
    /// The download could not be written (the disk full, the folder locked).
    Disk,
    /// The setup would not start, or ended without putting the new version in place.
    Setup,
}

impl Why {
    pub fn words(self) -> &'static str {
        match self {
            Why::Network => {
                "O Isle não conseguiu acessar o GitHub. Verifique a conexão com a internet e tente de novo"
            }
            Why::NotUploaded => "Essa versão ainda não está completa no GitHub. Tente de novo daqui a pouco",
            Why::Damaged => "O download não veio completo. Tente de novo",
            Why::Unsigned => {
                "O download não é assinado pelo editor do Isle. Nada foi instalado"
            }
            Why::Disk => "O Isle não conseguiu salvar o download. Libere espaço e tente de novo",
            Why::Setup => "A instalação parou antes de terminar. Nada foi alterado; tente de novo",
        }
    }
}

/// Where updating stands, for Settings' About page.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Updating {
    /// Nothing newer is known.
    #[default]
    Current,
    Out(String),
    Downloading(String),
    Failed(String, Why),
}

/// What Settings knows about updates beyond the switch: where updating stands, whether Isle is asking GitHub now, when
/// GitHub last answered (seconds since 1970, 0 for never), whether its last look reached it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UpdateNote {
    pub updating: Updating,
    pub looking: bool,
    pub at: u64,
    pub unreached: bool,
    pub limited: Option<u64>,
}

/// Whether GitHub turned a request away for its rate limit (403 or 429 with `x-ratelimit-remaining` 0, as its API
/// answers 60 unsigned requests an hour from one address): until when (`x-ratelimit-reset`, seconds since 1970).
pub fn rate_limited(status: u16, remaining: Option<&str>, reset: Option<&str>) -> Option<u64> {
    let spent = remaining.is_some_and(|left| left.trim() == "0");
    (matches!(status, 403 | 429) && spent)
        .then(|| reset.and_then(|at| at.trim().parse().ok()).unwrap_or(0))
}

/// The About page's line for a look GitHub turned away for its limit (`until`, 0 when it didn't say), at `now`.
fn limited_words(until: u64, now: u64) -> String {
    let wait = match until.saturating_sub(now).div_ceil(60) {
        _ if until == 0 => "em uma hora".to_owned(),
        0 => "agora".to_owned(),
        1 => "em um minuto".to_owned(),
        minutes => format!("em {minutes} minutos"),
    };
    format!(
        "O GitHub limita quantas vezes pode ser consultado por rede, e esta chegou ao limite. Tente de novo {wait}"
    )
}

/// The About page's update row (prefs.js's `updateRows`): its title, the line under it and its button's word, if it has
/// one.
pub fn update_row(
    note: &UpdateNote,
    on: bool,
    now: u64,
    offset: i64,
) -> (String, String, Option<&'static str>) {
    match &note.updating {
        Updating::Downloading(version) => (
            format!("Atualizando para o Isle {version}\u{2026}"),
            "Baixando e instalando; os Ajustes podem ser fechados".into(),
            None,
        ),
        Updating::Failed(version, why) => (
            format!("Não foi possível atualizar para o Isle {version}"),
            why.words().into(),
            Some("Tentar de novo"),
        ),
        // An offer stays with the switch off: it was found, and Update still works.
        Updating::Out(version) => (
            format!("O Isle {version} saiu"),
            "Seus lembretes, eventos e ajustes ficam".into(),
            Some("Atualizar"),
        ),
        Updating::Current if note.looking => (
            "Procurando uma nova versão\u{2026}".into(),
            "Consultando o GitHub".into(),
            None,
        ),
        Updating::Current if note.unreached && note.limited.is_some() => (
            "Não foi possível procurar uma nova versão".into(),
            limited_words(note.limited.unwrap_or(0), now),
            Some("Verificar agora"),
        ),
        Updating::Current if note.unreached => (
            "Não foi possível procurar uma nova versão".into(),
            Why::Network.words().into(),
            Some("Verificar agora"),
        ),
        Updating::Current if note.at == 0 => (
            "Ainda não verificado".into(),
            if on {
                "O Isle consulta o GitHub uma vez por dia".into()
            } else {
                "O Isle não procura novas versões sozinho".into()
            },
            Some("Verificar agora"),
        ),
        Updating::Current => (
            "Você está na versão mais recente".into(),
            format!(
                "Verificado {}{}",
                checked_when(note.at, now, offset),
                if on {
                    ""
                } else {
                    "; o Isle não procura sozinho"
                }
            ),
            Some("Verificar agora"),
        ),
    }
}

/// "today", "yesterday", or the day ("27 Nov") GitHub last answered, by the clock here (prefs.js's
/// `checkedWhen`).
fn checked_when(at: u64, now: u64, offset: i64) -> String {
    const MONTHS: [&str; 12] = [
        "jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez",
    ];
    let local = |secs: u64| (secs as i64).saturating_add(offset);
    let day = |secs: u64| local(secs).div_euclid(86_400);
    match day(now) - day(at) {
        days if days <= 0 => "hoje".into(),
        1 => "ontem".into(),
        _ => {
            let (_, day, month) = crate::clips::civil(local(at).saturating_mul(1000));
            format!("{day} {}", MONTHS[(month.clamp(1, 12) - 1) as usize])
        }
    }
}

/// How soon "Verificar agora" may ask GitHub again (it allows 60 looks an hour from one address, shared with everything
/// else there): within it, Settings says what the last look found.
pub const LOOK_NOW_EVERY: u64 = 60;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_spent_limit_is_a_rate_limit() {
        assert_eq!(
            rate_limited(403, Some("0"), Some("1795957200")),
            Some(1_795_957_200)
        );
        assert_eq!(rate_limited(429, Some("0"), None), Some(0));
        // A 403 with requests left (a blocked token, a forbidden repository), or none said: not the limit.
        assert_eq!(rate_limited(403, Some("12"), Some("1795957200")), None);
        assert_eq!(rate_limited(403, None, None), None);
        assert_eq!(rate_limited(500, Some("0"), Some("1")), None);
    }

    #[test]
    fn settings_says_where_updating_stands() {
        // 2026-11-29 12:00 UTC; the clock here seven hours ahead.
        let now = 1_795_953_600;
        let offset = 7 * 3600;
        let row = |note: &UpdateNote, on| update_row(note, on, now, offset);
        let mut note = UpdateNote::default();
        assert_eq!(row(&note, true).0, "Ainda não verificado");
        assert_eq!(row(&note, true).2, Some("Verificar agora"));
        note.at = now - 3600;
        assert_eq!(
            row(&note, true),
            (
                "Você está na versão mais recente".into(),
                "Verificado hoje".into(),
                Some("Verificar agora")
            )
        );
        // 18:00 here the day before.
        note.at = now - 25 * 3600;
        assert_eq!(row(&note, true).1, "Verificado ontem");
        note.at = now - 10 * 86_400;
        assert_eq!(row(&note, true).1, "Verificado 19 nov");
        assert!(row(&note, false).1.ends_with("procura sozinho"));
        note.unreached = true;
        assert_eq!(row(&note, true).0, "Não foi possível procurar uma nova versão");
        assert!(row(&note, true).1.contains("conexão com a internet"));
        // Turned away for GitHub's limit: said so, with when to try again, not the internet connection.
        note.limited = Some(now + 23 * 60 - 10);
        let (title, why, button) = row(&note, true);
        assert_eq!(title, "Não foi possível procurar uma nova versão");
        assert!(why.starts_with("O GitHub limita quantas vezes"), "{why}");
        assert!(why.ends_with("Tente de novo em 23 minutos"), "{why}");
        assert_eq!(button, Some("Verificar agora"));
        note.limited = Some(0);
        assert!(row(&note, true).1.ends_with("em uma hora"));
        note.limited = Some(now - 5);
        assert!(row(&note, true).1.ends_with("Tente de novo agora"));
        note.limited = None;
        note.looking = true;
        assert_eq!(row(&note, true).2, None);
        note.updating = Updating::Out("1.9.0".into());
        assert_eq!(
            (row(&note, true).0.as_str(), row(&note, true).2),
            ("O Isle 1.9.0 saiu", Some("Atualizar"))
        );
        note.updating = Updating::Downloading("1.9.0".into());
        assert_eq!(row(&note, true).2, None);
        note.updating = Updating::Failed("1.9.0".into(), Why::Damaged);
        let (title, why, button) = row(&note, true);
        assert_eq!(title, "Não foi possível atualizar para o Isle 1.9.0");
        assert!(why.starts_with("O download não"));
        assert_eq!(button, Some("Tentar de novo"));
    }
}
