// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 zickrian

use crate::panel::Key;

/// A question in a row: its words in place of the row's own, and the word on the button that does it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Question {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub action: &'static str,
}

/// What `key`'s button asks before it does its work; nothing for a button that does what it says at once (or can
/// be undone, as moving a tab).
pub fn question(key: Key) -> Option<Question> {
    let (title, subtitle, action) = match key {
        Key::ClearClipboard => (
            "Limpar o histórico da área de transferência?",
            "Tudo o que você copiou sai; os itens fixados ficam",
            "Limpar histórico",
        ),
        Key::ClearAppUsage => (
            "Limpar o uso dos apps?",
            "O tempo registrado de cada app até agora sai; isto não pode ser desfeito",
            "Limpar",
        ),
        Key::ClearChat => (
            "Limpar a conversa?",
            "Apagada aqui e do histórico da própria IA neste computador",
            "Limpar",
        ),
        Key::ResetSettings => (
            "Redefinir todos os ajustes?",
            "Volta ao jeito que o Isle veio, inclusive os tempos do Timer; seus dados ficam",
            "Redefinir",
        ),
        _ => return None,
    };
    Some(Question {
        title,
        subtitle,
        action,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_cannot_be_undone_is_asked_and_its_button_names_it() {
        for key in [
            Key::ClearClipboard,
            Key::ClearAppUsage,
            Key::ClearChat,
            Key::ResetSettings,
        ] {
            let asked = question(key).unwrap();
            assert!(asked.title.ends_with('?'));
            assert!(!asked.action.is_empty() && asked.action != "OK");
        }
        assert_eq!(question(Key::ResetPageOrder), None);
        assert_eq!(question(Key::BugReport), None);
        assert_eq!(question(Key::IgnoredApp(0)), None);
    }
}
