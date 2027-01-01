use log::{error, info, warn};
use ratatui::layout::Constraint;
use ratatui::widgets::{Block, Paragraph};

use std::io;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use crate::{Hooks, StartSessionError, start_session};
use crate::config::{Config, FocusBehaviour, SwitcherVisibility};
use crate::info_caching::{get_cached_information, set_cache};
use crate::ui::form_popup::FormPopupWidget;
use status_message::StatusMessage;

use crossterm::cursor::MoveTo;
use crossterm::event::{self, Event, KeyCode, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::{backend::Backend, Frame, Terminal};

mod form_popup;
mod background;
mod chunks;
mod input_field;
mod key_menu;
mod status_message;
mod switcher;

use chunks::Chunks;
use input_field::{InputFieldDisplayType, InputFieldWidget};
use key_menu::KeyMenuWidget;
use form_popup::InputMode;
use status_message::{ErrorStatusMessage, InfoStatusMessage};
use switcher::{SwitcherItem, SwitcherWidget};

use self::background::BackgroundWidget;


#[derive(Clone)]
struct LoginFormStatusMessage(Arc<Mutex<Option<StatusMessage>>>);

impl LoginFormStatusMessage {
    fn new() -> Self {
        Self(Arc::new(Mutex::new(None)))
    }

    fn get_guard(&self) -> MutexGuard<'_, Option<StatusMessage>> {
        let Self(mutex) = self;

        match mutex.lock() {
            Ok(guard) => guard,
            Err(err) => {
                error!("Lock failed. Reason: {}", err);
                std::process::exit(1);
            }
        }
    }

    fn get(&self) -> Option<StatusMessage> {
        self.get_guard().clone()
    }

    fn clear(&self) {
        *self.get_guard() = None;
    }
    fn set(&self, msg: impl Into<StatusMessage>) {
        *self.get_guard() = Some(msg.into());
    }
}


enum UIThreadRequest {
    Redraw,
    DisableTui,
    EnableTui,
    StopDrawing,
}

#[derive(Clone)]
struct Widgets {
    background: BackgroundWidget,
    key_menu: KeyMenuWidget,
    form_popup: FormPopupWidget
}

impl Widgets {
}

/// App holds the state of the application
#[derive(Clone)]
pub struct LoginForm {
    /// Whether the application is running in preview mode
    preview: bool,

    widgets: Widgets,

    /// The configuration for the app
    config: Config,
}

impl LoginForm {
    pub fn new(config: Config, preview: bool) -> LoginForm {
        LoginForm {
            preview,
            widgets: Widgets {
                background: BackgroundWidget::new(config.background.clone()),
                key_menu: KeyMenuWidget::new(
                    config.power_controls.clone(),
                    config.environment_switcher.clone(),
                    config.system_shell.clone(),
                ),
                form_popup: FormPopupWidget::new(config.clone()),
            },
            config,
        }
    }

