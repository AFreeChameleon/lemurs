use ratatui::{
    Frame, buffer::Buffer, layout::{Alignment, Constraint, Layout, Rect}, style::{Color, Style}, text::{Line, Span, Text}, widgets::{Block, Borders, Paragraph, Wrap},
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
        let samurai_lines = self.create_samurai();
        self.draw_center(frame.buffer_mut(), &samurai_lines);
        // let samurai = Text::from(samurai_lines.clone());
        // let center_x = (frame.area().x / 2) - (samurai.width() as u16 / 2);
        // let center_y = (frame.area().y / 2) - (samurai.height() as u16 / 2);
        // self.draw_lines(frame, &samurai_lines, center_x, center_y);
        // let samurai = Text::from(samurai_lines.clone());
        // let constraints = (Constraint::Length(samurai.width() as u16), Constraint::Length(samurai.height() as u16));
        // for line in samurai_lines {
        //     frame.render_widget(line, frame.area().centered_horizontally(constraints.0));
        // }
    }

    fn draw_center(&self, buffer: &mut Buffer, lines: &Vec<Line<'_>>) {
        let text = Text::from(lines.clone());
        let buf_width = buffer.area().width;
        let buf_height = buffer.area().height;
        let center_x = buf_width / 2;
        let center_y = buf_height / 2;
        let text_width = text.width() as u16;
        let text_height = text.height() as u16;
        let mut cursor = (center_x - (text_width / 2), center_y - (text_height / 2));
        for (_, line) in lines.iter().enumerate() {
            for (_, span) in line.spans.iter().enumerate() {
                let style = span.style;
                let content = &span.content;
                for (_, char) in content.chars().into_iter().enumerate() {
                    if char != ' ' {
                        buffer.set_string(cursor.0, cursor.1, char.to_string(), style);
                    }
                    cursor.0 += 1;
                }
            }
            cursor.0 = center_x - (text_width / 2);
            cursor.1 += 1;
        }
        // buffer.set_string(x, y, string, style);
    }

    fn draw_lines(&self, frame: &mut Frame, lines: &Vec<Line<'_>>, x: u16, y: u16) {
        let area = frame.area();
        let buf = frame.buffer_mut();

        for (dy, line) in lines.iter().enumerate() {
            let cy = y + dy as u16;
            if cy >= area.height {
                break;
            }

            let mut dx = 0u16;
            for span in &line.spans {
                // Merge the Line's style with the Span's style
                let style = line.style.patch(span.style);

                for ch in span.content.chars() {
                    if ch != ' ' {
                        let cx = x + dx;
                        if cx < area.width {
                            buf[(cx, cy)].set_char(ch).set_style(style);
                        }
                    }
                    dx += 1;
                }
            }
        }
    }

    fn create_samurai(&self) -> Vec<Line<'_>> {
        let primary = Style::default().fg(get_color("#E8232E"));
        let secondary = Style::default().fg(get_color("#FFFFFF"));
        let lines = vec![
            Line::from(Span::styled("                                            ⣠⠆                 ⡀", primary)),
            Line::from(Span::styled("                                       ⣀⣤⣤⡶⠛⠁                 ⢠⣷", primary)),
            Line::from(Span::styled("                                     ⣠⣾⣿⡿⠋           ⣆       ⣠⣿⠏", primary)),
            Line::from(Span::styled("                                    ⢰⣿⣿⡿⠁           ⢀⣿      ⣼⠟⠁", primary)),
            Line::from(Span::styled("                                    ⣿⣿⣿⡇           ⢠⣾⠏      ⠏", primary)),
            Line::from(Span::styled("    ⣄              ⢀ ⢀⠊            ⢰⣿⣿⣿⣿⣀ ⣠       ⢀⠟⠋", primary)),
            Line::from(Span::styled("    ⣿              ⣾ ⠈       ⢠     ⢸⣿⣿⣿⣿⣿⣿⣿    ⡀", primary)),
            Line::from(Span::styled("    ⣿             ⠰⣿         ⠸⡀    ⢸⣿⣿⣿⣿⣿⣿⣿⣷⣤⣤⣾⠇        ⡄", primary)),
            Line::from(Span::styled("    ⢿              ⢿⣇         ⣷⣄  ⢀⣾⣿⣿⣿⣿⣿⣿⣿⡿⠋⠙⡟    ⢀⠆  ⠠⠃", primary)),
            Line::from(Span::styled("    ⠈⠃             ⠸⣿⣧⡀    ⣄⣀⣰⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠁      ⢀⣿⡄  ⠂  ⢠      ⡀", primary)),
            Line::from(Span::styled("             ⢢⡀     ⠹⣿⣷    ⢸⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⠃⢀⡄     ⣼⣿⣿⡄    ⢸⣧    ⢠⣇", primary)),
            Line::from(Span::styled("         ⢀    ⠙⠂     ⢹⣿⡇   ⣸⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣤⣾⣇   ⣠⣾⣿⣿⣿⡇   ⣴⣿⣿     ⣿⡀", primary)),
            Line::from(Span::styled("          ⠳⣄         ⢸⣿⣇⣰⡆⢠⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿   ⢀⣿⡿⠃     ⢹⣇", primary)),
            Line::from(Span::styled("⢀          ⠙⣷⣄       ⠸⣿⣿⣿⣡⣿⣿⣿⣿⣿⣿⣿⣿⣿⡟⠹⣿⣿⡿⠟⠁⢹⣿⣿⣿⣿⣿⢻⣿⣿⣿⣿   ⡜⠋  ⣰    ⠈⡿", primary)),
            Line::from(Span::styled("⠈⢦  ⠈⠆      ⢹⣿⡆    ⣸⡄ ⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿⡿⠟⠁ ⡿⠋ ⣠⣄⢸⣿⣿⣿⣿⠏ ⢹⣿⣿⣿⣇ ⣼    ⣿⣇    ⠁", primary)),
            Line::from(Span::styled("  ⠳  ⠘⣦⡀⢳⣦⡄ ⠈⣿⣿  ⠘⣄⢹⣿⡄⠘⣿⣿⣿⠻⣿⣿⠿⣿⣿⠏ ⣠⣾ ⠁⢠⣾⣿⣿⠈⣿⣿⣿⣟⢀⣀⡀⢻⣿⣿⣏ ⢿⣆ ⢄⡀⣻⣿⡄", primary)),
            Line::from(Span::styled("      ⢹⣿⣿⣏⠙  ⠘⣿   ⠸⣿⣿⣿⣶⣼⣿⣿⡀ ⠙ ⠈⢿ ⣼⣿⣿⣧⣀⣿⣿⣿⡇⢰⡿⠿⣿⣿⣿⣿⣿⣿⣿⣿⣿⣇⠘⣿⡀⠘⢿⣿⣿⠁", primary)),
            Line::from(Span::styled("       ⠙⠿⠋⠁  ⢀⠘ ⣤⣤⡀⠘⢿⣿⣿⣿⣿⣿⣷⣄  ⢰⣾⣴⣿⣿⣿⣿⣿⣿⣿⣿⠁⡘⢀⣾⣿⣿⣿⣿⣿⣿⣿⣿⣿⣿ ⢿  ⢸⣿⠋", primary)),
            Line::from(Span::styled("⢀     ⡀   ⢀⣿⣷⣾⣷⣄⣿⣿⣿⡀⠈⣿⡟⢿⡿⢿⣿⣿⣷⣄⢸⣿⣿⣿⣿⣿⠿⣿⣿⣿⡇ ⢀⣼⣿⣿⣿⣿⣿⡿⠋   ⠹⡆⢸ ⢠⣿⠃", primary)),
            Line::from(Span::styled("      ⣷  ⢰⡟⠋⠉⠉⠉⠉⠉⠛⠛⠃ ⢹⣷⠈⢧⠘⣿⣿⣿⣿⣿⣿⡿⢻⣿⠃⣼⣿⣿⣿⡇⢰⣿⣿⣿⣿⣿⣿⠋      ⢷⡀ ⣾⡇⢀⣾", primary)),
            Line::from(vec![
                Span::styled("     ⢀⣿ ⡄   ", primary), Span::styled("⢀⣀ ⢴⡾⠃ ⠃", secondary), Span::styled("  ⠻⠆⠘⣶⣿⣿⣿⣿⣿⣿⡇⢸⡏ ⣿⣿⣿⣿⣧⣤⣿⣿⣿⣿⠟⠁       ⣸⣷⣀⣿⣇⢸⣿", primary)
            ]),
            Line::from(vec![
                Span::styled("     ⢸⣿⣤⣿   ", primary), Span::styled("⣀⣙⠂⠈", secondary), Span::styled("         ⠻⣿⠟⣸⣿⠏⣿⡇⠈⢷⡀⢻⣿⣿⣿⣿⣿⣿⣿⠿⠃         ⣿⣿⣿⣿⣿⢸⡿", primary)
            ]),
            Line::from(vec![
                Span::styled("     ⢦⣿⣿⣿⣆  ", primary), Span::styled("⠈⠙⠓ ", secondary), Span::styled("            ⠙⠋⢠⣿⣿⣄ ⠑⠠⠭⣿⣿⡿⠿⠛⠁  ⠐       ⣸⣿⠇⣼⣿⣿⢸⠃", primary)
            ]),
            Line::from(vec![
                Span::styled("    ⠐⣿⣿⣿⣿⠏  ", primary), Span::styled("  ⣤ ⠓   ⠤⢾⡆ ⢶⠆", secondary), Span::styled(" ⠴⠋⣻⣿⣿⣿⣿⣿⣶⠤⡄              ⢀⣴⡿⠃⣴⣿⣿⡿", primary)
            ]),
            Line::from(vec![
                Span::styled("     ⢼⣿⣿⣿  ", primary), Span::styled("⠸⣷⣤⣀  ⠁⠰⠄", secondary), Span::styled("         ⠉⠉⠉⣿⣿⣿⣿⠲⢄  ⠒⠤⠤⣀⣀⣀⣀⣀⣀⣤⡤⠶⠛⢁⣠⠾⢋⣿⣿⠃", primary)
            ]),
            Line::from(vec![
                Span::styled("      ⠙⠿⣧⡀ ", primary), Span::styled("⢦⣤⡭⠍⠙⠛⢶⣶⣶⣶⣶⣶⣾⣿⠇ ⢠⡆ ", secondary), Span::styled("⠆ ⠈⠙⣿⣿⣧⡀⠈⠢⡀⠑⢶⣶⣤⣤⣤⣤⣤⣤⣴⣶⠾⠋⠁⢠⣾⡿⠃ ", primary), Span::styled("⠳⣦⡀", secondary)
            ]),
            Line::from(vec![
                Span::styled("     ⠐⠢⠄⠈⠑  ", primary), Span::styled("⠈⠑  ⢸⣦⣭⣭⠭⠉⠉⠉ ⣀ ⠻⡇   ", secondary), Span::styled("⣿ ⣿⣿⣿⣿⣦⡀⠈⠲⣄⣈⠉⠙⠛⠛⠛⠋⠉ ⢀⣠⡶⠟⠋", primary), Span::styled("⡀ ⠻⣦⡈⠙⢦⡀", secondary)
            ]),
            Line::from(vec![
                Span::styled("            ⠐           ", primary), Span::styled("⢠⣿⣷⡀⢹⣦⡄", secondary), Span::styled(" ⠁⢠⣿⠿⣿⣿⣿⣿⣦⡀⠈⠻⣿⣶⣶⣶⣶⣶⣾⡿⠋⠁ ", primary), Span::styled("⢴⣾⣿⣧⡀⠈⠻⣦⡀⢻⡆", secondary)
            ]),
            Line::from(vec![
                Span::styled("          ⠐⠄       ", primary), Span::styled("⢀⣤⣶⣶⣶⣿⣿⡿⠁⣸⣿⡇  ", secondary), Span::styled("⠿⠃⣠⣿⣿⠿⠛⢻⣷  ⠈⠙⠿⣿⣿⣿⠏", primary), Span::styled("⢀⣾⣿⣷⣄⠙⠿⡟⢁⣤⣄⣈⣡⣼⡇", secondary)
            ]),
            Line::from(vec![
                Span::styled("                  ", primary), Span::styled("⢠⣾⡿⠛⠛⢿⣿ ⣤⣴⣿⣿⡇ ", secondary), Span::styled("⠠ ⣼⣿⣿⠁ ⣠⣾⠟ ⡠⠤⠄⡀⠈⠹⡟  ", primary), Span::styled("⠛⣿⣿⣿⣷⡀ ⠉⠛⠿⠿⠿⠋", secondary)
            ]),
            Line::from(vec![
                Span::styled("                  ", primary), Span::styled("⠈⠋⢠⣾⣿⣦⠈ ⠛⠻⠿⠿⣷⡀", secondary), Span::styled(" ⠈⠉⠙⠁  ⠉⠁⡠⠊", primary), Span::styled("⣠⣴⣄", secondary), Span::styled("⠘⣦      ", primary), Span::styled("⠙⠿⠋⣴⣦⣤⣤⣤⣴⡾⠃", secondary)
            ]),
            Line::from(vec![
                Span::styled("                  ", primary), Span::styled("⢀⣴⣿⣿⣿⣿⡆⢸⣿⡄⣴⠂⣤⡄⣀  ", secondary), Span::styled("⣤⣤⣤⣤⣶⠟ ", primary), Span::styled("⣰⣿⣿⣿⣦", secondary), Span::styled("⠘⢷⡄    ", primary), Span::styled("   ⠈⠉⠛⠛⠛⠉", secondary)
            ]),
            Line::from(vec![
                Span::styled("                ", primary), Span::styled("⣀⣴⣿⣿⣿⣿⣿⡿⠃⠈⠉ ⠉ ⠙ ⠁  ", secondary), Span::styled("⠙⠛⠛⠛⠁  ", primary), Span::styled("⢿⣿⣿⣿⣿⣷⣤⡀", secondary),
            ]),
            Line::from(vec![
                Span::styled("            ", primary), Span::styled("⢀⣠⣴⣾⣿⣿⣿⣿⣿⡿⠋                    ⠙⢿⣿⣿⣿⣿⣿⣶⣤⣀", secondary),
            ]),
            Line::from(vec![
                Span::styled("         ", primary), Span::styled("⠐⠒⠿⠿⠿⠿⠿⠿⠟⠛⠋⠁   ⣷⣄             ⢀⣼⠇   ⠈⠙⠻⠿⢿⣿⣿⣿⣿⣶⣦⠤", secondary),
            ]),
            Line::from(vec![
                Span::styled("                 ⢰⣶⣾⡄   ", primary), Span::styled("⠿⣿⠗", secondary), Span::styled(" ⢀⣠⣤⣤⣤⣤⣤⣀⡀", primary), Span::styled("⠐⢴⣿⠟", secondary), Span::styled("   ⢀⣿⣶⡤", primary)
            ]),
            Line::from(Span::styled("                  ⠙⢿⣿⣦⣄⣀⣀⣠⣤⣶⣿⠿⠛⠛⠛⠛⠿⢿⣿⣶⣦⣄⣀⣀⣠⣴⣿⡿⠋", primary)),
            Line::from(Span::styled("                    ⠈⠙⠛⠛⠛⠛⢛⣉ ⢠⣴⣶⣶⣶⣦⡀⢬⣙⠛⠿⠿⠿⠿⠛⠋", primary)),
            Line::from(Span::styled("                       ⠙⠻⢿⠿⢁⣴⣿⣿⣿⣿⣿⣿⣷⡌⢿⣿⡿⠂", primary)),
            Line::from(Span::styled("                           ⢾⣿⣿⣿⣿⣿⣿⣿⣿⣿", primary)),
            Line::from(Span::styled("                           ⠈⠛⠛⠛⠛⠛⠛⠛⠛⠁", primary)),
        ];
        return lines;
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

    fn background_style(&self) -> Style {
        Style::default().bg(get_color(&self.config.style.color))
    }
    fn border_style(&self) -> Style {
        Style::default().fg(get_color(&self.config.style.border_color))
    }
}
