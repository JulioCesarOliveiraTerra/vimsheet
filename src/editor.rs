use crate::cell::{Cell, CellValue};
use crate::command::CommandExecutor;
use crate::file_io::FileIO;
use crate::formula::FormulaEvaluator;
use crate::graph::Graph;
use crate::sheet::{CellAddress, Sheet};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    Normal,
    Insert,
    Visual(CellAddress), // Armazena o ponto inicial da seleção
    Command,
}

pub struct Editor {
    pub sheet: Sheet,
    pub cursor: CellAddress,
    pub mode: Mode,
    pub input_buffer: String,
    pub command_buffer: String,
    pub message: String,
    pub should_quit: bool,
    pub filename: Option<String>,
    pub scroll_offset: (usize, usize), // (row, col)
    pub clipboard: Option<Vec<Cell>>,
    pub undo_stack: Vec<Sheet>,
    pub last_command: Option<char>,
    pub current_graph: Option<Graph>,
}

impl Editor {
    pub fn new() -> Self {
        Self {
            sheet: Sheet::default(),
            cursor: CellAddress::new(0, 0),
            mode: Mode::Normal,
            input_buffer: String::new(),
            command_buffer: String::new(),
            message: String::from("VimSheet - Pressione :help para ajuda"),
            should_quit: false,
            filename: None,
            scroll_offset: (0, 0),
            clipboard: None,
            undo_stack: Vec::new(),
            last_command: None,
            current_graph: None,
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        match self.mode {
            Mode::Normal => self.handle_normal_mode(key),
            Mode::Insert => self.handle_insert_mode(key),
            Mode::Visual(_) => self.handle_visual_mode(key),
            Mode::Command => self.handle_command_mode(key),
        }
    }

    fn handle_normal_mode(&mut self, key: KeyEvent) {
        match key.code {
            // Navegação
            KeyCode::Char('h') => self.move_cursor(-1, 0),
            KeyCode::Char('j') => self.move_cursor(0, 1),
            KeyCode::Char('k') => self.move_cursor(0, -1),
            KeyCode::Char('l') => self.move_cursor(1, 0),
            KeyCode::Char('w') => self.move_cursor(1, 0),
            KeyCode::Char('b') => self.move_cursor(-1, 0),
            KeyCode::Char('0') => {
                self.cursor.col = 0;
                self.adjust_scroll();
            }
            KeyCode::Char('$') => {
                self.cursor.col = self.sheet.cols.saturating_sub(1);
                self.adjust_scroll();
            }
            KeyCode::Char('g') => {
                if self.last_command == Some('g') {
                    self.cursor.row = 0;
                    self.adjust_scroll();
                    self.last_command = None;
                    return;
                }
                self.last_command = Some('g');
            }
            KeyCode::Char('G') => {
                self.cursor.row = self.sheet.rows.saturating_sub(1);
                self.adjust_scroll();
            }

            // Scroll
            KeyCode::Char('d') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.cursor.row = (self.cursor.row + 10).min(self.sheet.rows.saturating_sub(1));
                self.adjust_scroll();
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.cursor.row = self.cursor.row.saturating_sub(10);
                self.adjust_scroll();
            }

            // Modos
            KeyCode::Char('i') => {
                self.mode = Mode::Insert;
                let cell = self.sheet.get_cell(self.cursor);
                self.input_buffer = cell.value.raw_value();
                self.message.clear();
            }
            KeyCode::Char('a') => {
                self.mode = Mode::Insert;
                let cell = self.sheet.get_cell(self.cursor);
                self.input_buffer = cell.value.raw_value();
                self.message.clear();
            }
            KeyCode::Char('v') => {
                self.mode = Mode::Visual(self.cursor);
                self.message = "-- VISUAL --".to_string();
            }
            KeyCode::Char(':') => {
                self.mode = Mode::Command;
                self.command_buffer.clear();
                self.message.clear();
            }

            // Edição
            KeyCode::Char('x') => {
                self.push_undo();
                self.sheet.delete_cell(self.cursor);
                self.message = "Célula limpa".to_string();
            }
            KeyCode::Char('d') => {
                if self.last_command == Some('d') {
                    self.delete_row();
                    self.last_command = None;
                    return;
                }
                self.last_command = Some('d');
            }
            KeyCode::Char('y') => {
                if self.last_command == Some('y') {
                    self.yank_row();
                    self.last_command = None;
                    return;
                }
                self.last_command = Some('y');
            }
            KeyCode::Char('p') => {
                self.paste();
            }
            KeyCode::Char('u') => {
                self.undo();
            }
            KeyCode::Char('r') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                // Redo não implementado ainda
                self.message = "Redo não disponível".to_string();
            }

            KeyCode::Esc => {
                self.last_command = None;
            }

            _ => {
                self.last_command = None;
            }
        }
    }

    fn handle_insert_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.save_cell_input();
                self.mode = Mode::Normal;
                self.input_buffer.clear();
            }
            KeyCode::Enter => {
                self.save_cell_input();
                self.mode = Mode::Normal;
                self.input_buffer.clear();
                self.move_cursor(0, 1); // Move para próxima linha
            }
            KeyCode::Backspace => {
                self.input_buffer.pop();
            }
            KeyCode::Char(c) => {
                self.input_buffer.push(c);
            }
            _ => {}
        }
    }

    fn handle_visual_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('h') => self.move_cursor(-1, 0),
            KeyCode::Char('j') => self.move_cursor(0, 1),
            KeyCode::Char('k') => self.move_cursor(0, -1),
            KeyCode::Char('l') => self.move_cursor(1, 0),
            KeyCode::Char('y') => {
                self.yank_visual();
                self.mode = Mode::Normal;
                self.message.clear();
            }
            KeyCode::Char('d') => {
                self.delete_visual();
                self.mode = Mode::Normal;
                self.message.clear();
            }
            KeyCode::Esc => {
                self.mode = Mode::Normal;
                self.message.clear();
            }
            _ => {}
        }
    }

    fn handle_command_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.mode = Mode::Normal;
                self.command_buffer.clear();
                self.message.clear();
            }
            KeyCode::Enter => {
                let command = self.command_buffer.clone();
                let result = CommandExecutor::execute(&command, self);
                self.message = match result {
                    Ok(msg) => msg,
                    Err(err) => format!("Erro: {}", err),
                };
                self.mode = Mode::Normal;
                self.command_buffer.clear();
            }
            KeyCode::Backspace => {
                self.command_buffer.pop();
            }
            KeyCode::Char(c) => {
                self.command_buffer.push(c);
            }
            _ => {}
        }
    }

    fn move_cursor(&mut self, dx: i32, dy: i32) {
        if dx < 0 {
            self.cursor.col = self.cursor.col.saturating_sub(dx.abs() as usize);
        } else {
            self.cursor.col = (self.cursor.col + dx as usize).min(self.sheet.cols - 1);
        }

        if dy < 0 {
            self.cursor.row = self.cursor.row.saturating_sub(dy.abs() as usize);
        } else {
            self.cursor.row = (self.cursor.row + dy as usize).min(self.sheet.rows - 1);
        }

        self.adjust_scroll();
    }

    fn adjust_scroll(&mut self) {
        // Ajusta scroll vertical
        if self.cursor.row < self.scroll_offset.0 {
            self.scroll_offset.0 = self.cursor.row;
        } else if self.cursor.row >= self.scroll_offset.0 + 20 {
            self.scroll_offset.0 = self.cursor.row.saturating_sub(19);
        }

        // Ajusta scroll horizontal
        if self.cursor.col < self.scroll_offset.1 {
            self.scroll_offset.1 = self.cursor.col;
        } else if self.cursor.col >= self.scroll_offset.1 + 10 {
            self.scroll_offset.1 = self.cursor.col.saturating_sub(9);
        }
    }

    fn save_cell_input(&mut self) {
        self.push_undo();

        let value = CellValue::from_string(self.input_buffer.clone());

        // Se for fórmula, avalia
        let value = if value.is_formula() {
            if let CellValue::Formula(formula, _) = value {
                match FormulaEvaluator::evaluate(&formula, &self.sheet) {
                    Ok(result) => CellValue::Formula(formula, Some(result)),
                    Err(err) => {
                        self.message = format!("Erro na fórmula: {}", err);
                        CellValue::Formula(formula, None)
                    }
                }
            } else {
                value
            }
        } else {
            value
        };

        let cell = Cell::with_value(value);
        self.sheet.set_cell(self.cursor, cell);

        // Recalcula fórmulas dependentes
        self.recalculate_formulas();
    }

    fn recalculate_formulas(&mut self) {
        let addrs: Vec<_> = self.sheet.cells.keys().copied().collect();

        for addr in addrs {
            let cell = self.sheet.get_cell(addr).clone();
            if let CellValue::Formula(formula, _) = cell.value {
                match FormulaEvaluator::evaluate(&formula, &self.sheet) {
                    Ok(result) => {
                        let new_cell = Cell::with_value(CellValue::Formula(formula, Some(result)));
                        self.sheet.set_cell(addr, new_cell);
                    }
                    Err(_) => {
                        let new_cell = Cell::with_value(CellValue::Formula(formula, None));
                        self.sheet.set_cell(addr, new_cell);
                    }
                }
            }
        }
    }

    fn delete_row(&mut self) {
        self.push_undo();
        self.sheet.delete_row(self.cursor.row);
        self.message = format!("Linha {} deletada", self.cursor.row + 1);
        if self.cursor.row >= self.sheet.rows {
            self.cursor.row = self.sheet.rows.saturating_sub(1);
        }
    }

    fn yank_row(&mut self) {
        let mut cells = Vec::new();
        for col in 0..self.sheet.cols {
            let addr = CellAddress::new(self.cursor.row, col);
            cells.push(self.sheet.get_cell(addr).clone());
        }
        self.clipboard = Some(cells);
        self.message = "Linha copiada".to_string();
    }

    fn paste(&mut self) {
        if let Some(cells) = self.clipboard.clone() {
            self.push_undo();
            for (col, cell) in cells.iter().enumerate() {
                let addr = CellAddress::new(self.cursor.row, col);
                self.sheet.set_cell(addr, cell.clone());
            }
            self.message = "Colado".to_string();
            self.recalculate_formulas();
        } else {
            self.message = "Clipboard vazio".to_string();
        }
    }

    fn yank_visual(&mut self) {
        if let Mode::Visual(start) = self.mode {
            let min_row = start.row.min(self.cursor.row);
            let max_row = start.row.max(self.cursor.row);
            let min_col = start.col.min(self.cursor.col);
            let max_col = start.col.max(self.cursor.col);

            let mut cells = Vec::new();
            for row in min_row..=max_row {
                for col in min_col..=max_col {
                    let addr = CellAddress::new(row, col);
                    cells.push(self.sheet.get_cell(addr).clone());
                }
            }

            self.clipboard = Some(cells);
            self.message = "Seleção copiada".to_string();
        }
    }

    fn delete_visual(&mut self) {
        if let Mode::Visual(start) = self.mode {
            self.push_undo();

            let min_row = start.row.min(self.cursor.row);
            let max_row = start.row.max(self.cursor.row);
            let min_col = start.col.min(self.cursor.col);
            let max_col = start.col.max(self.cursor.col);

            for row in min_row..=max_row {
                for col in min_col..=max_col {
                    let addr = CellAddress::new(row, col);
                    self.sheet.delete_cell(addr);
                }
            }

            self.message = "Seleção deletada".to_string();
        }
    }

    fn push_undo(&mut self) {
        self.undo_stack.push(self.sheet.clone());
        if self.undo_stack.len() > 50 {
            self.undo_stack.remove(0);
        }
    }

    fn undo(&mut self) {
        if let Some(sheet) = self.undo_stack.pop() {
            self.sheet = sheet;
            self.message = "Desfeito".to_string();
        } else {
            self.message = "Nada para desfazer".to_string();
        }
    }

    pub fn save(&mut self) -> Result<(), String> {
        if let Some(ref filename) = self.filename {
            FileIO::save(&self.sheet, filename)?;
            Ok(())
        } else {
            Err("Nenhum arquivo especificado. Use :w <arquivo>".to_string())
        }
    }

    pub fn load(&mut self, filename: &str) -> Result<(), String> {
        // Usa load_file() que detecta automaticamente o formato (JSON, CSV, XLSX, XLS)
        self.sheet = FileIO::load_file(filename)?;

        self.filename = Some(filename.to_string());
        self.cursor = CellAddress::new(0, 0);
        self.scroll_offset = (0, 0);
        self.recalculate_formulas();
        Ok(())
    }

    pub fn export_csv(&self, filename: &str) -> Result<(), String> {
        FileIO::export_csv(&self.sheet, filename)
    }

    pub fn new_sheet(&mut self) {
        self.sheet = Sheet::default();
        self.cursor = CellAddress::new(0, 0);
        self.scroll_offset = (0, 0);
        self.filename = None;
    }
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}
