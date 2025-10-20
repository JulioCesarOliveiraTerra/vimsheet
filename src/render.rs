use crate::editor::{Editor, Mode};
use crate::sheet::CellAddress;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

// Caracteres Unicode para a grade
const V: &str = "│";          // Vertical
const H: &str = "─";          // Horizontal
const CROSS: &str = "┼";      // Cruzamento
const L_T: &str = "├";        // T esquerda
const R_T: &str = "┤";        // T direita
const B_T: &str = "┴";        // T inferior
const T_T: &str = "┬";        // T superior
const TL: &str = "┌";         // Canto superior esquerdo
const TR: &str = "┐";         // Canto superior direito
const BL: &str = "└";         // Canto inferior esquerdo
const BR: &str = "┘";         // Canto inferior direito

#[derive(Debug, Clone, Copy)]
enum SeparatorPosition {
    Top,
    Middle,
    Bottom,
}

pub struct Renderer;

impl Renderer {
    // Gera linha horizontal de separação
    fn horizontal_separator(widths: &[usize], pos: SeparatorPosition) -> String {
        let (left, mid, right) = match pos {
            SeparatorPosition::Top => (TL, T_T, TR),
            SeparatorPosition::Middle => (L_T, CROSS, R_T),
            SeparatorPosition::Bottom => (BL, B_T, BR),
        };

        let mut line = String::from(left);
        for (i, width) in widths.iter().enumerate() {
            line.push_str(&H.repeat(*width));
            if i < widths.len() - 1 {
                line.push_str(mid);
            }
        }
        line.push_str(right);
        line
    }

    // Formata conteúdo de célula com largura fixa
    fn format_cell(content: &str, width: usize) -> String {
        let content_len = content.chars().count();
        if content_len >= width {
            content.chars().take(width).collect()
        } else {
            format!("{}{}", content, " ".repeat(width - content_len))
        }
    }


