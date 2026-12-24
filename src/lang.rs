//! Messages in the player's language. English is the default, German follows the client's
//! locale (`de_de`, `de_at`, ...).

use std::collections::HashMap;

use soulshale_plugin::prelude::*;

use crate::state::{Lobby, PlayerId, lock, player_id};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    En,
    De,
}

impl Lang {
    pub fn from_locale(locale: &str) -> Self {
        if locale.to_ascii_lowercase().starts_with("de") {
            Self::De
        } else {
            Self::En
        }
    }
}

/// Everything the plugin says to a player.
#[derive(Clone, Copy, Debug)]
pub enum Msg {
    NavigatorTitle,
    Joining,
    Players,
    ClickToJoin,
    YouAreHere,
    SpawnSet,
    SpawnMissing,
    SpawnNotSaved,
    SentToSpawn,
    NoServer,
    Reloaded,
    ReloadFailed,
    PlayersOnly,
    NoServers,
    NoAnswer,
    AlreadyHere,
}

impl Msg {
    /// The MiniMessage template; `{0}`, `{1}` are filled by [`text`].
    const fn template(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::NavigatorTitle, _) => "<gold>Navigator",
            (Self::Joining, Lang::En) => "<white>Connecting you to <yellow>{0}<white>...",
            (Self::Joining, Lang::De) => "<white>Du wirst mit <yellow>{0}<white> verbunden...",
            (Self::Players, Lang::En) => "<gray>Players: <white>{0}",
            (Self::Players, Lang::De) => "<gray>Spieler: <white>{0}",
            (Self::ClickToJoin, Lang::En) => "<yellow>Click to join",
            (Self::ClickToJoin, Lang::De) => "<yellow>Klicke zum Beitreten",
            (Self::YouAreHere, Lang::En) => "<green>You are here",
            (Self::YouAreHere, Lang::De) => "<green>Hier bist du",
            (Self::SpawnSet, Lang::En) => {
                "<green>Lobby spawn set to <white>{0}<green>, <white>{1}<green>, <white>{2}"
            }
            (Self::SpawnSet, Lang::De) => {
                "<green>Lobby-Spawn gesetzt auf <white>{0}<green>, <white>{1}<green>, <white>{2}"
            }
            (Self::SpawnMissing, Lang::En) => {
                "<red>No lobby spawn is set yet. An operator can set it with /setlobby."
            }
            (Self::SpawnMissing, Lang::De) => {
                "<red>Es ist noch kein Lobby-Spawn gesetzt. Ein Operator kann ihn mit /setlobby setzen."
            }
            (Self::SpawnNotSaved, Lang::En) => {
                "<red>The spawn was not saved: this world is not named in spawn.world. Set spawn.world in the config by hand."
            }
            (Self::SpawnNotSaved, Lang::De) => {
                "<red>Der Spawn wurde nicht gespeichert: Diese Welt steht nicht in spawn.world. Trage spawn.world von Hand in die Config ein."
            }
            (Self::SentToSpawn, Lang::En) => "<gray>Back at the lobby spawn.",
            (Self::SentToSpawn, Lang::De) => "<gray>Zurück am Lobby-Spawn.",
            (Self::NoServer, Lang::En) => "<red>That server does not exist.",
            (Self::NoServer, Lang::De) => "<red>Diesen Server gibt es nicht.",
            (Self::PlayersOnly, Lang::En) => "<red>Only players can use this.",
            (Self::PlayersOnly, Lang::De) => "<red>Das können nur Spieler benutzen.",
            (Self::NoServers, Lang::En) => "<red>There is no server to show.",
            (Self::NoServers, Lang::De) => "<red>Es gibt keinen Server, der angezeigt werden kann.",
            (Self::NoAnswer, Lang::En) => {
                "<red>The proxy did not answer. Is this server behind Velocity or BungeeCord?"
            }
            (Self::NoAnswer, Lang::De) => {
                "<red>Der Proxy antwortet nicht. Läuft dieser Server hinter Velocity oder BungeeCord?"
            }
            (Self::AlreadyHere, Lang::En) => "<yellow>You are already on that server.",
            (Self::AlreadyHere, Lang::De) => "<yellow>Du bist schon auf diesem Server.",
            (Self::Reloaded, Lang::En) => "<green>Config reloaded.",
            (Self::Reloaded, Lang::De) => "<green>Config neu geladen.",
            (Self::ReloadFailed, Lang::En) => {
                "<red>The config is invalid, the old values stay. See the server log."
            }
            (Self::ReloadFailed, Lang::De) => {
                "<red>Die Config ist ungültig, die alten Werte bleiben. Siehe Server-Log."
            }
        }
    }
}

/// Replaces `{0}`, `{1}`, ... in a template.
pub fn fill(template: &str, args: &[&str]) -> String {
    args.iter()
        .enumerate()
        .fold(template.to_owned(), |text, (i, arg)| {
            text.replace(&format!("{{{i}}}"), arg)
        })
}

/// A message as text, in a language.
pub fn text(lang: Lang, msg: Msg, args: &[&str]) -> Text {
    Text::mini(&fill(msg.template(lang), args))
}

/// The language of a player: its client locale, English until it is known.
pub fn lang_of(lobby: &Lobby, player: Uuid) -> Lang {
    lock(&lobby.languages)
        .get(&player_id(player))
        .copied()
        .unwrap_or_default()
}

pub fn register(load: &mut Load<Lobby>) -> Result<()> {
    load.on::<event::PlayerLocaleChange>()
        .handle(|lobby, _, e| {
            let lang = Lang::from_locale(e.locale());
            lock(&lobby.languages).insert(player_id(e.player()), lang);
            Ok(())
        })?;
    Ok(())
}

/// Per-player languages.
pub type Languages = HashMap<PlayerId, Lang>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn german_locales_are_german() {
        assert_eq!(Lang::from_locale("de_DE"), Lang::De);
        assert_eq!(Lang::from_locale("de_at"), Lang::De);
        assert_eq!(Lang::from_locale("en_us"), Lang::En);
        assert_eq!(Lang::from_locale(""), Lang::En);
    }

    #[test]
    fn fills_placeholders() {
        assert_eq!(fill("a {0} b {1} {0}", &["x", "y"]), "a x b y x");
    }
}
