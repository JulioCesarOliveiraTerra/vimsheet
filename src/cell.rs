use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CellValue {
    Empty,
    Text(String),
    Number(f64),
    Formula(String, Option<f64>), // Fórmula e resultado calculado
}

impl CellValue {
    pub fn display(&self) -> String {
        match self {
            CellValue::Empty => String::new(),
            CellValue::Text(s) => s.clone(),
            CellValue::Number(n) => format!("{}", n),
            CellValue::Formula(formula, result) => {
                if let Some(r) = result {
                    format!("{}", r)
                } else {
                    formula.clone()
                }
            }
        }
    }

    pub fn raw_value(&self) -> String {
        match self {
            CellValue::Empty => String::new(),
            CellValue::Text(s) => s.clone(),
            CellValue::Number(n) => format!("{}", n),
            CellValue::Formula(formula, _) => formula.clone(),
        }
    }

    pub fn is_formula(&self) -> bool {
        matches!(self, CellValue::Formula(_, _))
    }

    pub fn from_string(s: String) -> Self {
        if s.is_empty() {
            return CellValue::Empty;
        }

        if s.starts_with('=') {
            return CellValue::Formula(s, None);
        }

        if let Ok(n) = s.parse::<f64>() {
            return CellValue::Number(n);
        }

        CellValue::Text(s)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cell {
    pub value: CellValue,
    pub style: CellStyle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CellStyle {
    pub bold: bool,
    pub italic: bool,
}

impl Default for CellStyle {
    fn default() -> Self {
        Self {
            bold: false,
            italic: false,
        }
    }
}

impl Cell {
    pub fn new() -> Self {
        Self {
            value: CellValue::Empty,
            style: CellStyle::default(),
        }
    }

    pub fn with_value(value: CellValue) -> Self {
        Self {
            value,
            style: CellStyle::default(),
        }
    }
}

impl Default for Cell {
    fn default() -> Self {
        Self::new()
    }
}
