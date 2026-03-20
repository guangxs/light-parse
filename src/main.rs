use chrono::Local;
use rust_xlsxwriter::Workbook;
use std::collections::{HashMap, HashMap as RowCounter};
use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
mod model;
mod parsers;
mod util;
fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let input_dir = if args.len() > 1 { &args[1] } else { "." };
    let output_dir = if args.len() > 2 {
        &args[2]
    } else {
        "AllResult"
    };
    let input_dir_path = Path::new(input_dir);
    if !input_dir_path.exists() || !input_dir_path.is_dir() {
        eprintln!(
            "Error: Input directory does not exist or is not a directory: {}",
            input_dir
        );
        return Ok(());
    }
    fs::create_dir_all(output_dir)?;
    let parsers = parsers::get_all_parsers();
    let mut workbook = Workbook::new();
    for parser in &parsers {
        let sheet_name = parser.sheet_name();
        match workbook.worksheet_from_name(sheet_name) {
            Ok(worksheet) => {
                parser.write_header(worksheet);
            }
            Err(_) => {
                let mut worksheet = workbook.add_worksheet().set_name(sheet_name).unwrap();
                parser.write_header(&mut worksheet);
            }
        }
    }
    let input_files = fs::read_dir(input_dir_path)?;
    for entry in input_files {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            let path = entry.path();
            if path.extension().map_or(false, |ext| ext == "log") {
                println!("Processing file: {:?}", path.file_name().unwrap());
                process_log_file(&path, &mut workbook, &parsers)?;
            }
        }
    }
    let output_file_name = Local::now()
        .format("%Y年%m月%d日%H时%M分%S秒.xlsx")
        .to_string();
    let output_file_path = Path::new(output_dir).join(output_file_name);
    workbook.save(&output_file_path).unwrap();
    println!("Excel file generated successfully: {:?}", output_file_path);
    Ok(())
}
fn process_log_file(
    file_path: &Path,
    workbook: &mut Workbook,
    parsers: &[Box<dyn parsers::AbstractParse>],
) -> io::Result<()> {
    let file = fs::File::open(file_path)?;
    let reader = BufReader::new(file);
    let mut map: HashMap<String, Box<dyn std::any::Any>> = HashMap::new();
    let mut row_counters: RowCounter<String, u32> = HashMap::new();
    for line in reader.lines() {
        let line = line?;
        for parser in parsers {
            if parser.filter(&line) {
                if let Some(entity) = parser.parse(&line, &mut map) {
                    let sheet_name = parser.sheet_name();
                    if let Ok(worksheet) = workbook.worksheet_from_name(sheet_name) {
                        let row = row_counters.entry(sheet_name.to_string()).or_insert(1);
                        parser.write(worksheet, *row, &*entity);
                        *row += 1;
                    }
                }
            }
        }
    }
    Ok(())
}
