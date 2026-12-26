//! The way to the cloud of Social (`cloud/social/worker.js`): signed requests and the line that stays open for what arrives.
use super::keys::{Me, to64};
use nakar_language::t;
use serde_json::{Value as V, json};
use std::{env, net::TcpStream, sync::Arc, time::Duration};
use tungstenite::{Connector, WebSocket, stream::MaybeTlsStream};

const ADDRESS: &str = "https://social.nakaros.app";

/// Why something could not be done.
#[derive(Debug)]
pub(super) enum No {
    Offline,
    /// What the cloud answered: `friend`, `invite`, `full`…
    Said(String),
}
impl std::fmt::Display for No {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Self::Said(s) if s == "full" => {
                t("There’s no room left. Stop sharing something and try again")
            }
            Self::Said(s) if s == "friend" => t("Your friend no longer shares with you"),
            Self::Said(s) if s == "invite" => {
                t("That code has already been used or is over a day old. Ask for another one")
            }
            Self::Said(s) if s == "nobody" => t("There is nobody with that name"),
            Self::Said(s) if s == "taken" => t("That username is already taken. Try another one"),
            Self::Said(s) if s == "already" => t("That account belongs to somebody else in Social"),
            Self::Said(s) if s == "pin" => t("That’s not your PIN"),
            Self::Said(s) if s == "wait" => {
                t("Too many tries. Wait a while before trying the PIN again")
            }
            Self::Said(s) if s == "member" => {
                t("First, somebody who is already in has to accept you")
            }
            Self::Said(s) if s == "seat" => {
                t("You came in on another computer. To carry on here, come in again")
            }
            Self::Said(s) if s == "token" => t("It took too long. Sign in again"),
            Self::Said(s) if s == "sign" => t("Check that your computer’s clock is right"),
            Self::Said(s) if s == "quota" => {
                t("That’s enough for today. It will work again tomorrow")
            }
            Self::Said(_) => t("It couldn’t be done. Try again"),
            Self::Offline => t("Couldn’t get there. Check your internet connection"),
        })
    }
}
impl std::error::Error for No {}
type Got<T> = Result<T, No>;

fn now() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis())
}
fn address() -> String {
    env::var("NAKAR_SOCIAL")
        .ok()
        .filter(|a| !a.is_empty())
        .unwrap_or_else(|| ADDRESS.into())
}
/// What shuts every connection, `ureq` included; what matters goes shut by us before it gets here
#[allow(deprecated)]
fn provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}
fn secure() -> Arc<rustls::ClientConfig> {
    let roots = rustls::RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    Arc::new(
        rustls::ClientConfig::builder_with_provider(provider())
            .with_safe_default_protocol_versions()
            .expect("the versions of the provider itself")
            .with_root_certificates(roots)
            .with_no_client_auth(),
    )
}

