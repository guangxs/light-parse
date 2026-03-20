use rust_xlsxwriter::Worksheet;
pub trait AbstractParse {
    fn sheet_name(&self) -> &str;
    fn filter(&self, line: &str) -> bool;
    fn parse(
        &self,
        line: &str,
        map: &mut std::collections::HashMap<String, Box<dyn std::any::Any>>,
    ) -> Option<Box<dyn std::any::Any>>;
    fn write_header(&self, worksheet: &mut Worksheet);
    fn write(&self, worksheet: &mut Worksheet, row: u32, data: &dyn std::any::Any);
}
pub mod api_parser;
pub mod kafka_parser;
pub mod print_parser;
pub fn get_all_parsers() -> Vec<Box<dyn AbstractParse>> {
    vec![
        Box::new(api_parser::ApiParser),
        Box::new(kafka_parser::KafkaParser),
        // Box::new(print_parser::PrintParser),
    ]
}
