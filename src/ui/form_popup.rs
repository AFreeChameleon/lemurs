use log::{error, info};
use ratatui::layout::Direction;
use ratatui::widgets::Clear;
use std::sync::{Arc, Mutex, MutexGuard};
use super::chunks::Chunks;

use crate::config::{Config, FocusBehaviour, SwitcherVisibility, get_color};
use crate::info_caching::{get_cached_information, set_cache};
use crate::post_login::PostLoginEnvironment;
use crate::ui::switcher::{SwitcherItem, SwitcherWidget};
use ratatui::{
    Frame, buffer::Buffer, layout::{Alignment, Constraint, Layout, Rect}, style::{Color, Style}, text::{Line, Span, Text}, widgets::{Block, Borders, Paragraph, Wrap},
};

use crate::ui::input_field::{InputFieldDisplayType, InputFieldWidget};

/// All the different modes for input
#[derive(Clone, Copy)]
pub enum InputMode {
    /// Using the env switcher widget
    Switcher,

    /// Typing within the Username input field
    Username,

    /// Typing within the Password input field
    Password,

    /// Nothing selected
    Normal,
}

impl InputMode {
    /// Move to the next mode
    fn next(&mut self, skip_switcher: bool) {
        use InputMode::*;

        *self = match self {
            Normal => {
                if skip_switcher {
                    Username
                } else {
                    Switcher
                }
            }
            Switcher => Username,
            Username => Password,
            Password => Password,
        }
    }

    /// Move to the previous mode
    fn prev(&mut self, skip_switcher: bool) {
        use InputMode::*;

        *self = match self {
            Normal => Normal,
            Switcher => Normal,
            Username => {
                if skip_switcher {
                    Normal
                } else {
                    Switcher
                }
            }
            Password => Username,
        }
    }
}

#[derive(Clone)]
struct LoginFormInputMode(Arc<Mutex<InputMode>>);

impl LoginFormInputMode {
    fn new(mode: InputMode) -> Self {
        Self(Arc::new(Mutex::new(mode)))
    }

    fn get_guard(&self) -> MutexGuard<'_, InputMode> {
        let Self(mutex) = self;

        match mutex.lock() {
            Ok(guard) => guard,
            Err(err) => {
                error!("Lock failed. Reason: {}", err);
                std::process::exit(1);
            }
        }
    }

    fn get(&self) -> InputMode {
        *self.get_guard()
    }

    pub fn prev(&self, skip_switcher: bool) {
        self.get_guard().prev(skip_switcher)
    }
    fn next(&self, skip_switcher: bool) {
        self.get_guard().next(skip_switcher)
    }
    fn set(&self, mode: InputMode) {
        *self.get_guard() = mode;
    }
}

#[derive(Clone)]
pub struct FormPopupWidget {
    pub username: Arc<Mutex<InputFieldWidget>>,
    pub password: Arc<Mutex<InputFieldWidget>>,
    pub environment: Arc<Mutex<SwitcherWidget<PostLoginEnvironment>>>,

    pub input_mode: Option<LoginFormInputMode>,
    config: Config
}

impl FormPopupWidget {
    pub fn new(config: Config) -> Self {
        Self {
            config: config.clone(),
            username: Arc::new(Mutex::new(InputFieldWidget::new(
                InputFieldDisplayType::Echo,
                config.username_field.style.clone(),
                String::default(),
            ))),
            password: Arc::new(Mutex::new(InputFieldWidget::new(
                InputFieldDisplayType::Replace(
                    config
                        .password_field
                        .content_replacement_character
                        .to_string(),
                ),
                config.password_field.style.clone(),
                String::default(),
            ))),
            environment: Arc::new(Mutex::new(SwitcherWidget::new(
                crate::post_login::get_envs(&config)
                .into_iter()
                .map(|(title, content)| SwitcherItem::new(title, content))
                .collect(),
                config.environment_switcher.clone(),
            ))),
            input_mode: None
        }
    }

    pub fn load_input_mode(&mut self) {
        self.input_mode = Some(LoginFormInputMode::new(match self.config.focus_behaviour {
            FocusBehaviour::FirstNonCached => match (
                self.config.username_field.remember && !self.get_username().is_empty()
            ) {
                (true) => InputMode::Username,
                _ => {
                    if self.config.environment_switcher.switcher_visibility
                        == SwitcherVisibility::Visible
                    {
                        InputMode::Switcher
                    } else {
                        InputMode::Username
                    }
                }
            },
            FocusBehaviour::NoFocus => InputMode::Normal,
            FocusBehaviour::Environment => InputMode::Switcher,
            FocusBehaviour::Username => InputMode::Username,
            FocusBehaviour::Password => InputMode::Password,
        }));
    }
    
