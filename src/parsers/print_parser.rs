use crate::parsers::AbstractParse;
use rust_xlsxwriter::Worksheet;
#[derive(Clone)]
pub struct PrintParser;
impl AbstractParse for PrintParser {
    fn sheet_name(&self) -> &str {
        "Print"
    }
    fn filter(&self, _line: &str) -> bool {
        true
    }
    fn parse(
        &self,
        line: &str,
        _map: &mut std::collections::HashMap<String, Box<dyn std::any::Any>>,
    ) -> Option<Box<dyn std::any::Any>> {
        Some(Box::new(line.to_string()))
    }
    fn write_header(&self, worksheet: &mut Worksheet) {
        worksheet.write_string(0, 0, "content").unwrap();
    }
    fn write(&self, worksheet: &mut Worksheet, row: u32, data: &dyn std::any::Any) {
        if let Some(content) = data.downcast_ref::<String>() {
            // worksheet.write_string(row, 0, content).unwrap();
            println!("write line: {:?}", content);
        }
    }
}