    pub fn run(mut self, terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> io::Result<()> {
        let status_message = LoginFormStatusMessage::new();
        let background = self.widgets.background.clone();
        let key_menu = self.widgets.key_menu.clone();
        let form_popup = self.widgets.form_popup.clone();
        form_popup.load_cache();

        let draw_action = terminal.draw(|f| {
            let layout = Chunks::new::<CrosstermBackend<io::Stdout>>(f);
            login_form_render::<CrosstermBackend<io::Stdout>>(
                f,
                layout,
                background.clone(),
                key_menu.clone(),
                form_popup.clone(),
                status_message.get(),
            );
        });

        if let Err(err) = draw_action {
            error!("Failed to draw. Reason: {}", err);
            std::process::exit(1);
        }

        let event_status_message = status_message.clone();
        let mut form_popup_clone = form_popup.clone();

        let (req_send_channel, req_recv_channel) = channel();
        std::thread::spawn(move || {
            let mut switcher_hidden = self
                .widgets
                .form_popup
                .environment
                .lock()
                .expect("Failed to grab environment lock")
                .hidden();

            let status_message = event_status_message;

            let send_ui_request = |request: UIThreadRequest| match req_send_channel.send(request) {
                Ok(_) => {}
                Err(err) => warn!("Failed to send UI request. Reason: {}", err),
            };

            let form_popup_for_hooks = self.widgets.form_popup.clone();
            let pre_auth = || {
                form_popup_for_hooks.clear_password();

                status_message.set(InfoStatusMessage::Authenticating);
                send_ui_request(UIThreadRequest::Redraw);
            };
            let pre_environment = || {
                // Remember username and environment for next time
                form_popup_for_hooks.set_cache();

                status_message.set(InfoStatusMessage::LoggingIn);
                send_ui_request(UIThreadRequest::Redraw);

                // Disable the rendering of the login manager
                send_ui_request(UIThreadRequest::DisableTui);
            };
            let pre_return = || {
                // Enable the rendering of the login manager
                send_ui_request(UIThreadRequest::EnableTui);

                status_message.clear();
                send_ui_request(UIThreadRequest::Redraw);
            };

            let hooks = Hooks {
                pre_validate: None,
                pre_auth: Some(&pre_auth),
                pre_environment: Some(&pre_environment),
                pre_wait: None,
                pre_return: Some(&pre_return),
            };

            loop {
                if let Ok(Event::Key(key)) = event::read() {
                    match (key.code, form_popup_clone.get_input_mode(), key.modifiers) {
                        (KeyCode::Enter, InputMode::Password, _) => {
                            if self.preview {
                                // This is only for demonstration purposes
                                status_message.set(InfoStatusMessage::Authenticating);
                                send_ui_request(UIThreadRequest::Redraw);
                                std::thread::sleep(Duration::from_secs(2));

                                status_message.set(InfoStatusMessage::LoggingIn);
                                send_ui_request(UIThreadRequest::Redraw);
                                std::thread::sleep(Duration::from_secs(2));

                                status_message.clear();
                                send_ui_request(UIThreadRequest::Redraw);
                            } else {
                                let environment =
                                    self.widgets.form_popup.get_environment().map(|(_, content)| content);
                                let username = self.widgets.form_popup.get_username();
                                let password = self.widgets.form_popup.get_password();
                                let config = self.config.clone();

                                let Some(post_login_env) = environment else {
                                    status_message.set(ErrorStatusMessage::NoGraphicalEnvironment);
                                    send_ui_request(UIThreadRequest::Redraw);
                                    continue;
                                };

                                match start_session(
                                    &username,
                                    &password,
                                    &post_login_env,
                                    &hooks,
                                    &config,
                                ) {
                                    Ok(()) => {}
                                    Err(StartSessionError::AuthenticationError(err)) => {
                                        status_message
                                            .set(ErrorStatusMessage::AuthenticationError(err));
                                        send_ui_request(UIThreadRequest::Redraw);
                                    }
                                    Err(StartSessionError::ForkFailed) => {
                                        error!("Failed to fork session child process");
                                        send_ui_request(UIThreadRequest::EnableTui);

                                        status_message
                                            .set(ErrorStatusMessage::FailedGraphicalEnvironment);
                                        send_ui_request(UIThreadRequest::Redraw);
                                    }
                                }
                            }
                        }
                        // On the TTY, it triggers the ALT key for some reason.
                        (KeyCode::Up | KeyCode::BackTab, _, _)
                        | (KeyCode::Tab, _, KeyModifiers::ALT | KeyModifiers::SHIFT)
                        | (KeyCode::Char('p'), _, KeyModifiers::CONTROL) => {
                            form_popup_clone.prev_input_mode(switcher_hidden);
                        }

                        (KeyCode::Enter | KeyCode::Down | KeyCode::Tab, _, _)
                        | (KeyCode::Char('n'), _, KeyModifiers::CONTROL) => {
                            form_popup_clone.next_input_mode(switcher_hidden);
                        }

                        (KeyCode::Esc, _, _) => {
                            form_popup_clone.set_input_mode(InputMode::Hidden);
                            // if self.config.environment_switcher.switcher_visibility == SwitcherVisibility::Hidden {
                            //     form_popup_clone.set_input_mode(InputMode::Username);
                            // } else {
                            //     form_popup_clone.set_input_mode(InputMode::Switcher);
                            // }
                        }

                        (KeyCode::F(_), _, _) => {
                            self.widgets.key_menu.key_press(key.code);
                            self.widgets.form_popup.environment_guard().key_press(key.code);

                            switcher_hidden = self
                                .widgets
                                .form_popup
                                .environment
                                .lock()
                                .expect("Failed to grab lock")
                                .hidden();

                            if matches!(form_popup_clone.get_input_mode(), InputMode::Switcher) && switcher_hidden {
                                form_popup_clone.next_input_mode(true);
                            }
                        }

                        // For the different input modes the key should be passed to the corresponding
                        // widget.
                        (k, mode, modifiers) => {
                            let status_message_opt = match mode {
                                InputMode::Switcher => {
                                    self.widgets.form_popup.environment_guard().key_press(k)
                                }
                                InputMode::Username => {
                                    self.widgets.form_popup.username_guard().key_press(k, modifiers)
                                }
                                InputMode::Password => {
                                    self.widgets.form_popup.password_guard().key_press(k, modifiers)
                                }
                                InputMode::Hidden => {
                                    let cached = get_cached_information(&self.config);
                                    if cached.username().is_some() && cached.environment().is_some() {
                                        self.widgets.form_popup.set_input_mode(InputMode::Password);
                                    } else {
                                        self.widgets.form_popup.next_input_mode(switcher_hidden);
                                    }
                                    None
                                },
                            };

                            // We don't wanna clear any existing error messages
                            if let Some(status_msg) = status_message_opt {
                                status_message.set(status_msg);
                            }
                        }
                    };
                }

                send_ui_request(UIThreadRequest::Redraw);
            }
        });

        // Start the UI thread. This actually draws to the screen.
        //
        // This blocks until we actually call StopDrawing
        while let Ok(request) = req_recv_channel.recv() {
            match request {
                UIThreadRequest::Redraw => {
                    let draw_action = terminal.draw(|f| {
                        let layout = Chunks::new::<CrosstermBackend<io::Stdout>>(f);
                        login_form_render::<CrosstermBackend<io::Stdout>>(
                            f,
                            layout,
                            background.clone(),
                            key_menu.clone(),
                            form_popup.clone(),
                            status_message.get(),
                        );
                    });

                    if let Err(err) = draw_action {
                        warn!("Failed to draw to screen. Reason: {err}");
                    }
                }
                UIThreadRequest::DisableTui => {
                    disable_raw_mode()?;
                    execute!(
                        terminal.backend_mut(),
                        LeaveAlternateScreen,
                        Clear(ClearType::All),
                        MoveTo(0, 0)
                    )?;
                    terminal.show_cursor()?;
                }
                UIThreadRequest::EnableTui => {
                    enable_raw_mode()?;
                    let mut stdout = io::stdout();
                    execute!(stdout, EnterAlternateScreen)?;
                    terminal.clear()?;
                }
                _ => break,
            }
        }

        Ok(())
    }
}


#[allow(clippy::too_many_arguments)]
fn login_form_render<B: Backend>(
    frame: &mut Frame,
    chunks: Chunks,
    background: BackgroundWidget,
    key_menu: KeyMenuWidget,
    form_popup: FormPopupWidget,
    status_message: Option<StatusMessage>,
) {
    background.render(frame);
    key_menu.render(frame, chunks.key_menu);
    form_popup.render(frame, status_message);
}
