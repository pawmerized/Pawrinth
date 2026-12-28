//! Where the CurseForge API key comes from. Release builds carry Pawrinth's own key,
//! which CurseForge issued for this application. It's read from `CURSEFORGE_API_KEY`
//! when the build is made, so it's never in the repository, and nothing ever shows,
//! logs or returns it.
//!
//! Someone can still use their own key instead. That one is kept in the operating
//! system's credential store and nowhere else: not in the database, not in settings and
//! not in logs. No command ever returns it either.

use super::curseforge::{
    MINECRAFT_GAME_ID, api_base, http_client, keyed_client,
};
use crate::{ErrorKind, State};
use reqwest::header::HeaderValue;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

const CREDENTIAL_ACCOUNT: &str = "curseforge-api-key";
const MAX_KEY_LENGTH: usize = 256;
const CHECK_TIMEOUT: Duration = Duration::from_secs(15);
const MIN_LENGTH_FOR_HINT: usize = 12;
const HINT_CHARACTERS: usize = 4;
const USUAL_KEY_START: &str = "$2a$";

/// Pawrinth's key, kept masked so it isn't sitting in the program as plain text. Anyone
/// with the program can still recover it; this only stops a simple text search.
const BUILT_IN_KEY: Option<&str> = option_env!("CURSEFORGE_API_KEY");
const BUILT_IN_LENGTH: usize = match BUILT_IN_KEY {
    Some(key) => key.len(),
    None => 0,
};
const MASKED_BUILT_IN_KEY: [u8; BUILT_IN_LENGTH] = mask_built_in_key();

// `USUAL_KEY_START`, spelled out because a pattern can't use a string constant here.
const _: () = assert!(
    match BUILT_IN_KEY {
        Some(key) => matches!(key.as_bytes(), [b'$', b'2', b'a', b'$', ..]),
        None => true,
    },
    "CURSEFORGE_API_KEY doesn't start with $2a$. A shell may have read the $ signs as variables, so set it in single quotes."
);

const fn mask_byte(index: usize) -> u8 {
    0xA5 ^ (index as u8).wrapping_mul(37)
}

const fn mask_built_in_key() -> [u8; BUILT_IN_LENGTH] {
    let mut masked = [0; BUILT_IN_LENGTH];
    if let Some(key) = BUILT_IN_KEY {
        let bytes = key.as_bytes();
        let mut index = 0;
        while index < bytes.len() {
            masked[index] = bytes[index] ^ mask_byte(index);
            index += 1;
        }
    }
    masked
}

fn unmask(masked: &[u8]) -> Option<ApiKey> {
    let bytes: Vec<u8> = masked
        .iter()
        .enumerate()
        .map(|(index, byte)| byte ^ mask_byte(index))
        .collect();
    ApiKey::parse(std::str::from_utf8(&bytes).ok()?)
}

fn built_in_key() -> Option<ApiKey> {
    unmask(&MASKED_BUILT_IN_KEY)
}

/// Prints as redacted in logs and debug output.
#[derive(Clone, Debug)]
pub struct ApiKey(SecretString);

