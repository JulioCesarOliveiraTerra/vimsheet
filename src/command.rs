use crate::editor::Editor;
use crate::graph::{Graph, GraphType};
use crate::sheet::CellAddress;

pub struct CommandExecutor;

impl CommandExecutor {
    pub fn execute(command: &str, editor: &mut Editor) -> Result<String, String> {
        let parts: Vec<&str> = command.split_whitespace().collect();
        if parts.is_empty() {
            return Ok(String::new());
        }

        match parts[0] {
            "q" | "quit" => {
                editor.should_quit = true;
                Ok("Saindo...".to_string())
            }
            "w" | "write" => {
                if parts.len() > 1 {
                    editor.filename = Some(parts[1].to_string());
                }
                editor.save()?;
                Ok(format!("Salvo: {:?}", editor.filename))
            }
            "wq" => {
                if parts.len() > 1 {
                    editor.filename = Some(parts[1].to_string());
                }
                editor.save()?;
                editor.should_quit = true;
                Ok("Salvo e saindo...".to_string())
            }
            "e" | "edit" => {
                if parts.len() < 2 {
                    return Err("Uso: :e <arquivo>".to_string());
                }
                editor.load(parts[1])?;
                Ok(format!("Carregado: {}", parts[1]))
            }
            "new" => {
                editor.new_sheet();
                Ok("Nova planilha criada".to_string())
            }
            "addrow" => {
                editor.sheet.add_row();
                Ok(format!("Linha adicionada. Total: {}", editor.sheet.rows))
            }
            "addcol" => {
                editor.sheet.add_col();
                Ok(format!("Coluna adicionada. Total: {}", editor.sheet.cols))
            }
            "delrow" => {
                let row = if parts.len() > 1 {
                    parts[1].parse::<usize>()
                        .map_err(|_| "Número de linha inválido".to_string())?
                        .saturating_sub(1)
                } else {
                    editor.cursor.row
                };
                editor.sheet.delete_row(row);
                Ok(format!("Linha {} deletada", row + 1))
            }
            "delcol" => {
                let col = if parts.len() > 1 {
                    // Converte letra para número (A=0, B=1, etc)
                    let col_str = parts[1].to_uppercase();
                    col_str.chars()
                        .next()
                        .and_then(|c| {
                            if c.is_ascii_uppercase() {
                                Some((c as usize) - ('A' as usize))
                            } else {
                                None
                            }
                        })
                        .ok_or("Coluna inválida".to_string())?
                } else {
                    editor.cursor.col
                };
                editor.sheet.delete_col(col);
                Ok(format!("Coluna deletada"))
            }
            "clear" => {
                editor.sheet.clear();
                Ok("Planilha limpa".to_string())
            }
            "csv" => {
                if parts.len() < 2 {
                    return Err("Uso: :csv <arquivo>".to_string());
                }
                editor.export_csv(parts[1])?;
                Ok(format!("Exportado para CSV: {}", parts[1]))
            }
            "graph" => {
                if parts.len() < 3 {
                    return Err("Uso: :graph <tipo> <range> [título]".to_string());
                }

                let graph_type = match parts[1].to_lowercase().as_str() {
                    "line" => GraphType::Line,
                    "bar" => GraphType::Bar,
                    "pie" => GraphType::Pie,
                    _ => return Err("Tipo inválido. Use: line, bar ou pie".to_string()),
                };

                // Parse range (ex: A1:B10)
                let range_parts: Vec<&str> = parts[2].split(':').collect();
                if range_parts.len() != 2 {
                    return Err("Range inválido. Use formato A1:B10".to_string());
                }

                let start = CellAddress::from_a1(range_parts[0])
                    .ok_or("Endereço inicial inválido".to_string())?;
                let end = CellAddress::from_a1(range_parts[1])
                    .ok_or("Endereço final inválido".to_string())?;

                // Título opcional
                let title = if parts.len() > 3 {
                    parts[3..].join(" ")
                } else {
                    "Gráfico".to_string()
                };

                let graph = Graph::from_range(&editor.sheet, start, end, graph_type, title)?;
                let ascii = graph.render_ascii();
                editor.current_graph = Some(graph);

                Ok(format!("Gráfico criado:\n\n{}", ascii))
            }
            "savegraph" => {
                if parts.len() < 2 {
                    return Err("Uso: :savegraph <arquivo>".to_string());
                }

                if let Some(ref graph) = editor.current_graph {
                    let filename = parts[1];
                    let ext = filename.split('.').last().unwrap_or("");

                    match ext {
                        "json" => graph.save_json(filename)?,
                        "csv" => graph.save_csv(filename)?,
                        "txt" => graph.save_ascii(filename)?,
                        _ => return Err("Extensão inválida. Use: .json, .csv ou .txt".to_string()),
                    }

                    Ok(format!("Gráfico salvo em: {}", filename))
                } else {
                    Err("Nenhum gráfico criado. Use :graph primeiro".to_string())
                }
            }
            "help" | "h" => {
                Ok(Self::help_text())
            }
            _ => Err(format!("Comando desconhecido: {}", parts[0])),
        }
    }

    fn help_text() -> String {
        r#"VimSheet - Comandos disponíveis:
:q, :quit          - Sair
:w [arquivo]       - Salvar (JSON)
:wq                - Salvar e sair
:e <arquivo>       - Abrir arquivo (JSON/CSV/XLSX/XLS)
:new               - Nova planilha
:addrow            - Adicionar linha
:addcol            - Adicionar coluna
:delrow [n]        - Deletar linha (atual ou n)
:delcol [A]        - Deletar coluna (atual ou A)
:clear             - Limpar planilha
:csv <arquivo>     - Exportar para CSV
:graph <tipo> <range> [título] - Criar gráfico (line/bar/pie)
                   Exemplo: :graph bar A1:B5 Vendas
:savegraph <arq>   - Salvar gráfico (.json/.csv/.txt)
:help, :h          - Ajuda

Modo Normal:
h,j,k,l - Mover cursor
gg      - Primeira linha
G       - Última linha
0       - Primeira coluna
$       - Última coluna
i       - Modo Insert
v       - Modo Visual
:       - Modo Command
dd      - Deletar linha
yy      - Copiar linha
p       - Colar
x       - Limpar célula
u       - Undo"#.to_string()
    }
}
