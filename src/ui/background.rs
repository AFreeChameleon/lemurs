use ratatui::{
    Frame, layout::{Alignment, Constraint, Rect}, style::{Color, Style}, text::{Line, Span, Text}, widgets::{Block, Borders, Paragraph, Wrap},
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

    pub fn render(&self, frame: &mut Frame) {
        if !self.config.show_background {
            return;
        }
        let block = Block::default().style(self.background_style());

        let bounding_box = frame.area();
        let pattern = self.create_background_pattern(bounding_box);

        let block = if self.config.style.show_border {
            block
                .borders(Borders::ALL)
                .border_style(self.border_style())
        } else {
            block
        };

        frame.render_widget(
            Paragraph::new(Text::from(pattern)).alignment(Alignment::Left).block(block),
            bounding_box
        );
        let samurai = Text::from(self.create_samurai());
        let constraints = (Constraint::Length(samurai.width() as u16), Constraint::Length(samurai.height() as u16));
        frame.render_widget(samurai, frame.area().centered(constraints.0, constraints.1));
    }

    pub fn center(area: Rect, horizontal: Constraint, vertical: Constraint) -> Rect {
        area.centered(horizontal, vertical)
    }

    fn create_background_pattern(&self, bounding_box: Rect) -> String {
        let columns = bounding_box.width;
        let rows = bounding_box.height;
        let mut pattern = String::new();
        let mut dot_counter = 2;
        let mut colon_counter = 3;
        let mut line_count;
        for _ in 0..rows {
            line_count = 0;
            'inner: loop {
                if line_count >= columns.into() {
                    pattern.push('\n');
                    dot_counter = 2;
                    colon_counter = 3;
                    break 'inner;
                }
                if dot_counter > 0 {
                    dot_counter -= 1;
                    pattern.push('⠤');
                    line_count += 1;
                    continue 'inner;
                }
                if dot_counter == 0 && colon_counter > 0 {
                    colon_counter -= 1;
                    pattern.push('⠶');
                    line_count += 1;
                    continue 'inner;
                }
                dot_counter = 2;
                colon_counter = 3;
            }
        }
    
        return pattern;
    }

    fn create_samurai(&self) -> Text<'_> {
        let primary = Style::default().fg(get_color("#E8232E"));
        let secondary = Style::default().fg(get_color("#FFFFFF"));
        let lines = Text::from(vec![
            Line::from(Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣠⠆⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⡀", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣠⠆⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⡀", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣀⣤⣤⡶⠛⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢠⣷", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣠⣾⣿⡿⠋⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣆⠀⠀⠀⠀⠀⠀⠀⣠⣿⠏", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢰⣿⣿⡿⠁⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣿⠀⠀⠀⠀⠀⠀⣼⠟⠁", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣿⣿⣿⡇⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢠⣾⠏⠀⠀⠀⠀⠀⠀⠏", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⣄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⠀⢀⠊⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢰⣿⣿⣿⣿⣀⠀⣠⠀⠀⠀⠀⠀⠀⠀⢀⠟⠋", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⣿⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⣾⠀⠈⠀⠀⠀⠀⠀⠀⠀⢠⠀⠀⠀⠀⠀⢸⣿⣿⣿⣿⣿⣿⣿⠀⠀⠀⠀⡀", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⣿⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠰⣿⠀⠀⠀⠀⠀⠀⠀⠀⠀⠸⡀⠀⠀⠀⠀⢸⣿⣿⣿⣿⣿⣿⣿⣷⣤⣤⣾⠇⠀⠀⠀⠀⠀⠀⠀⠀⡄", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⢿⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢿⣇⠀⠀⠀⠀⠀⠀⠀⠀⠀⣷⣄⠀⠀⢀⣾⣿⣿⣿⣿⣿⣿⣿⡿⠋⠙⡟⠀⠀⠀⠀⢀⠆⠀⠀⠠⠃", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⠈⠃⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠸⣿⣧⡀⠀⠀⠀⠀⣄⣀⣰⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠁⠀⠀⠀⠀⠀⠀⢀⣿⡄⠀⠀⠂⠀⠀⢠⠀⠀⠀⠀⠀⠀⡀", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢢⡀⠀⠀⠀⠀⠀⠹⣿⣷⠀⠀⠀⠀⢸⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠃⢀⡄⠀⠀⠀⠀⠀⣼⣿⣿⡄⠀⠀⠀⠀⢸⣧⠀⠀⠀⠀⢠⣇", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⠀⠀⠀⠀⠙⠂⠀⠀⠀⠀⠀⢹⣿⡇⠀⠀⠀⣸⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣤⣾⣇⠀⠀⠀⣠⣾⣿⣿⣿⡇⠀⠀⠀⣴⣿⣿⠀⠀⠀⠀⠀⣿⡀", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠳⣄⠀⠀⠀⠀⠀⠀⠀⠀⠀⢸⣿⣇⣰⡆⢠⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠀⠀⠀⢀⣿⡿⠃⠀⠀⠀⠀⠀⢹⣇", primary)),
            Line::from(Span::styled("⢀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠙⣷⣄⠀⠀⠀⠀⠀⠀⠀⠸⣿⣿⣿⣡⣿⣿⣿⣿⣿⣿⣿⣿⣿⡟⠹⣿⣿⡿⠟⠁⢹⣿⣿⣿⣿⣿⢻⣿⣿⣿⣿⠀⠀⠀⡜⠋⠀⠀⣰⠀⠀⠀⠀⠈⡿", primary)),
            Line::from(Span::styled("⠈⢦⠀⠀⠈⠆⠀⠀⠀⠀⠀⠀⢹⣿⡆⠀⠀⠀⠀⣸⡄⠀⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠟⠁⠀⡿⠋⠀⣠⣄⢸⣿⣿⣿⣿⠏⠀⢹⣿⣿⣿⣇⠀⣼⠀⠀⠀⠀⣿⣇⠀⠀⠀⠀⠁", primary)),
            Line::from(Span::styled("⠀⠀⠳⠀⠀⠘⣦⡀⢳⣦⡄⠀⠈⣿⣿⠀⠀⠘⣄⢹⣿⡄⠘⣿⣿⣿⠻⣿⣿⠿⣿⣿⠏⠀⣠⣾⠀⠁⢠⣾⣿⣿⠈⣿⣿⣿⣟⢀⣀⡀⢻⣿⣿⣏⠀⢿⣆⠀⢄⡀⣻⣿⡄", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⠀⠀⢹⣿⣿⣏⠙⠀⠀⠘⣿⠀⠀⠀⠸⣿⣿⣿⣶⣼⣿⣿⡀⠀⠙⠀⠈⢿⠀⣼⣿⣿⣧⣀⣿⣿⣿⡇⢰⡿⠿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣇⠘⣿⡀⠘⢿⣿⣿⠁", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⠀⠀⠀⠙⠿⠋⠁⠀⠀⢀⠘⠀⣤⣤⡀⠘⢿⣿⣿⣿⣿⣿⣷⣄⠀⠀⢰⣾⣴⣿⣿⣿⣿⣿⣿⣿⣿⠁⡘⢀⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠀⢿⠀⠀⢸⣿⠋", primary)),
            Line::from(Span::styled("⢀⠀⠀⠀⠀⠀⡀⠀⠀⠀⢀⣿⣷⣾⣷⣄⣿⣿⣿⡀⠈⣿⡟⢿⡿⢿⣿⣿⣷⣄⢸⣿⣿⣿⣿⣿⠿⣿⣿⣿⡇⠀⢀⣼⣿⣿⣿⣿⣿⡿⠋⠀⠀⠀⠹⡆⢸⠀⢠⣿⠃", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⠀⠀⣷⠀⠀⢰⡟⠋⠉⠉⠉⠉⠉⠛⠛⠃⠀⢹⣷⠈⢧⠘⣿⣿⣿⣿⣿⣿⡿⢻⣿⠃⣼⣿⣿⣿⡇⢰⣿⣿⣿⣿⣿⣿⠋⠀⠀⠀⠀⠀⠀⢷⡀⠀⣾⡇⢀⣾", primary)),
            Line::from(vec![
                Span::styled("⠀⠀⠀⠀⠀⢀⣿⠀⡄⠀⠀⠀", primary), Span::styled("⢀⣀⠀⢴⡾⠃⠀⠃", secondary), Span::styled(" ⠀⠻⠆⠘⣶⣿⣿⣿⣿⣿⣿⡇⢸⡏⠀⣿⣿⣿⣿⣧⣤⣿⣿⣿⣿⠟⠁⠀⠀⠀⠀⠀⠀⠀⣸⣷⣀⣿⣇⢸⣿", primary)
            ]),
            Line::from(vec![
                Span::styled("⠀⠀⠀⠀⠀⢸⣿⣤⣿⠀⠀⠀", primary), Span::styled("⣀⣙⠂⠈", secondary), Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠻⣿⠟⣸⣿⠏⣿⡇⠈⢷⡀⢻⣿⣿⣿⣿⣿⣿⣿⠿⠃⠀⠀⠀⠀⠀⠀⠀⠀⠀⣿⣿⣿⣿⣿⢸⡿", primary)
            ]),
            Line::from(vec![
                Span::styled("⠀⠀⠀⠀⠀⢦⣿⣿⣿⣆⠀⠀", primary), Span::styled("⠈⠙⠓⠀", secondary), Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠙⠋⢠⣿⣿⣄⠀⠑⠠⠭⣿⣿⡿⠿⠛⠁⠀⠀⠐⠀⠀⠀⠀⠀⠀⠀⣸⣿⠇⣼⣿⣿⢸⠃", primary)
            ]),
            Line::from(vec![
                Span::styled("⠀⠀⠀⠀⠐⣿⣿⣿⣿⠏⠀⠀", primary), Span::styled("⠀⠀⣤⠀⠓⠀⠀⠀⠤⢾⡆⠀⢶⠆", secondary), Span::styled("⠀⠴⠋⣻⣿⣿⣿⣿⣿⣶⠤⡄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣴⡿⠃⣴⣿⣿⡿", primary)
            ]),
            Line::from(vec![
                Span::styled("⠀⠀⠀⠀⠀⢼⣿⣿⣿⠀⠀", primary), Span::styled("⠸⣷⣤⣀⠀⠀⠁⠰⠄", secondary), Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠉⠉⠉⣿⣿⣿⣿⠲⢄⠀⠀⠒⠤⠤⣀⣀⣀⣀⣀⣀⣤⡤⠶⠛⢁⣠⠾⢋⣿⣿⠃", primary)
            ]),
            Line::from(vec![
                Span::styled("⠀⠀⠀⠀⠀⠀⠙⠿⣧⡀⠀", primary), Span::styled("⢦⣤⡭⠍⠙⠛⢶⣶⣶⣶⣶⣶⣾⣿⠇⠀⢠⡆⠀", secondary), Span::styled("⠆⠀⠈⠙⣿⣿⣧⡀⠈⠢⡀⠑⢶⣶⣤⣤⣤⣤⣤⣤⣴⣶⠾⠋⠁⢠⣾⡿⠃⠀", primary), Span::styled("⠳⣦⡀", secondary)
            ]),
            Line::from(vec![
                Span::styled("⠀⠀⠀⠀⠀⠐⠢⠄⠈⠑⠀⠀", primary), Span::styled("⠈⠑⠀⠀⢸⣦⣭⣭⠭⠉⠉⠉⠀⣀⠀⠻⡇⠀⠀⠀", secondary), Span::styled("⣿⠀⣿⣿⣿⣿⣦⡀⠈⠲⣄⣈⠉⠙⠛⠛⠛⠋⠉⠀⢀⣠⡶⠟⠋", primary), Span::styled("⡀⠀⠻⣦⡈⠙⢦⡀", secondary)
            ]),
            Line::from(vec![
                Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠐⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀", primary), Span::styled("⢠⣿⣷⡀⢹⣦⡄", secondary), Span::styled("⠀⠁⢠⣿⠿⣿⣿⣿⣿⣦⡀⠈⠻⣿⣶⣶⣶⣶⣶⣾⡿⠋⠁⠀", primary), Span::styled("⢴⣾⣿⣧⡀⠈⠻⣦⡀⢻⡆", secondary)
            ]),
            Line::from(vec![
                Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠐⠄⠀⠀⠀⠀⠀⠀⠀", primary), Span::styled("⢀⣤⣶⣶⣶⣿⣿⡿⠁⣸⣿⡇⠀⠀", secondary), Span::styled("⠿⠃⣠⣿⣿⠿⠛⢻⣷⠀⠀⠈⠙⠿⣿⣿⣿⠏", primary), Span::styled("⢀⣾⣿⣷⣄⠙⠿⡟⢁⣤⣄⣈⣡⣼⡇", secondary)
            ]),
            Line::from(vec![
                Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀", primary), Span::styled("⢠⣾⡿⠛⠛⢿⣿⠀⣤⣴⣿⣿⡇⠀", secondary), Span::styled("⠠⠀⣼⣿⣿⠁⠀⣠⣾⠟⠀⡠⠤⠄⡀⠈⠹⡟⠀⠀", primary), Span::styled("⠛⣿⣿⣿⣷⡀⠀⠉⠛⠿⠿⠿⠋", secondary)
            ]),
            Line::from(vec![
                Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀", primary), Span::styled("⠈⠋⢠⣾⣿⣦⠈⠀⠛⠻⠿⠿⣷⡀", secondary), Span::styled("⠀⠈⠉⠙⠁⠀⠀⠉⠁⡠⠊", primary), Span::styled("⣠⣴⣄", secondary), Span::styled("⠘⣦⠀⠀⠀⠀⠀⠀", primary), Span::styled("⠙⠿⠋⣴⣦⣤⣤⣤⣴⡾⠃", secondary)
            ]),
            Line::from(vec![
                Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀", primary), Span::styled("⢀⣴⣿⣿⣿⣿⡆⢸⣿⡄⣴⠂⣤⡄⣀⠀⠀", secondary), Span::styled("⣤⣤⣤⣤⣶⠟⠀", primary), Span::styled("⣰⣿⣿⣿⣦", secondary), Span::styled("⠘⢷⡄⠀⠀⠀⠀", primary), Span::styled("⠀⠀⠀⠈⠉⠛⠛⠛⠉", secondary)
            ]),
            Line::from(vec![
                Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀", primary), Span::styled("⣀⣴⣿⣿⣿⣿⣿⡿⠃⠈⠉⠀⠉⠀⠙⠀⠁⠀⠀", secondary), Span::styled("⠙⠛⠛⠛⠁⠀⠀", primary), Span::styled("⢿⣿⣿⣿⣿⣷⣤⡀", secondary),
            ]),
            Line::from(vec![
                Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀", primary), Span::styled("⢀⣠⣴⣾⣿⣿⣿⣿⣿⡿⠋⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠙⢿⣿⣿⣿⣿⣿⣶⣤⣀", secondary),
            ]),
            Line::from(vec![
                Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀", primary), Span::styled("⠐⠒⠿⠿⠿⠿⠿⠿⠟⠛⠋⠁⠀⠀⠀⣷⣄⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣼⠇⠀⠀⠀⠈⠙⠻⠿⢿⣿⣿⣿⣿⣶⣦⠤", secondary),
            ]),
            Line::from(vec![
                Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢰⣶⣾⡄⠀⠀⠀", primary), Span::styled("⠿⣿⠗", secondary), Span::styled("⠀⢀⣠⣤⣤⣤⣤⣤⣀⡀", primary), Span::styled("⠐⢴⣿⠟", secondary), Span::styled("⠀⠀⠀⢀⣿⣶⡤", primary)
            ]),
            Line::from(Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠙⢿⣿⣦⣄⣀⣀⣠⣤⣶⣿⠿⠛⠛⠛⠛⠿⢿⣿⣶⣦⣄⣀⣀⣠⣴⣿⡿⠋", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠙⠛⠛⠛⠛⢛⣉⠀⢠⣴⣶⣶⣶⣦⡀⢬⣙⠛⠿⠿⠿⠿⠛⠋", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠙⠻⢿⠿⢁⣴⣿⣿⣿⣿⣿⣿⣷⡌⢿⣿⡿⠂", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢾⣿⣿⣿⣿⣿⣿⣿⣿⣿", primary)),
            Line::from(Span::styled("⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠈⠛⠛⠛⠛⠛⠛⠛⠛⠁", primary)),
        ]);
        return lines;
    }

    fn background_style(&self) -> Style {
        Style::default().bg(get_color(&self.config.style.color))
    }
    fn border_style(&self) -> Style {
        Style::default().fg(get_color(&self.config.style.border_color))
    }
}
