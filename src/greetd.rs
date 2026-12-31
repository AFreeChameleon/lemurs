//! Greeter mode: when greetd starts us, it does the PAM and session work.
//!
//! greetd sets `GREETD_SOCK` for its greeter. If the variable is missing, lemurs works as before.
use std::env;
use std::os::unix::net::UnixStream;

use greetd_ipc::{codec::SyncCodec, AuthMessageType, Request, Response};
use log::{error, info, warn};

use crate::auth::AuthenticationError;
use crate::config::Config;
use crate::post_login::PostLoginEnvironment;
use crate::{Hooks, StartSessionError};

pub fn is_greeter() -> bool {
    env::var_os("GREETD_SOCK").is_some()
}

fn send(stream: &mut UnixStream, request: Request) -> Result<Response, StartSessionError> {
    request
        .write_to(stream)
        .and_then(|_| Response::read_from(stream))
        .map_err(|err| {
            error!("Lost contact with greetd. Reason: {err}");
            StartSessionError::ForkFailed
        })
}

/// greetd passes this string to `sh`, so `Exec` lines with arguments work.
fn session_command(environment: &PostLoginEnvironment) -> String {
    match environment {
        PostLoginEnvironment::X { xinitrc_path } => format!("startx /usr/bin/env {xinitrc_path}"),
        PostLoginEnvironment::Wayland { script_path } => script_path.clone(),
        PostLoginEnvironment::Shell => "\"$SHELL\" -l".to_string(),
    }
}

/// Log in through greetd. On success this never returns: greetd starts the desktop once we exit.
pub fn start_session(
    username: &str,
    password: &str,
    environment: &PostLoginEnvironment,
    hooks: &Hooks<'_>,
    _config: &Config,
) -> Result<(), StartSessionError> {
    if let Some(hook) = hooks.pre_validate {
        hook();
    }
    if let Some(hook) = hooks.pre_auth {
        hook();
    }

    let mut stream = env::var_os("GREETD_SOCK")
        .and_then(|path| UnixStream::connect(path).ok())
        .ok_or_else(|| {
            error!("Failed to connect to greetd");
            StartSessionError::ForkFailed
        })?;

    let mut password = Some(password.to_string());
    let mut response = send(
        &mut stream,
        Request::CreateSession {
            username: username.to_string(),
        },
    )?;

    loop {
        let answer = match response {
            Response::Success => break,
            Response::Error { description, .. } => {
                info!("Authentication failed for '{username}'. Reason: {description}");
                let _ = send(&mut stream, Request::CancelSession);
                return Err(AuthenticationError::AccountValidation.into());
            }
            Response::AuthMessage {
                auth_message_type,
                auth_message,
            } => match auth_message_type {
                AuthMessageType::Info | AuthMessageType::Error => {
                    info!("PAM says: {auth_message}");
                    None
                }
                AuthMessageType::Secret if password.is_some() => password.take(),
                _ => {
                    warn!("Unsupported extra login prompt: {auth_message}");
                    let _ = send(&mut stream, Request::CancelSession);
                    return Err(AuthenticationError::AccountValidation.into());
                }
            },
        };
        response = send(
            &mut stream,
            Request::PostAuthMessageResponse { response: answer },
        )?;
    }

    if let Some(hook) = hooks.pre_environment {
        hook();
    }

    let request = Request::StartSession {
        cmd: vec![session_command(environment)],
        env: vec![format!("XDG_SESSION_TYPE={}", environment.to_xdg_type())],
    };
    match send(&mut stream, request)? {
        Response::Success => {
            info!("Session handed to greetd. Exiting.");
            std::process::exit(0);
        }
        other => {
            error!("greetd could not start the session: {other:?}");
            let _ = send(&mut stream, Request::CancelSession);
            Err(StartSessionError::ForkFailed)
        }
    }
}