#[derive(Clone)]
pub(super) struct Cloud {
    me: Arc<Me>,
    base: String,
    /// Which of one’s computers this is: only the last one to come in is attended to
    seat: String,
    web: ureq::Agent,
}
impl Cloud {
    pub fn new(me: Arc<Me>) -> Self {
        let web = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_global(Some(Duration::from_secs(180)))
            .max_idle_connections_per_host(6)
            .user_agent("NakarOS")
            .tls_config(
                ureq::tls::TlsConfig::builder()
                    .unversioned_rustls_crypto_provider(provider())
                    .build(),
            )
            .build()
            .into();
        Self {
            me,
            base: address(),
            seat: super::seat(),
            web,
        }
    }
    fn send(
        &self,
        verb: &str,
        path: &str,
        more: &[(&str, &str)],
        body: Option<&[u8]>,
    ) -> Got<Vec<u8>> {
        let path = format!("/1/{path}");
        let mut last = No::Offline;
        // A connection that drops halfway is tried again; what the cloud refuses is not
        for wait in [0, 1, 4] {
            std::thread::sleep(Duration::from_secs(wait));
            let time = now().to_string();
            let sign = self.me.sign(&format!("{verb}\n{path}\n{time}"));
            let mut r = ureq::http::Request::builder()
                .method(verb)
                .uri(format!("{}{path}", self.base))
                .header("nakar-who", self.me.id())
                .header("nakar-time", time)
                .header("nakar-seat", &self.seat)
                .header("nakar-sign", sign);
            for (k, v) in more {
                r = r.header(*k, *v);
            }
            let said = match body {
                Some(b) => r.body(b).map(|r| self.web.run(r)),
                None => r.body(()).map(|r| self.web.run(r)),
            };
            let Ok(Ok(mut said)) = said else { continue };
            let status = said.status().as_u16();
            let Ok(b) = said
                .body_mut()
                .with_config()
                .limit(20_000_000)
                .read_to_vec()
            else {
                continue;
            };
            if (200..300).contains(&status) {
                return Ok(b);
            }
            let why = serde_json::from_slice::<V>(&b)
                .ok()
                .and_then(|v| v["no"].as_str().map(String::from));
            last = match why {
                Some(w) if w != "try" => return Err(No::Said(w)),
                // Without a word of ours it is Cloudflare itself: over the day's limit, or a stumble of its own
                None if status == 429 => return Err(No::Said("quota".into())),
                _ => No::Said("try".into()),
            };
        }
        Err(last)
    }
    pub fn ask(&self, verb: &str, path: &str, body: Option<&V>) -> Got<V> {
        self.ask_with(verb, path, &[], body)
    }
    pub fn ask_with(
        &self,
        verb: &str,
        path: &str,
        more: &[(&str, &str)],
        body: Option<&V>,
    ) -> Got<V> {
        let b = body.map(|b| b.to_string().into_bytes());
        let b = self.send(verb, path, more, b.as_deref())?;
        serde_json::from_slice(&b).map_err(|_| No::Said("try".into()))
    }
    /// The sign-in of Clerk: what its page asks for, and with which status it answers.
    pub fn form(&self, at: &str, with: &[(&str, &str)]) -> Got<(u16, V)> {
        let mut r = self
            .web
            .post(at)
            .send_form(with.iter().copied())
            .map_err(|_| No::Offline)?;
        let v = r.body_mut().read_to_vec().map_err(|_| No::Offline)?;
        Ok((
            r.status().as_u16(),
            serde_json::from_slice(&v).unwrap_or(V::Null),
        ))
    }
    pub fn bearer(&self, at: &str, token: &str) -> Got<V> {
        let r = self
            .web
            .get(at)
            .header("authorization", format!("Bearer {token}"))
            .call();
        let v = r
            .map_err(|_| No::Offline)?
            .body_mut()
            .read_to_vec()
            .map_err(|_| No::Offline)?;
        serde_json::from_slice(&v).map_err(|_| No::Said("try".into()))
    }
    pub fn put_piece(&self, post: &str, name: &str, b: &[u8]) -> Got<()> {
        self.send(
            "PUT",
            &format!("chunks/{name}"),
            &[("nakar-post", post)],
            Some(b),
        )
        .map(drop)
    }
    pub fn piece(&self, name: &str) -> Got<Vec<u8>> {
        self.send("GET", &format!("chunks/{name}"), &[], None)
    }
    /// Leaves something in the mailbox of a friend, shut for them.
    pub fn say(&self, to: &str, kind: &str, what: &V) -> anyhow::Result<()> {
        let b = super::keys::shut(&self.me.with(to)?, kind, what.to_string().as_bytes())?;
        self.ask(
            "POST",
            &format!("say/{to}"),
            Some(&json!({"kind": kind, "body": to64(&b)})),
        )?;
        Ok(())
    }
    /// The line through which what arrives comes in at once.
    pub fn listen(&self) -> Got<WebSocket<MaybeTlsStream<TcpStream>>> {
        let time = now().to_string();
        let sign = self.me.sign(&format!("GET\n/1/listen\n{time}"));
        let at = format!(
            "{}/1/listen?nakar-who={}&nakar-time={time}&nakar-sign={sign}&nakar-seat={}",
            self.base.replacen("http", "ws", 1),
            self.me.id(),
            self.seat
        );
        let host = self.base.split("://").nth(1).unwrap_or("");
        let to = if host.contains(':') {
            host.to_string()
        } else {
            format!("{host}:443")
        };
        let line = TcpStream::connect(to).map_err(|_| No::Offline)?;
        line.set_read_timeout(Some(Duration::from_secs(50)))
            .map_err(|_| No::Offline)?;
        let _ = line.set_write_timeout(Some(Duration::from_secs(20)));
        tungstenite::client_tls_with_config(at, line, None, Some(Connector::Rustls(secure())))
            .map(|r| r.0)
            .map_err(|e| match e {
                // The only thing it refuses with this: one came in on another computer
                tungstenite::HandshakeError::Failure(tungstenite::Error::Http(r))
                    if r.status().as_u16() == 409 =>
                {
                    No::Said("seat".into())
                }
                _ => No::Offline,
            })
    }
}
