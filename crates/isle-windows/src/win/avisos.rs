// SPDX-License-Identifier: GPL-3.0-or-later

//! Avisos de outros programas do próprio usuário (fork do Caio): um arquivo `.json` solto em
//! `%APPDATA%\Isle\avisos` vira um alerta na ilha. O arquivo é lido e apagado. Só a conta do usuário escreve ali.
//!
//! Formato: `{"titulo": "...", "texto": "...", "tom": "ok" | "alarme" | "neutro", "icone": "cadeado" | "check" | "aviso" | "info"}`

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use super::App;
use super::alert::{Alert, Lead};
use super::osd::Trail;
use crate::osd::STATUS_MS;

pub const MESSAGE: u32 = WM_APP + 73;
const LOOK: Duration = Duration::from_millis(400);
/// Um aviso maior que isto não é um aviso.
const BIGGEST: u64 = 4096;
const AT_MOST_PENDING: usize = 8;

#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    pub title: String,
    pub text: String,
    pub tone: String,
    pub icon: String,
}

pub struct Service {
    pending: Arc<Mutex<Vec<Notice>>>,
}

impl Service {
    pub fn start(hwnd: HWND, dir: &Path) -> Self {
        let pending: Arc<Mutex<Vec<Notice>>> = Arc::default();
        let (window, folder, queue) = (hwnd.0 as usize, dir.join("avisos"), pending.clone());
        let _ = std::thread::Builder::new()
            .name("isle-avisos".into())
            .stack_size(256 * 1024)
            .spawn(move || watch(window, &folder, &queue));
        Self { pending }
    }

    fn take(&self) -> Vec<Notice> {
        self.pending
            .lock()
            .map(|mut queue| std::mem::take(&mut *queue))
            .unwrap_or_default()
    }
}

fn watch(window: usize, folder: &Path, queue: &Mutex<Vec<Notice>>) {
    let _ = std::fs::create_dir_all(folder);
    loop {
        std::thread::sleep(LOOK);
        let mut found = false;
        for path in files(folder) {
            let notice = read(&path);
            let _ = std::fs::remove_file(&path);
            if let (Some(notice), Ok(mut queue)) = (notice, queue.lock())
                && queue.len() < AT_MOST_PENDING
            {
                queue.push(notice);
                found = true;
            }
        }
        if found {
            unsafe {
                let _ = PostMessageW(Some(HWND(window as *mut _)), MESSAGE, WPARAM(0), LPARAM(0));
            }
        }
    }
}

fn files(folder: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json") && path.is_file())
        .collect();
    found.sort();
    found.truncate(AT_MOST_PENDING);
    found
}

fn read(path: &Path) -> Option<Notice> {
    if std::fs::metadata(path).ok()?.len() > BIGGEST {
        return None;
    }
    parse(&std::fs::read_to_string(path).ok()?)
}

pub fn parse(text: &str) -> Option<Notice> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    let field = |name: &str, most: usize| -> String {
        value
            .get(name)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .chars()
            .filter(|c| !c.is_control())
            .take(most)
            .collect()
    };
    let title = field("titulo", 60);
    if title.is_empty() {
        return None;
    }
    Some(Notice {
        title,
        text: field("texto", 120),
        tone: field("tom", 10),
        icon: field("icone", 10),
    })
}

fn icon(name: &str) -> &'static str {
    match name {
        "check" => "isle-check-symbolic",
        "aviso" => "isle-warning-symbolic",
        "cadeado" => "isle-save-symbolic",
        _ => "isle-info-symbolic",
    }
}

impl App {
    /// Chegou aviso: mostra como alerta, a menos que um foco o segure.
    pub(super) fn notices_message(&mut self) {
        for notice in self.notices.take() {
            if self.quiet() {
                continue;
            }
            let tone = match notice.tone.as_str() {
                "ok" => Some(crate::look::GREEN),
                "alarme" => Some(crate::look::RED),
                "laranja" => Some(crate::look::ORANGE),
                _ => None,
            };
            self.post(Alert {
                key: "aviso",
                id: notice.title.clone(),
                lead: Lead::Icon(icon(&notice.icon)),
                title: notice.title,
                subtitle: notice.text,
                tone,
                millis: STATUS_MS,
                trail: Trail::None,
                ..Default::default()
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn reads_a_notice() {
        let n = parse(r#"{"titulo":"Cofre","texto":"Desbloqueado","tom":"ok","icone":"cadeado"}"#).unwrap();
        assert_eq!((n.title.as_str(), n.text.as_str(), n.tone.as_str()), ("Cofre", "Desbloqueado", "ok"));
    }

    #[test]
    fn ignores_junk_and_titleless() {
        assert!(parse("não é json").is_none());
        assert!(parse(r#"{"texto":"sem título"}"#).is_none());
    }

    #[test]
    fn cuts_and_cleans() {
        let n = parse(&format!(r#"{{"titulo":"{}\u0007x"}}"#, "a".repeat(200))).unwrap();
        assert_eq!(n.title.chars().count(), 60);
    }
}