    pub fn render(frame: &mut Frame, editor: &Editor) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Min(3),      // Planilha
                Constraint::Length(1),   // Barra de status
                Constraint::Length(1),   // Linha de comando
            ])
            .split(frame.size());

        Self::render_sheet(frame, editor, chunks[0]);
        Self::render_status_bar(frame, editor, chunks[1]);
        Self::render_command_line(frame, editor, chunks[2]);
    }

    fn render_sheet(frame: &mut Frame, editor: &Editor, area: Rect) {
        let sheet = &editor.sheet;
        let cursor = editor.cursor;

        let start_row = editor.scroll_offset.0;
        let start_col = editor.scroll_offset.1;

        // Larguras das colunas
        let col_width = 12;
        let row_num_width = 5;
        let total_col_width = col_width + 1; // +1 para separador │

        // Calcular colunas visíveis baseado na largura real da tela
        let available_width = (area.width as usize).saturating_sub(row_num_width + 2); // -2 para bordas
        let visible_cols = (available_width / total_col_width)
            .min(sheet.cols.saturating_sub(start_col));

        // Calcular linhas visíveis para preencher toda a tela
        // 1 header + 1 sep + N*(1 dados + 1 sep) - usa 2 linhas por row
        let available_height = (area.height as usize).saturating_sub(4); // -4 para header+sep+borders
        let visible_rows = (available_height / 2)
            .min(sheet.rows.saturating_sub(start_row));
        let mut widths = vec![row_num_width];
        for _ in 0..visible_cols {
            widths.push(col_width);
        }

        // Construir linhas da grade
        let mut lines: Vec<Line> = vec![];

        // Header: letras das colunas (título será no Block)
        let mut header_spans = vec![Span::raw(V)];
        header_spans.push(Span::styled(
            Self::format_cell("", row_num_width),
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        ));
        header_spans.push(Span::raw(V));

        for col in start_col..(start_col + visible_cols).min(sheet.cols) {
            let col_letter: String = CellAddress::new(0, col).to_a1().chars()
                .take_while(|c| c.is_alphabetic())
                .collect();
            header_spans.push(Span::styled(
                Self::format_cell(&format!(" {} ", col_letter), col_width),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            ));
            header_spans.push(Span::raw(V));
        }
        lines.push(Line::from(header_spans));

        // Separador após header
        lines.push(Line::from(
            Self::horizontal_separator(&widths, SeparatorPosition::Middle)
        ));

        // Linhas de dados
        for row_idx in start_row..(start_row + visible_rows).min(sheet.rows) {
            let mut row_spans = vec![Span::raw(V)];

            // Número da linha
            row_spans.push(Span::styled(
                Self::format_cell(&format!(" {} ", row_idx + 1), row_num_width),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            ));
            row_spans.push(Span::raw(V));

            // Células da linha
            for col_idx in 0..visible_cols.min(sheet.cols - start_col) {
                let col = start_col + col_idx;
                let addr = CellAddress::new(row_idx, col);
                let cell = sheet.get_cell(addr);

                let raw_content = if matches!(editor.mode, Mode::Insert) && addr == cursor {
                    editor.input_buffer.clone()
                } else {
                    cell.value.display()
                };

                let content = format!(" {} ", raw_content);
                let formatted = Self::format_cell(&content, col_width);

                // Aplicar estilo
                let mut style = Style::default();
                if addr == cursor {
                    style = style.bg(Color::DarkGray).fg(Color::White);
                    if matches!(editor.mode, Mode::Insert) {
                        style = style.bg(Color::Blue);
                    }
                } else if let Mode::Visual(start) = editor.mode {
                    if Self::in_range(addr, start, cursor) {
                        style = style.bg(Color::Rgb(60, 60, 100));
                    }
                }

                row_spans.push(Span::styled(formatted, style));
                row_spans.push(Span::raw(V));
            }

            lines.push(Line::from(row_spans));

            // Separador após cada linha
            if row_idx < (start_row + visible_rows).min(sheet.rows) - 1 {
                lines.push(Line::from(
                    Self::horizontal_separator(&widths, SeparatorPosition::Middle)
                ));
            }
        }

        // Linha inferior
        lines.push(Line::from(
            Self::horizontal_separator(&widths, SeparatorPosition::Bottom)
        ));

        // Renderizar como Paragraph com Block e título
        let paragraph = Paragraph::new(lines)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(format!(" {} ", sheet.name))
                    .border_style(Style::default().fg(Color::Cyan))
            );

        frame.render_widget(paragraph, area);
    }

    fn render_status_bar(frame: &mut Frame, editor: &Editor, area: Rect) {
        let mode_str = match editor.mode {
            Mode::Normal => " NORMAL ",
            Mode::Insert => " INSERT ",
            Mode::Visual(_) => " VISUAL ",
            Mode::Command => " COMMAND ",
        };

        let mode_color = match editor.mode {
            Mode::Normal => Color::Green,
            Mode::Insert => Color::Blue,
            Mode::Visual(_) => Color::Magenta,
            Mode::Command => Color::Yellow,
        };

        let cursor_pos = format!(
            " {}  Linha: {} Col: {} ",
            editor.cursor.to_a1(),
            editor.cursor.row + 1,
            editor.cursor.col + 1
        );

        let status_line = Line::from(vec![
            Span::styled(
                mode_str,
                Style::default()
                    .fg(Color::Black)
                    .bg(mode_color)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                cursor_pos,
                Style::default().fg(Color::White),
            ),
        ]);

        let status = Paragraph::new(status_line);
        frame.render_widget(status, area);
    }

    fn render_command_line(frame: &mut Frame, editor: &Editor, area: Rect) {
        let text = if matches!(editor.mode, Mode::Command) {
            format!(":{}", editor.command_buffer)
        } else if !editor.message.is_empty() {
            editor.message.clone()
        } else {
            String::new()
        };

        let paragraph = Paragraph::new(text).style(Style::default().fg(Color::White));
        frame.render_widget(paragraph, area);
    }

    fn in_range(addr: CellAddress, start: CellAddress, end: CellAddress) -> bool {
        let min_row = start.row.min(end.row);
        let max_row = start.row.max(end.row);
        let min_col = start.col.min(end.col);
        let max_col = start.col.max(end.col);

        addr.row >= min_row && addr.row <= max_row && addr.col >= min_col && addr.col <= max_col
    }
}
