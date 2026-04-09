use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use russh::server::{Auth, Handler, Msg, Session};
use russh::{Channel, ChannelId};
use tokio::sync::mpsc;

use crate::session::SessionEvent;
use crate::state::SharedState;

pub struct DashboardServer {
    shared: Arc<Mutex<SharedState>>,
}

impl DashboardServer {
    pub fn new(shared: Arc<Mutex<SharedState>>) -> Self {
        Self { shared }
    }
}

impl russh::server::Server for DashboardServer {
    type Handler = ClientHandler;

    fn new_client(&mut self, peer_addr: Option<std::net::SocketAddr>) -> ClientHandler {
        log::info!("New connection from {:?}", peer_addr);
        ClientHandler {
            shared: self.shared.clone(),
            username: None,
            input_tx: None,
            pty_width: 80,
            pty_height: 24,
        }
    }
}

pub struct ClientHandler {
    shared: Arc<Mutex<SharedState>>,
    username: Option<String>,
    input_tx: Option<mpsc::UnboundedSender<SessionEvent>>,
    pty_width: u16,
    pty_height: u16,
}

#[async_trait]
impl Handler for ClientHandler {
    type Error = anyhow::Error;

    async fn auth_password(
        &mut self,
        user: &str,
        _password: &str,
    ) -> Result<Auth, Self::Error> {
        self.username = Some(user.to_string());
        Ok(Auth::Accept)
    }

    async fn auth_publickey(
        &mut self,
        user: &str,
        _public_key: &russh_keys::key::PublicKey,
    ) -> Result<Auth, Self::Error> {
        self.username = Some(user.to_string());
        Ok(Auth::Accept)
    }

    async fn channel_open_session(
        &mut self,
        channel: Channel<Msg>,
        _session: &mut Session,
    ) -> Result<bool, Self::Error> {
        let _ = channel.id();
        Ok(true)
    }

    async fn pty_request(
        &mut self,
        _channel: ChannelId,
        _term: &str,
        col_width: u32,
        row_height: u32,
        _pix_width: u32,
        _pix_height: u32,
        _modes: &[(russh::Pty, u32)],
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.pty_width = col_width as u16;
        self.pty_height = row_height as u16;
        Ok(())
    }

    async fn shell_request(
        &mut self,
        channel: ChannelId,
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        let (input_tx, input_rx) = mpsc::unbounded_channel();
        self.input_tx = Some(input_tx);

        let username = self
            .username
            .clone()
            .unwrap_or_else(|| "anonymous".to_string());
        let shared = self.shared.clone();
        let handle = session.handle();
        let width = self.pty_width;
        let height = self.pty_height;

        tokio::spawn(async move {
            if let Err(e) =
                crate::session::run_session(username, shared, handle.clone(), channel, width, height, input_rx)
                    .await
            {
                log::error!("Session error: {e}");
            }
            let _ = handle.close(channel).await;
        });

        Ok(())
    }

    async fn data(
        &mut self,
        _channel: ChannelId,
        data: &[u8],
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        if let Some(tx) = &self.input_tx {
            let _ = tx.send(SessionEvent::Data(data.to_vec()));
        }
        Ok(())
    }

    async fn window_change_request(
        &mut self,
        _channel: ChannelId,
        col_width: u32,
        row_height: u32,
        _pix_width: u32,
        _pix_height: u32,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        if let Some(tx) = &self.input_tx {
            let _ = tx.send(SessionEvent::WindowResize(
                col_width as u16,
                row_height as u16,
            ));
        }
        Ok(())
    }

    async fn channel_eof(
        &mut self,
        _channel: ChannelId,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        if let Some(tx) = &self.input_tx {
            let _ = tx.send(SessionEvent::Eof);
        }
        Ok(())
    }

    async fn channel_close(
        &mut self,
        _channel: ChannelId,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.input_tx = None;
        Ok(())
    }
}
