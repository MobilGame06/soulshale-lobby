//! The BungeeCord plugin message protocol, as Velocity and BungeeCord speak it.

/// The proxy's channel. Velocity also answers the legacy name `BungeeCord`.
pub const CHANNEL: &str = "bungeecord:main";
/// The legacy channel name.
pub const LEGACY_CHANNEL: &str = "BungeeCord";

/// Whether a channel is the proxy's.
pub fn is_proxy_channel(channel: &str) -> bool {
    channel == CHANNEL || channel.eq_ignore_ascii_case(LEGACY_CHANNEL)
}

/// Java's `DataOutputStream.writeUTF`: a big-endian `u16` length, then the bytes.
fn write_utf(out: &mut Vec<u8>, text: &str) {
    let len = u16::try_from(text.len()).unwrap_or(u16::MAX);
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(&text.as_bytes()[..usize::from(len)]);
}

/// Java's `DataInputStream.readUTF`: the string and what follows it.
fn read_utf(data: &[u8]) -> Option<(&str, &[u8])> {
    let len = usize::from(u16::from_be_bytes([*data.first()?, *data.get(1)?]));
    let text = std::str::from_utf8(data.get(2..2 + len)?).ok()?;
    Some((text, &data[2 + len..]))
}

fn message(parts: &[&str]) -> Vec<u8> {
    let mut out = Vec::new();
    for part in parts {
        write_utf(&mut out, part);
    }
    out
}

/// Asks the proxy for the names of its servers.
pub fn get_servers() -> Vec<u8> {
    message(&["GetServers"])
}

/// Asks the proxy for the name of the server this one is.
pub fn get_server() -> Vec<u8> {
    message(&["GetServer"])
}

/// Asks the proxy for the number of players on a server.
pub fn player_count(server: &str) -> Vec<u8> {
    message(&["PlayerCount", server])
}

/// Sends the player to another server.
pub fn connect(server: &str) -> Vec<u8> {
    message(&["Connect", server])
}

/// What the proxy answers.
#[derive(Debug, PartialEq, Eq)]
pub enum Reply<'a> {
    Servers(Vec<&'a str>),
    Server(&'a str),
    PlayerCount { server: &'a str, count: i32 },
}

/// Reads an answer of the proxy; `None` for any other message.
pub fn parse(data: &[u8]) -> Option<Reply<'_>> {
    let (sub, rest) = read_utf(data)?;
    match sub {
        "GetServers" => {
            let (list, _) = read_utf(rest)?;
            Some(Reply::Servers(
                list.split(", ").filter(|name| !name.is_empty()).collect(),
            ))
        }
        "GetServer" => Some(Reply::Server(read_utf(rest)?.0)),
        "PlayerCount" => {
            let (server, rest) = read_utf(rest)?;
            let count = i32::from_be_bytes(rest.get(..4)?.try_into().ok()?);
            Some(Reply::PlayerCount { server, count })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_are_utf_strings() {
        let msg = connect("paper");
        let (sub, rest) = read_utf(&msg).unwrap();
        assert_eq!(sub, "Connect");
        assert_eq!(read_utf(rest).unwrap().0, "paper");
        assert_eq!(read_utf(&player_count("x")).unwrap().0, "PlayerCount");
    }

    #[test]
    fn parses_the_answers() {
        assert_eq!(
            parse(&message(&["GetServers", "lobby, paper"])),
            Some(Reply::Servers(vec!["lobby", "paper"]))
        );
        assert_eq!(
            parse(&message(&["GetServer", "lobby"])),
            Some(Reply::Server("lobby"))
        );
        let mut count = message(&["PlayerCount", "paper"]);
        count.extend_from_slice(&7_i32.to_be_bytes());
        assert_eq!(
            parse(&count),
            Some(Reply::PlayerCount {
                server: "paper",
                count: 7
            })
        );
    }

    #[test]
    fn ignores_other_messages_and_truncated_data() {
        assert!(parse(&connect("x")).is_none());
        assert!(parse(&[0, 10, b'G']).is_none());
        assert!(parse(&message(&["PlayerCount", "x"])).is_none());
        assert!(parse(&[]).is_none());
    }
}
