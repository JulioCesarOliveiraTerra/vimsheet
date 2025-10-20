use crate::cell::{Cell, CellValue};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CellAddress {
    pub row: usize,
    pub col: usize,
}

impl CellAddress {
    pub fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }

    pub fn from_a1(s: &str) -> Option<Self> {
        let s = s.to_uppercase();
        let mut col = 0;
        let mut row_str = String::new();

        for c in s.chars() {
            if c.is_ascii_uppercase() {
                col = col * 26 + (c as usize - 'A' as usize + 1);
            } else if c.is_ascii_digit() {
                row_str.push(c);
            }
        }

        if col == 0 || row_str.is_empty() {
            return None;
        }

        let row = row_str.parse::<usize>().ok()?;
        Some(Self::new(row - 1, col - 1))
    }

    pub fn to_a1(&self) -> String {
        let mut col = self.col + 1;
        let mut col_str = String::new();

        while col > 0 {
            let rem = (col - 1) % 26;
            col_str.insert(0, (b'A' + rem as u8) as char);
            col = (col - 1) / 26;
        }

        format!("{}{}", col_str, self.row + 1)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sheet {
    pub cells: HashMap<CellAddress, Cell>,
    pub rows: usize,
    pub cols: usize,
    pub name: String,
}

impl Sheet {
    pub fn new(rows: usize, cols: usize) -> Self {
        Self {
            cells: HashMap::new(),
            rows,
            cols,
            name: "Untitled".to_string(),
        }
    }

    pub fn get_cell(&self, addr: CellAddress) -> &Cell {
        static DEFAULT_CELL: Cell = Cell {
            value: CellValue::Empty,
            style: crate::cell::CellStyle {
                bold: false,
                italic: false,
            },
        };

        self.cells.get(&addr).unwrap_or(&DEFAULT_CELL)
    }

    pub fn set_cell(&mut self, addr: CellAddress, cell: Cell) {
        if addr.row >= self.rows {
            self.rows = addr.row + 1;
        }
        if addr.col >= self.cols {
            self.cols = addr.col + 1;
        }
        self.cells.insert(addr, cell);
    }

    pub fn delete_cell(&mut self, addr: CellAddress) {
        self.cells.remove(&addr);
    }

    pub fn add_row(&mut self) {
        self.rows += 1;
    }

    pub fn add_col(&mut self) {
        self.cols += 1;
    }

    pub fn delete_row(&mut self, row: usize) {
        if self.rows <= 1 {
            return;
        }

        // Remove todas as células da linha
        let to_remove: Vec<_> = self.cells
            .keys()
            .filter(|addr| addr.row == row)
            .copied()
            .collect();

        for addr in to_remove {
            self.cells.remove(&addr);
        }

        // Move células acima da linha deletada para baixo
        let to_move: Vec<_> = self.cells
            .iter()
            .filter(|(addr, _)| addr.row > row)
            .map(|(addr, cell)| (*addr, cell.clone()))
            .collect();

        for (addr, cell) in to_move {
            self.cells.remove(&addr);
            self.cells.insert(
                CellAddress::new(addr.row - 1, addr.col),
                cell,
            );
        }

        self.rows -= 1;
    }

    pub fn delete_col(&mut self, col: usize) {
        if self.cols <= 1 {
            return;
        }

        // Remove todas as células da coluna
        let to_remove: Vec<_> = self.cells
            .keys()
            .filter(|addr| addr.col == col)
            .copied()
            .collect();

        for addr in to_remove {
            self.cells.remove(&addr);
        }

        // Move células à direita da coluna deletada para esquerda
        let to_move: Vec<_> = self.cells
            .iter()
            .filter(|(addr, _)| addr.col > col)
            .map(|(addr, cell)| (*addr, cell.clone()))
            .collect();

        for (addr, cell) in to_move {
            self.cells.remove(&addr);
            self.cells.insert(
                CellAddress::new(addr.row, addr.col - 1),
                cell,
            );
        }

        self.cols -= 1;
    }

    pub fn clear(&mut self) {
        self.cells.clear();
    }
}

impl Default for Sheet {
    fn default() -> Self {
        Self::new(100, 26) // 100 linhas, 26 colunas (A-Z)
    }
}
