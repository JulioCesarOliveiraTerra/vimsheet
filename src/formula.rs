use crate::sheet::{CellAddress, Sheet};
use crate::cell::CellValue;

pub struct FormulaEvaluator;

impl FormulaEvaluator {
    pub fn evaluate(formula: &str, sheet: &Sheet) -> Result<f64, String> {
        if !formula.starts_with('=') {
            return Err("Fórmula deve começar com '='".to_string());
        }

        let formula = &formula[1..].trim().to_uppercase();

        // SUM(A1:A10)
        if formula.starts_with("SUM(") && formula.ends_with(')') {
            return Self::eval_sum(&formula[4..formula.len() - 1], sheet);
        }

        // AVG(A1:A10)
        if formula.starts_with("AVG(") && formula.ends_with(')') {
            return Self::eval_avg(&formula[4..formula.len() - 1], sheet);
        }

        // COUNT(A1:A10)
        if formula.starts_with("COUNT(") && formula.ends_with(')') {
            return Self::eval_count(&formula[6..formula.len() - 1], sheet);
        }

        // MAX(A1:A10)
        if formula.starts_with("MAX(") && formula.ends_with(')') {
            return Self::eval_max(&formula[4..formula.len() - 1], sheet);
        }

        // MIN(A1:A10)
        if formula.starts_with("MIN(") && formula.ends_with(')') {
            return Self::eval_min(&formula[4..formula.len() - 1], sheet);
        }

        // Referência de célula simples (=A1)
        if let Some(addr) = CellAddress::from_a1(formula) {
            return Self::get_cell_number(addr, sheet);
        }

        // Expressões simples (=A1+B1, =A1*2, etc)
        if let Ok(result) = Self::eval_expression(formula, sheet) {
            return Ok(result);
        }

        Err(format!("Fórmula não reconhecida: {}", formula))
    }

    fn eval_sum(range: &str, sheet: &Sheet) -> Result<f64, String> {
        let values = Self::parse_range(range, sheet)?;
        Ok(values.iter().sum())
    }

    fn eval_avg(range: &str, sheet: &Sheet) -> Result<f64, String> {
        let values = Self::parse_range(range, sheet)?;
        if values.is_empty() {
            return Ok(0.0);
        }
        Ok(values.iter().sum::<f64>() / values.len() as f64)
    }

    fn eval_count(range: &str, sheet: &Sheet) -> Result<f64, String> {
        let values = Self::parse_range(range, sheet)?;
        Ok(values.len() as f64)
    }

    fn eval_max(range: &str, sheet: &Sheet) -> Result<f64, String> {
        let values = Self::parse_range(range, sheet)?;
        values
            .iter()
            .copied()
            .max_by(|a, b| a.partial_cmp(b).unwrap())
            .ok_or_else(|| "Range vazio".to_string())
    }

    fn eval_min(range: &str, sheet: &Sheet) -> Result<f64, String> {
        let values = Self::parse_range(range, sheet)?;
        values
            .iter()
            .copied()
            .min_by(|a, b| a.partial_cmp(b).unwrap())
            .ok_or_else(|| "Range vazio".to_string())
    }

    fn parse_range(range: &str, sheet: &Sheet) -> Result<Vec<f64>, String> {
        let parts: Vec<&str> = range.split(':').collect();

        if parts.len() == 2 {
            // Range (A1:A10)
            let start = CellAddress::from_a1(parts[0])
                .ok_or_else(|| format!("Endereço inválido: {}", parts[0]))?;
            let end = CellAddress::from_a1(parts[1])
                .ok_or_else(|| format!("Endereço inválido: {}", parts[1]))?;

            let mut values = Vec::new();

            if start.col == end.col {
                // Range vertical
                for row in start.row..=end.row {
                    let addr = CellAddress::new(row, start.col);
                    if let Ok(val) = Self::get_cell_number(addr, sheet) {
                        values.push(val);
                    }
                }
            } else if start.row == end.row {
                // Range horizontal
                for col in start.col..=end.col {
                    let addr = CellAddress::new(start.row, col);
                    if let Ok(val) = Self::get_cell_number(addr, sheet) {
                        values.push(val);
                    }
                }
            } else {
                // Range 2D
                for row in start.row..=end.row {
                    for col in start.col..=end.col {
                        let addr = CellAddress::new(row, col);
                        if let Ok(val) = Self::get_cell_number(addr, sheet) {
                            values.push(val);
                        }
                    }
                }
            }

            Ok(values)
        } else if parts.len() == 1 {
            // Célula única
            let addr = CellAddress::from_a1(parts[0])
                .ok_or_else(|| format!("Endereço inválido: {}", parts[0]))?;
            let val = Self::get_cell_number(addr, sheet)?;
            Ok(vec![val])
        } else {
            Err("Range inválido".to_string())
        }
    }

    fn get_cell_number(addr: CellAddress, sheet: &Sheet) -> Result<f64, String> {
        let cell = sheet.get_cell(addr);
        match &cell.value {
            CellValue::Number(n) => Ok(*n),
            CellValue::Formula(_, Some(result)) => Ok(*result),
            CellValue::Empty => Ok(0.0),
            _ => Err(format!("Célula {} não contém número", addr.to_a1())),
        }
    }

    fn eval_expression(expr: &str, sheet: &Sheet) -> Result<f64, String> {
        // Parser simples para expressões como A1+B1, A1*2, etc
        let expr = expr.replace(" ", "");

        // Tenta operações binárias
        for (i, c) in expr.chars().enumerate() {
            if matches!(c, '+' | '-' | '*' | '/') {
                let left = &expr[..i];
                let right = &expr[i + 1..];

                let left_val = if let Some(addr) = CellAddress::from_a1(left) {
                    Self::get_cell_number(addr, sheet)?
                } else {
                    left.parse::<f64>()
                        .map_err(|_| format!("Valor inválido: {}", left))?
                };

                let right_val = if let Some(addr) = CellAddress::from_a1(right) {
                    Self::get_cell_number(addr, sheet)?
                } else {
                    right.parse::<f64>()
                        .map_err(|_| format!("Valor inválido: {}", right))?
                };

                return match c {
                    '+' => Ok(left_val + right_val),
                    '-' => Ok(left_val - right_val),
                    '*' => Ok(left_val * right_val),
                    '/' => {
                        if right_val == 0.0 {
                            Err("Divisão por zero".to_string())
                        } else {
                            Ok(left_val / right_val)
                        }
                    }
                    _ => unreachable!(),
                };
            }
        }

        Err("Expressão inválida".to_string())
    }
}