    pub fn render(&self, frame: &mut Frame, chunks: &Chunks) {
        if self.input_mode.is_none() {
            error!("load_input_mode has not been ran yet.");
        }
        let modal_width = 60;
        let modal_height = 30;
        let center_x = frame.area().width / 2;
        let center_y = frame.area().height / 2;
        let start_x = center_x - modal_width / 2;
        let start_y = center_y - modal_height / 2;

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(self.primary_style())
            .style(self.background_style());

        let area = Rect::new(start_x, start_y, modal_width, modal_height);
        // let area = Rect::new(0, 0, modal_width, modal_height);
        frame.render_widget(Clear, area);
        frame.render_widget(block, area);

        let controls_layout = Layout::vertical([
            Constraint::Length(2),
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(3),
        ]).spacing(1);
        let [_, mut environment_area, mut username_area, mut password_area] = area.layout(&controls_layout);

        self.add_x_padding(&mut environment_area, 4);
        self.add_x_padding(&mut username_area, 4);
        self.add_x_padding(&mut password_area, 4);

        self.environment
            .lock()
            .unwrap_or_else(|err| {
                error!("Failed to lock post-login environment. Reason: {}", err);
                std::process::exit(1);
            })
            .render(
                frame,
                environment_area,
                matches!(self.input_mode.as_ref().unwrap().get(), InputMode::Switcher),
            );
        self.username
            .lock()
            .unwrap_or_else(|err| {
                error!("Failed to lock username. Reason: {}", err);
                std::process::exit(1);
            })
            .render(
                frame,
                username_area,
                matches!(self.input_mode.as_ref().unwrap().get(), InputMode::Username),
            );
        self.password
            .lock()
            .unwrap_or_else(|err| {
                error!("Failed to lock password. Reason: {}", err);
                std::process::exit(1);
            })
            .render(
                frame,
                password_area,
                matches!(self.input_mode.as_ref().unwrap().get(), InputMode::Password),
            );
    }

    fn add_x_padding(&self, area: &mut Rect, x_padding: u16) {
        area.x += x_padding;
        area.width -= x_padding * 2;
    }

    pub fn username_guard(&self) -> MutexGuard<'_, InputFieldWidget> {
        match self.username.lock() {
            Ok(guard) => guard,
            Err(err) => {
                error!("Lock failed. Reason: {}", err);
                std::process::exit(1);
            }
        }
    }
    pub fn password_guard(&self) -> MutexGuard<'_, InputFieldWidget> {
        match self.password.lock() {
            Ok(guard) => guard,
            Err(err) => {
                error!("Lock failed. Reason: {}", err);
                std::process::exit(1);
            }
        }
    }
    pub fn environment_guard(&self) -> MutexGuard<'_, SwitcherWidget<PostLoginEnvironment>> {
        match self.environment.lock() {
            Ok(guard) => guard,
            Err(err) => {
                error!("Lock failed. Reason: {}", err);
                std::process::exit(1);
            }
        }
    }


    pub fn get_username(&self) -> String {
        self.username_guard().get_content()
    }
    pub fn set_username(&self, content: &str) {
        self.username_guard().set_content(content)
    }
    pub fn get_environment(&self) -> Option<(String, PostLoginEnvironment)> {
        self.environment_guard()
            .selected()
            .map(|s| (s.title.clone(), s.content.clone()))
    }

    pub fn environment_try_select(&self, title: &str) {
        self.environment_guard().try_select(title);
    }
    pub fn get_password(&self) -> String {
        self.password_guard().get_content()
    }
    pub fn clear_password(&self) {
        self.password_guard().clear()
    }
    pub fn get_input_mode(&self) -> InputMode {
        self.input_mode.as_ref().unwrap().get()
    }

    pub fn set_input_mode(&mut self, mode: InputMode) {
        if self.input_mode.is_none() {
            error!("Input mode hasn't been set yet");
            std::process::exit(1);
        }
        self.input_mode.as_mut().unwrap().set(mode);
    }

    pub fn prev_input_mode(&mut self, skip_switcher: bool) {
        if self.input_mode.is_none() {
            error!("Input mode hasn't been set yet");
            std::process::exit(1);
        }
        self.input_mode.as_mut().unwrap().prev(skip_switcher);
    }

    pub fn next_input_mode(&mut self, skip_switcher: bool) {
        if self.input_mode.is_none() {
            error!("Input mode hasn't been set yet");
            std::process::exit(1);
        }
        self.input_mode.as_mut().unwrap().next(skip_switcher);
    }

    pub fn set_cache(&self) {
        let env_remember = self.config.environment_switcher.remember;
        let username_remember = self.config.username_field.remember;

        if !env_remember && !username_remember {
            info!("Nothing to cache.");
            return;
        }

        let selected_env = if self.config.environment_switcher.remember {
            self.get_environment().map(|(title, _)| title)
        } else {
            None
        };
        let username = self
            .config
            .username_field
            .remember
            .then_some(self.get_username());

        info!("Setting cached information");
        set_cache(selected_env.as_deref(), username.as_deref(), &self.config);
    }

    pub fn load_cache(&self) {
        let env_remember = self.config.environment_switcher.remember;
        let username_remember = self.config.username_field.remember;

        let cached = get_cached_information(&self.config);

        if username_remember {
            if let Some(username) = cached.username() {
                info!("Loading username '{}' from cache", username);
                self.set_username(username);
            }
        }
        if env_remember {
            if let Some(env) = cached.environment() {
                info!("Loading environment '{}' from cache", env);
                self.environment_try_select(env);
            }
        }
    }

    fn background_style(&self) -> Style {
        Style::default().bg(get_color(&self.config.background.style.color))
    }
    fn primary_style(&self) -> Style {
        Style::default().fg(get_color("#E8232E"))
    }
}
