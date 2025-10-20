use crate::cell::{Cell, CellValue};
use crate::sheet::{CellAddress, Sheet};
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;
use calamine::{Reader, open_workbook, Xlsx, Xls, Data};

pub struct FileIO;

impl FileIO {
    pub fn save(sheet: &Sheet, filename: &str) -> Result<(), String> {
        let file = File::create(filename)
            .map_err(|e| format!("Erro ao criar arquivo: {}", e))?;
        let writer = BufWriter::new(file);

        serde_json::to_writer_pretty(writer, sheet)
            .map_err(|e| format!("Erro ao salvar: {}", e))?;

        Ok(())
    }

    pub fn load(filename: &str) -> Result<Sheet, String> {
        let file = File::open(filename)
            .map_err(|e| format!("Erro ao abrir arquivo: {}", e))?;
        let reader = BufReader::new(file);

        let sheet = serde_json::from_reader(reader)
            .map_err(|e| format!("Erro ao carregar: {}", e))?;

        Ok(sheet)
    }

    pub fn export_csv(sheet: &Sheet, filename: &str) -> Result<(), String> {
        let mut writer = csv::Writer::from_path(filename)
            .map_err(|e| format!("Erro ao criar CSV: {}", e))?;

        for row in 0..sheet.rows {
            let mut record = Vec::new();
            for col in 0..sheet.cols {
                let addr = CellAddress::new(row, col);
                let cell = sheet.get_cell(addr);
                record.push(cell.value.display());
            }
            writer.write_record(&record)
                .map_err(|e| format!("Erro ao escrever linha: {}", e))?;
        }

        writer.flush()
            .map_err(|e| format!("Erro ao finalizar CSV: {}", e))?;

        Ok(())
    }

    pub fn import_csv(filename: &str) -> Result<Sheet, String> {
        let mut reader = csv::Reader::from_path(filename)
            .map_err(|e| format!("Erro ao abrir CSV: {}", e))?;

        let mut sheet = Sheet::new(0, 0);
        let mut max_cols = 0;

        for (row_idx, result) in reader.records().enumerate() {
            let record = result
                .map_err(|e| format!("Erro ao ler linha {}: {}", row_idx + 1, e))?;

            max_cols = max_cols.max(record.len());

            for (col_idx, field) in record.iter().enumerate() {
                let addr = CellAddress::new(row_idx, col_idx);
                let value = CellValue::from_string(field.to_string());
                sheet.set_cell(addr, Cell::with_value(value));
            }
        }

        // Ajusta dimensões da planilha
        if sheet.rows == 0 {
            sheet.rows = 1;
        }
        if sheet.cols == 0 {
            sheet.cols = 1;
        }

        Ok(sheet)
    }

    pub fn import_excel_xlsx(filename: &str) -> Result<Sheet, String> {
        let mut workbook: Xlsx<_> = open_workbook(filename)
            .map_err(|e| format!("Erro ao abrir arquivo Excel XLSX: {}", e))?;

        // Pega a primeira planilha
        let sheet_names = workbook.sheet_names();
        if sheet_names.is_empty() {
            return Err("Arquivo Excel não contém planilhas".to_string());
        }

        let sheet_name = sheet_names[0].clone();
        let range = workbook
            .worksheet_range(&sheet_name)
            .map_err(|e| format!("Erro ao ler planilha: {}", e))?;

        let mut sheet = Sheet::new(0, 0);
        sheet.name = sheet_name;

        let (rows, cols) = range.get_size();

        for row_idx in 0..rows {
            for col_idx in 0..cols {
                if let Some(cell_data) = range.get((row_idx, col_idx)) {
                    let addr = CellAddress::new(row_idx, col_idx);
                    let value = match cell_data {
                        Data::Empty => CellValue::Empty,
                        Data::String(s) => {
                            let text = s.to_string();
                            // Se começa com =, é uma fórmula
                            if text.starts_with('=') {
                                CellValue::Formula(text, None)
                            } else {
                                CellValue::Text(text)
                            }
                        },
                        Data::Float(f) => CellValue::Number(*f),
                        Data::Int(i) => CellValue::Number(*i as f64),
                        Data::Bool(b) => CellValue::Text(b.to_string()),
                        Data::Error(e) => CellValue::Text(format!("ERROR: {:?}", e)),
                        _ => CellValue::Empty,
                    };
                    sheet.set_cell(addr, Cell::with_value(value));
                }
            }
        }

        // Ajusta dimensões
        if sheet.rows == 0 {
            sheet.rows = 1;
        }
        if sheet.cols == 0 {
            sheet.cols = 1;
        }

        Ok(sheet)
    }

    pub fn import_excel_xls(filename: &str) -> Result<Sheet, String> {
        let mut workbook: Xls<_> = open_workbook(filename)
            .map_err(|e| format!("Erro ao abrir arquivo Excel XLS: {}", e))?;

        // Pega a primeira planilha
        let sheet_names = workbook.sheet_names();
        if sheet_names.is_empty() {
            return Err("Arquivo Excel não contém planilhas".to_string());
        }

        let sheet_name = sheet_names[0].clone();
        let range = workbook
            .worksheet_range(&sheet_name)
            .map_err(|e| format!("Erro ao ler planilha: {}", e))?;

        let mut sheet = Sheet::new(0, 0);
        sheet.name = sheet_name;

        let (rows, cols) = range.get_size();

        for row_idx in 0..rows {
            for col_idx in 0..cols {
                if let Some(cell_data) = range.get((row_idx, col_idx)) {
                    let addr = CellAddress::new(row_idx, col_idx);
                    let value = match cell_data {
                        Data::Empty => CellValue::Empty,
                        Data::String(s) => {
                            let text = s.to_string();
                            // Se começa com =, é uma fórmula
                            if text.starts_with('=') {
                                CellValue::Formula(text, None)
                            } else {
                                CellValue::Text(text)
                            }
                        },
                        Data::Float(f) => CellValue::Number(*f),
                        Data::Int(i) => CellValue::Number(*i as f64),
                        Data::Bool(b) => CellValue::Text(b.to_string()),
                        Data::Error(e) => CellValue::Text(format!("ERROR: {:?}", e)),
                        _ => CellValue::Empty,
                    };
                    sheet.set_cell(addr, Cell::with_value(value));
                }
            }
        }

        // Ajusta dimensões
        if sheet.rows == 0 {
            sheet.rows = 1;
        }
        if sheet.cols == 0 {
            sheet.cols = 1;
        }

        Ok(sheet)
    }

    pub fn detect_format(filename: &str) -> FileFormat {
        let path = Path::new(filename);
        if let Some(ext) = path.extension() {
            match ext.to_str() {
                Some("csv") => FileFormat::CSV,
                Some("json") => FileFormat::JSON,
                Some("xlsx") => FileFormat::XLSX,
                Some("xls") => FileFormat::XLS,
                _ => FileFormat::JSON,
            }
        } else {
            FileFormat::JSON
        }
    }

    pub fn load_file(filename: &str) -> Result<Sheet, String> {
        let format = Self::detect_format(filename);
        match format {
            FileFormat::JSON => Self::load(filename),
            FileFormat::CSV => Self::import_csv(filename),
            FileFormat::XLSX => Self::import_excel_xlsx(filename),
            FileFormat::XLS => Self::import_excel_xls(filename),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum FileFormat {
    JSON,
    CSV,
    XLSX,
    XLS,
}