impl ApiKey {
    /// Trims what gets picked up when copying a key, and refuses anything else that
    /// couldn't be one.
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        let valid = !trimmed.is_empty()
            && trimmed.len() <= MAX_KEY_LENGTH
            && trimmed.bytes().all(|byte| byte.is_ascii_graphic());
        valid.then(|| Self(SecretString::from(trimmed.to_string())))
    }

    /// Only for sending the key to CurseForge or removing it from text.
    pub(crate) fn expose(&self) -> &str {
        self.0.expose_secret()
    }

    /// Marked sensitive, so HTTP logging leaves it out.
    pub(super) fn header_value(&self) -> crate::Result<HeaderValue> {
        let mut value = HeaderValue::from_str(self.expose()).map_err(|_| {
            ErrorKind::InputError(
                "that API key can't be sent to CurseForge".to_string(),
            )
        })?;
        value.set_sensitive(true);
        Ok(value)
    }

    /// The last few characters, so people can tell their keys apart. Short keys show
    /// nothing, because a few characters would be too much of them.
    pub(super) fn hint(&self) -> String {
        let key = self.expose();
        let shown = if key.len() >= MIN_LENGTH_FOR_HINT {
            &key[key.len() - HINT_CHARACTERS..]
        } else {
            ""
        };
        format!("••••••••{shown}")
    }

    fn has_usual_start(&self) -> bool {
        self.expose().starts_with(USUAL_KEY_START)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeySource {
    User,
    /// Pawrinth's own key, built into the program.
    Pawrinth,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyCheck {
    Valid,
    Rejected,
    RateLimited,
    ServiceError,
    Unreachable,
    Malformed,
    /// CurseForge turned this computer away, whatever the key, for example after a burst
    /// of requests or from a blocked network.
    Blocked,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeyStatus {
    pub source: Option<KeySource>,
    pub hint: Option<String>,
    /// `None` when there is no key.
    pub check: Option<KeyCheck>,
    pub store_available: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeyOutcome {
    pub check: KeyCheck,
    pub saved: bool,
    /// Keys normally have the same start, so a rejected key without it was probably
    /// cut off while being copied.
    pub unusual_format: bool,
}

/// What CurseForge last said about the key, and when.
static VALIDITY: Mutex<Option<(KeyCheck, Instant)>> = Mutex::const_new(None);
const ASK_AGAIN_AFTER: Duration = Duration::from_secs(60);

fn store_error(action: &str) -> crate::Error {
    ErrorKind::InputError(format!(
        "your system's credential store couldn't {action} the key"
    ))
    .into()
}

fn credential(app_identifier: &str) -> keyring::Result<keyring::Entry> {
    keyring::Entry::new(app_identifier, CREDENTIAL_ACCOUNT)
}

fn read_credential(app_identifier: &str) -> keyring::Result<Option<String>> {
    match credential(app_identifier)?.get_password() {
        Ok(value) => Ok(Some(value)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(error),
    }
}

fn write_credential(app_identifier: &str, key: &str) -> keyring::Result<()> {
    credential(app_identifier)?.set_password(key)
}

fn delete_credential(app_identifier: &str) -> keyring::Result<()> {
    match credential(app_identifier)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(error),
    }
}

async fn app_identifier() -> crate::Result<String> {
    Ok(State::get().await?.directories.app_identifier.clone())
}

async fn read_stored() -> crate::Result<Option<ApiKey>> {
    let identifier = app_identifier().await?;
    let stored =
        tokio::task::spawn_blocking(move || read_credential(&identifier))
            .await
            .map_err(|_| store_error("read"))?
            .map_err(|_| store_error("read"))?;
    Ok(stored.and_then(|value| ApiKey::parse(&value)))
}

/// Someone's own saved key wins over Pawrinth's.
fn choose_key(
    stored: Option<ApiKey>,
    built_in: Option<ApiKey>,
) -> Option<(ApiKey, KeySource)> {
    stored
        .map(|key| (key, KeySource::User))
        .or_else(|| built_in.map(|key| (key, KeySource::Pawrinth)))
}

pub(crate) async fn resolve() -> Option<(ApiKey, KeySource)> {
    let stored = read_stored().await.unwrap_or_else(|_| {
        tracing::warn!(
            "Couldn't read the CurseForge key from the credential store"
        );
        None
    });
    choose_key(stored, built_in_key())
}

pub(super) fn classify_status(status: u16) -> KeyCheck {
    match status {
        200..=299 => KeyCheck::Valid,
        401 | 403 => KeyCheck::Rejected,
        429 => KeyCheck::RateLimited,
        _ => KeyCheck::ServiceError,
    }
}

/// Uses an endpoint that really checks the key, because some are open to anyone. CurseForge's
/// servers answer a bad key and a computer they're turning away with the same 403, so an
/// endpoint that needs no key tells the two apart.
async fn check_with_curseforge(key: &ApiKey) -> KeyCheck {
    let Ok(header) = key.header_value() else {
        return KeyCheck::Malformed;
    };
    let response = keyed_client()
        .get(format!("{}/games/{MINECRAFT_GAME_ID}", api_base()))
        .header("x-api-key", header)
        .timeout(CHECK_TIMEOUT)
        .send()
        .await;
    let check = match response {
        Ok(response) => classify_status(response.status().as_u16()),
        // The error's text can include request details, so it isn't kept.
        Err(_) => KeyCheck::Unreachable,
    };
    if check == KeyCheck::Rejected && !answers_without_a_key().await {
        return KeyCheck::Blocked;
    }
    check
}

async fn answers_without_a_key() -> bool {
    http_client()
        .get(format!("{}/minecraft/version", api_base()))
        .header("Accept", "application/json")
        .timeout(CHECK_TIMEOUT)
        .send()
        .await
        .is_ok_and(|response| response.status().is_success())
}

fn as_validity(check: KeyCheck) -> Option<bool> {
    match check {
        KeyCheck::Valid => Some(true),
        KeyCheck::Rejected => Some(false),
        _ => None,
    }
}

pub(super) async fn validity(key: &ApiKey) -> Option<bool> {
    as_validity(checked(key).await)
}

/// Asks CurseForge the first time, then remembers the answer.
async fn checked(key: &ApiKey) -> KeyCheck {
    let mut known = VALIDITY.lock().await;
    if let Some(check) = remembered(*known, Instant::now()) {
        return check;
    }
    let check = check_with_curseforge(key).await;
    *known = Some((check, Instant::now()));
    check
}

/// "Valid" is kept until the key changes. Anything else is only kept for a minute, so every
/// page doesn't wait for CurseForge again but a passing problem doesn't last.
fn remembered(
    known: Option<(KeyCheck, Instant)>,
    now: Instant,
) -> Option<KeyCheck> {
    match known? {
        (KeyCheck::Valid, _) => Some(KeyCheck::Valid),
        (check, at) if now.duration_since(at) < ASK_AGAIN_AFTER => Some(check),
        _ => None,
    }
}

/// CurseForge refused a request partway through, so it's asked about the key again, unless
/// that was done in the last minute: many requests are often refused at once.
pub(super) async fn check_after_refusal(key: &ApiKey) -> KeyCheck {
    let mut known = VALIDITY.lock().await;
    if let Some((check, at)) = *known
        && at.elapsed() < ASK_AGAIN_AFTER
    {
        return check;
    }
    let check = check_with_curseforge(key).await;
    *known = Some((check, Instant::now()));
    check
}

fn outcome(check: KeyCheck, saved: bool, key: Option<&ApiKey>) -> KeyOutcome {
    KeyOutcome {
        check,
        saved,
        unusual_format: key.is_some_and(|key| !key.has_usual_start()),
    }
}

pub async fn status() -> KeyStatus {
    let stored = read_stored().await;
    let store_available = stored.is_ok();
    let resolved = choose_key(stored.ok().flatten(), built_in_key());
    let Some((key, source)) = resolved else {
        return KeyStatus {
            source: None,
            hint: None,
            check: None,
            store_available,
        };
    };
    KeyStatus {
        source: Some(source),
        hint: (source == KeySource::User).then(|| key.hint()),
        check: Some(checked(&key).await),
        store_available,
    }
}

/// A key CurseForge definitely refuses isn't saved. One that can't be checked right
/// now is, so being offline doesn't lose it.
pub async fn save(raw: &str) -> crate::Result<KeyOutcome> {
    let Some(key) = ApiKey::parse(raw) else {
        return Ok(outcome(KeyCheck::Malformed, false, None));
    };
    let check = check_with_curseforge(&key).await;
    if check == KeyCheck::Rejected {
        return Ok(outcome(check, false, Some(&key)));
    }
    let identifier = app_identifier().await?;
    let stored = key.clone();
    tokio::task::spawn_blocking(move || {
        write_credential(&identifier, stored.expose())
    })
    .await
    .map_err(|_| store_error("save"))?
    .map_err(|_| store_error("save"))?;
    *VALIDITY.lock().await = Some((check, Instant::now()));
    Ok(outcome(check, true, Some(&key)))
}

/// Tests a key that was typed but not saved, or the current key when none is given.
pub async fn test(raw: Option<&str>) -> crate::Result<KeyOutcome> {
    if let Some(raw) = raw {
        let Some(key) = ApiKey::parse(raw) else {
            return Ok(outcome(KeyCheck::Malformed, false, None));
        };
        let check = check_with_curseforge(&key).await;
        return Ok(outcome(check, false, Some(&key)));
    }
    let Some((key, _)) = resolve().await else {
        return Err(ErrorKind::InputError(
            "there's no API key to test".to_string(),
        )
        .into());
    };
    let check = check_with_curseforge(&key).await;
    *VALIDITY.lock().await = Some((check, Instant::now()));
    Ok(outcome(check, false, Some(&key)))
}

pub async fn remove() -> crate::Result<()> {
    let identifier = app_identifier().await?;
    tokio::task::spawn_blocking(move || delete_credential(&identifier))
        .await
        .map_err(|_| store_error("remove"))?
        .map_err(|_| store_error("remove"))?;
    *VALIDITY.lock().await = None;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "$2a$10$exampleExampleExampleExampleExample";

    fn key() -> ApiKey {
        ApiKey::parse(EXAMPLE).unwrap()
    }

    #[test]
    fn an_unclear_key_check_is_kept_for_a_minute() {
        let now = Instant::now();
        let earlier = now.checked_sub(Duration::from_secs(120)).unwrap();
        assert_eq!(remembered(None, now), None);
        assert_eq!(
            remembered(Some((KeyCheck::Valid, earlier)), now),
            Some(KeyCheck::Valid)
        );
        for check in
            [KeyCheck::Rejected, KeyCheck::Blocked, KeyCheck::Unreachable]
        {
            assert_eq!(remembered(Some((check, now)), now), Some(check));
            assert_eq!(remembered(Some((check, earlier)), now), None);
        }
    }

    #[test]
    fn parsing_trims_copied_whitespace() {
        let parsed = ApiKey::parse(&format!("  {EXAMPLE}\n")).unwrap();
        assert_eq!(parsed.expose(), EXAMPLE);
    }

    #[test]
    fn parsing_refuses_what_cannot_be_a_key() {
        assert!(ApiKey::parse("").is_none());
        assert!(ApiKey::parse("   ").is_none());
        assert!(ApiKey::parse("two words").is_none());
        assert!(ApiKey::parse("line\nbreak").is_none());
        assert!(ApiKey::parse("naïve").is_none());
        assert!(ApiKey::parse(&"x".repeat(MAX_KEY_LENGTH + 1)).is_none());
        assert!(ApiKey::parse(&"x".repeat(MAX_KEY_LENGTH)).is_some());
    }

    #[test]
    fn debug_output_never_contains_the_key() {
        let printed = format!("{:?}", key());
        assert!(!printed.contains(EXAMPLE));
        assert!(!printed.contains("example"));
    }

    #[test]
    fn the_hint_shows_only_the_end_of_a_long_key() {
        let hint = key().hint();
        assert!(hint.ends_with("mple"));
        assert!(!hint.contains(&EXAMPLE[..8]));
        assert_eq!(hint.chars().filter(|c| c.is_ascii()).count(), 4);
    }

    #[test]
    fn the_hint_shows_nothing_of_a_short_key() {
        let hint = ApiKey::parse("short").unwrap().hint();
        assert!(hint.chars().all(|c| !c.is_ascii()));
    }

    #[test]
    fn the_header_is_marked_sensitive() {
        let header = key().header_value().unwrap();
        assert!(header.is_sensitive());
        assert!(!format!("{header:?}").contains("example"));
    }

    #[test]
    fn statuses_mean_the_right_things() {
        assert_eq!(classify_status(200), KeyCheck::Valid);
        assert_eq!(classify_status(401), KeyCheck::Rejected);
        assert_eq!(classify_status(403), KeyCheck::Rejected);
        assert_eq!(classify_status(429), KeyCheck::RateLimited);
        assert_eq!(classify_status(500), KeyCheck::ServiceError);
        assert_eq!(classify_status(503), KeyCheck::ServiceError);
    }

    #[test]
    fn only_a_definite_answer_is_remembered() {
        assert_eq!(as_validity(KeyCheck::Valid), Some(true));
        assert_eq!(as_validity(KeyCheck::Rejected), Some(false));
        assert_eq!(as_validity(KeyCheck::Unreachable), None);
        assert_eq!(as_validity(KeyCheck::RateLimited), None);
        assert_eq!(as_validity(KeyCheck::ServiceError), None);
        assert_eq!(as_validity(KeyCheck::Blocked), None);
    }

    #[test]
    fn a_saved_key_wins_over_pawrinths_key() {
        let saved = ApiKey::parse("saved").unwrap();
        let built_in = ApiKey::parse("built-in").unwrap();
        let (chosen, source) =
            choose_key(Some(saved), Some(built_in.clone())).unwrap();
        assert_eq!(chosen.expose(), "saved");
        assert_eq!(source, KeySource::User);

        let (chosen, source) = choose_key(None, Some(built_in)).unwrap();
        assert_eq!(chosen.expose(), "built-in");
        assert_eq!(source, KeySource::Pawrinth);

        assert!(choose_key(None, None).is_none());
    }

    #[test]
    fn the_masked_key_isnt_plain_text_and_unmasks_exactly() {
        let masked: Vec<u8> = EXAMPLE
            .bytes()
            .enumerate()
            .map(|(index, byte)| byte ^ mask_byte(index))
            .collect();
        assert!(!String::from_utf8_lossy(&masked).contains("xample"));
        assert_eq!(unmask(&masked).unwrap().expose(), EXAMPLE);
        assert_eq!(
            built_in_key()
                .map(|key| key.expose().to_string())
                .as_deref(),
            BUILT_IN_KEY.map(str::trim)
        );
    }

    /// A local stand-in for CurseForge that refuses the key, and answers the endpoint that
    /// needs none with `open_status`.
    async fn refusing_server(open_status: u16) -> String {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener =
            tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}/v1", listener.local_addr().unwrap());
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let mut request = vec![0; 4096];
                let read = stream.read(&mut request).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&request[..read]);
                let status =
                    if request.starts_with("GET /v1/minecraft/version ") {
                        open_status
                    } else {
                        403
                    };
                let reply = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
                let _ = stream.write_all(reply.as_bytes()).await;
            }
        });
        base
    }

    #[tokio::test]
    async fn a_403_is_only_a_rejected_key_when_curseforge_answers_without_one()
    {
        crate::install_crypto_provider();
        for (open_status, expected) in
            [(200, KeyCheck::Rejected), (403, KeyCheck::Blocked)]
        {
            let base = refusing_server(open_status).await;
            // SAFETY: nextest runs each test in its own process, and nothing else here
            // reads the variable at the same time.
            unsafe { std::env::set_var("PAWRINTH_CURSEFORGE_API_BASE", base) };
            assert_eq!(check_with_curseforge(&key()).await, expected);
        }
    }

    #[test]
    fn a_cut_off_key_is_flagged_only_when_its_start_is_missing() {
        assert!(
            !outcome(KeyCheck::Rejected, false, Some(&key())).unusual_format
        );
        let cut_off = ApiKey::parse("exampleExampleExample").unwrap();
        assert!(
            outcome(KeyCheck::Rejected, false, Some(&cut_off)).unusual_format
        );
    }

    /// Uses real launcher state and the real Windows Credential Manager.
    #[cfg(windows)]
    #[tokio::test]
    async fn support_reports_never_contain_the_saved_key() {
        let root = tempfile::tempdir().unwrap();
        crate::install_crypto_provider();
        // SAFETY: set before any other thread in this test process reads it.
        unsafe {
            std::env::set_var("THESEUS_CONFIG_DIR", root.path());
        }
        let identifier =
            format!("com.pawmerized.pawrinth.tests-{}", std::process::id());
        State::init(identifier.clone()).await.unwrap();
        let state = State::get().await.unwrap();
        write_credential(&identifier, EXAMPLE).unwrap();

        let report = crate::util::redactions::censor_support_text(
            format!("the request failed using {EXAMPLE} just now"),
            &state.pool,
        )
        .await;
        delete_credential(&identifier).unwrap();

        let report = report.unwrap();
        assert!(!report.contains(EXAMPLE));
        assert!(report.contains("{CURSEFORGE_API_KEY}"));
    }

    /// Goes through the real Windows Credential Manager, under a name of its own.
    #[cfg(windows)]
    #[test]
    fn the_windows_credential_store_keeps_replaces_and_removes_a_key() {
        let identifier = format!("pawrinth-test-{}", std::process::id());
        assert_eq!(read_credential(&identifier).unwrap(), None);

        write_credential(&identifier, "first").unwrap();
        assert_eq!(read_credential(&identifier).unwrap().unwrap(), "first");

        write_credential(&identifier, "second").unwrap();
        assert_eq!(read_credential(&identifier).unwrap().unwrap(), "second");

        delete_credential(&identifier).unwrap();
        assert_eq!(read_credential(&identifier).unwrap(), None);

        delete_credential(&identifier).unwrap();
    }
}
