use ratatui::{
    style::Style,
    widgets::{Block, Borders},
    Frame,
};

use crate::config::{get_color, BackgroundConfig};

#[derive(Clone)]
pub struct BackgroundWidget {
    config: BackgroundConfig,
}

impl BackgroundWidget {
    pub fn new(config: BackgroundConfig) -> Self {
        Self { config }
    }

    pub fn render(&self, frame: &mut Frame<impl ratatui::backend::Backend>) {
        if !self.config.show_background {
            return;
        }
        let block = Block::default().style(self.background_style());

        let bounding_box = frame.size();
        self.create_background_pattern(bounding_box.area());

        let block = if self.config.style.show_border {
            block
                .borders(Borders::ALL)
                .border_style(self.border_style())
        } else {
            block
        };

        frame.render_widget(block, bounding_box);
    }

    fn create_background_pattern(&self, area: u16) -> String {
        let mut pattern = String::new();
        let mut dot_counter = 2;
        let mut colon_counter = 3;
        loop {
            if pattern.len() >= area.into() {
                break;
            }
            if dot_counter > 0 {
                dot_counter -= 1;
                pattern.push('.');
                continue;
            }
            if dot_counter == 0 && colon_counter > 0 {
                colon_counter -= 1;
                pattern.push(':');
                continue;
            }
            dot_counter = 2;
            colon_counter = 3;
        }
        return pattern;
    }

    fn background_style(&self) -> Style {
        Style::default().bg(get_color(&self.config.style.color))
    }
    fn border_style(&self) -> Style {
        Style::default().fg(get_color(&self.config.style.border_color))
    }
}
