use crate::sheet::{Sheet, CellAddress};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GraphType {
    Line,
    Bar,
    Pie,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Graph {
    pub graph_type: GraphType,
    pub title: String,
    pub data: Vec<(String, f64)>, // (label, value)
}

impl Graph {
    pub fn new(graph_type: GraphType, title: String) -> Self {
        Self {
            graph_type,
            title,
            data: Vec::new(),
        }
    }

    /// Cria gráfico a partir de um range de células
    /// Range deve ter 2 colunas: labels (coluna 1) e valores (coluna 2)
    pub fn from_range(
        sheet: &Sheet,
        start: CellAddress,
        end: CellAddress,
        graph_type: GraphType,
        title: String,
    ) -> Result<Self, String> {
        let min_row = start.row.min(end.row);
        let max_row = start.row.max(end.row);
        let min_col = start.col.min(end.col);
        let max_col = start.col.max(end.col);

        // Valida que há pelo menos 2 colunas
        if max_col - min_col < 1 {
            return Err("Range precisa ter pelo menos 2 colunas (labels e valores)".to_string());
        }

        let mut graph = Self::new(graph_type, title);

        // Coluna 1: labels, Coluna 2: valores
        for row in min_row..=max_row {
            let label_addr = CellAddress::new(row, min_col);
            let value_addr = CellAddress::new(row, min_col + 1);

            let label = sheet.get_cell(label_addr).value.display();
            let value_str = sheet.get_cell(value_addr).value.display();

            // Tenta converter para número
            if let Ok(value) = value_str.parse::<f64>() {
                graph.data.push((label, value));
            } else {
                // Se não conseguir converter, ignora a linha
                continue;
            }
        }

        if graph.data.is_empty() {
            return Err("Nenhum dado válido encontrado no range".to_string());
        }

        Ok(graph)
    }

    /// Exporta gráfico como JSON
    pub fn save_json(&self, filename: &str) -> Result<(), String> {
        let file = File::create(filename)
            .map_err(|e| format!("Erro ao criar arquivo: {}", e))?;

        serde_json::to_writer_pretty(file, self)
            .map_err(|e| format!("Erro ao salvar JSON: {}", e))?;

        Ok(())
    }

    /// Exporta dados do gráfico como CSV
    pub fn save_csv(&self, filename: &str) -> Result<(), String> {
        let mut file = File::create(filename)
            .map_err(|e| format!("Erro ao criar arquivo: {}", e))?;

        writeln!(file, "Label,Value")
            .map_err(|e| format!("Erro ao escrever header: {}", e))?;

        for (label, value) in &self.data {
            writeln!(file, "\"{}\",{}", label, value)
                .map_err(|e| format!("Erro ao escrever linha: {}", e))?;
        }

        Ok(())
    }

    /// Gera representação ASCII do gráfico
    pub fn render_ascii(&self) -> String {
        match self.graph_type {
            GraphType::Line => self.render_line_ascii(),
            GraphType::Bar => self.render_bar_ascii(),
            GraphType::Pie => self.render_pie_ascii(),
        }
    }

    fn render_bar_ascii(&self) -> String {
        if self.data.is_empty() {
            return "Sem dados".to_string();
        }

        let max_value = self.data.iter()
            .map(|(_, v)| *v)
            .max_by(|a, b| a.partial_cmp(b).unwrap())
            .unwrap_or(1.0);

        let max_bar_width = 40;
        let mut result = format!("{}\n{}\n\n", self.title, "=".repeat(self.title.len()));

        for (label, value) in &self.data {
            let bar_width = ((value / max_value) * max_bar_width as f64) as usize;
            let bar = "█".repeat(bar_width);
            result.push_str(&format!("{:15} │{} {:.2}\n", label, bar, value));
        }

        result
    }

    fn render_line_ascii(&self) -> String {
        if self.data.is_empty() {
            return "Sem dados".to_string();
        }

        let mut result = format!("{}\n{}\n\n", self.title, "=".repeat(self.title.len()));

        let max_value = self.data.iter()
            .map(|(_, v)| *v)
            .max_by(|a, b| a.partial_cmp(b).unwrap())
            .unwrap_or(1.0);

        let height = 10;
        let width = self.data.len();

        // Cria grid
        let mut grid = vec![vec![' '; width * 2]; height];

        // Plota pontos
        for (i, (_, value)) in self.data.iter().enumerate() {
            let y = height - 1 - ((value / max_value) * (height - 1) as f64) as usize;
            let x = i * 2;
            if x < width * 2 && y < height {
                grid[y][x] = '●';

                // Conecta com linha se não for o primeiro ponto
                if i > 0 {
                    grid[y][x - 1] = '─';
                }
            }
        }

        // Renderiza grid
        for row in grid {
            result.push_str("  │");
            for c in row {
                result.push(c);
            }
            result.push('\n');
        }

        // Eixo X
        result.push_str("  └");
        result.push_str(&"─".repeat(width * 2));
        result.push('\n');
        result.push_str("   ");
        for (label, _) in &self.data {
            result.push_str(&format!("{:<2}", label.chars().next().unwrap_or(' ')));
        }
        result.push('\n');

        result
    }

    fn render_pie_ascii(&self) -> String {
        if self.data.is_empty() {
            return "Sem dados".to_string();
        }

        let total: f64 = self.data.iter().map(|(_, v)| v).sum();
        let mut result = format!("{}\n{}\n\n", self.title, "=".repeat(self.title.len()));

        for (label, value) in &self.data {
            let percentage = (value / total) * 100.0;
            let bar_width = (percentage / 2.0) as usize; // 50 chars = 100%
            let bar = "█".repeat(bar_width);
            result.push_str(&format!(
                "{:15} │{} {:.1}% ({:.2})\n",
                label, bar, percentage, value
            ));
        }

        result
    }

    /// Exporta gráfico como ASCII art em arquivo de texto
    pub fn save_ascii(&self, filename: &str) -> Result<(), String> {
        let ascii_art = self.render_ascii();
        let mut file = File::create(filename)
            .map_err(|e| format!("Erro ao criar arquivo: {}", e))?;

        file.write_all(ascii_art.as_bytes())
            .map_err(|e| format!("Erro ao escrever arquivo: {}", e))?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graph_creation() {
        let mut graph = Graph::new(GraphType::Bar, "Teste".to_string());
        graph.data.push(("A".to_string(), 10.0));
        graph.data.push(("B".to_string(), 20.0));
        graph.data.push(("C".to_string(), 15.0));

        assert_eq!(graph.data.len(), 3);
    }

    #[test]
    fn test_bar_chart_render() {
        let mut graph = Graph::new(GraphType::Bar, "Vendas".to_string());
        graph.data.push(("Jan".to_string(), 100.0));
        graph.data.push(("Fev".to_string(), 150.0));

        let ascii = graph.render_ascii();
        assert!(ascii.contains("Vendas"));
        assert!(ascii.contains("Jan"));
    }
}
