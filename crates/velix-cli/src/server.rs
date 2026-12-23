//! Engine が接続してくる WebSocket サーバー。

use std::io::ErrorKind;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};
use tungstenite::{Message, WebSocket};
use velix_protocol::{EngineMessage, PROTOCOL_VERSION};

const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);
/// 受け取らなくなった Engine（一時停止中のアプリなど）は切る。再接続すれば全件が届く。
const WRITE_TIMEOUT: Duration = Duration::from_secs(10);
const POLL_TIMEOUT: Duration = Duration::from_millis(1);

pub struct Server {
    address: SocketAddr,
    pub token: String,
    joined: Receiver<Client>,
    clients: Vec<Client>,
    next_id: u32,
}

struct Client {
    id: u32,
    platform: String,
    socket: WebSocket<TcpStream>,
}

pub enum Event {
    /// 接続した。全件を送る必要がある。
    Joined(u32, String),
    Message(String, EngineMessage),
    Left(String),
}

impl Server {
    pub fn start() -> Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", 0)).context("開発サーバーを開けません")?;
        let address = listener.local_addr()?;
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(|e| anyhow::anyhow!("乱数を作れません: {e}"))?;
        let token: String = bytes.iter().map(|b| format!("{b:02x}")).collect();

        let (tx, joined) = mpsc::channel();
        let expected = token.clone();
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                // 黙ったままの接続が、他の Engine の接続を止めないようにする。
                let (tx, expected) = (tx.clone(), expected.clone());
                thread::spawn(move || {
                    if let Some(client) = handshake(stream, &expected) {
                        let _ = tx.send(client);
                    }
                });
            }
        });
        Ok(Self {
            address,
            token,
            joined,
            clients: Vec::new(),
            next_id: 0,
        })
    }

    pub fn url(&self) -> String {
        format!("ws://{}", self.address)
    }

    /// 新しい接続と、届いているメッセージを集める。待たない。
    pub fn poll(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        while let Ok(mut client) = self.joined.try_recv() {
            self.next_id += 1;
            client.id = self.next_id;
            events.push(Event::Joined(client.id, client.platform.clone()));
            self.clients.push(client);
        }
        self.clients.retain_mut(|client| {
            loop {
                match client.socket.read() {
                    Ok(Message::Text(text)) => {
                        if let Ok(message) = EngineMessage::from_json(&text) {
                            events.push(Event::Message(client.platform.clone(), message));
                        }
                    }
                    Ok(_) => {}
                    Err(tungstenite::Error::Io(e))
                        if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) =>
                    {
                        break true;
                    }
                    Err(_) => {
                        events.push(Event::Left(client.platform.clone()));
                        break false;
                    }
                }
            }
        });
        events
    }

    /// `only` を指定すればその接続だけ、なければ全部に送る。
    pub fn send(&mut self, only: Option<u32>, json: &str) {
        // 送れなかった接続は閉じる。次の poll で取り除かれる。
        for client in &mut self.clients {
            if only.is_none_or(|id| id == client.id)
                && client.socket.send(Message::text(json)).is_err()
            {
                let _ = client.socket.get_ref().shutdown(std::net::Shutdown::Both);
            }
        }
    }

    pub fn has_clients(&self) -> bool {
        !self.clients.is_empty()
    }
}

fn handshake(stream: TcpStream, token: &str) -> Option<Client> {
    stream.set_read_timeout(Some(HANDSHAKE_TIMEOUT)).ok()?;
    stream.set_write_timeout(Some(WRITE_TIMEOUT)).ok()?;
    let mut socket = tungstenite::accept(stream).ok()?;
    let Message::Text(text) = socket.read().ok()? else {
        return None;
    };
    match EngineMessage::from_json(&text) {
        Ok(EngineMessage::Hello {
            protocol,
            token: got,
            platform,
        }) if protocol == PROTOCOL_VERSION && got == token => {
            socket.get_ref().set_read_timeout(Some(POLL_TIMEOUT)).ok()?;
            Some(Client {
                id: 0,
                platform,
                socket,
            })
        }
        other => {
            if let Ok(EngineMessage::Hello { protocol, .. }) = other {
                eprintln!("接続を拒否しました（protocol {protocol} またはトークンが違います）");
            }
            let _ = socket.close(None);
            let _ = socket.flush();
            None
        }
    }
}
