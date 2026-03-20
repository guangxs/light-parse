use crate::model::entity::ApiEntity;
use crate::parsers::AbstractParse;
use crate::util::parse_util;
use rust_xlsxwriter::Worksheet;
use serde_json::Value;
#[derive(Clone)]
pub struct ApiParser;
impl AbstractParse for ApiParser {
    fn sheet_name(&self) -> &str {
        "Api"
    }
    fn filter(&self, line: &str) -> bool {
        line.contains("(api_consumer)收到消息 路由=")
            || line.contains("(api_consumer)消息处理完成，返回数据")
    }
    fn parse(
        &self,
        line: &str,
        map: &mut std::collections::HashMap<String, Box<dyn std::any::Any>>,
    ) -> Option<Box<dyn std::any::Any>> {
        if line.contains("(api_consumer)收到消息 路由=") {
            let mut entity = ApiEntity {
                entity: crate::model::entity::Entity {
                    batch_id: "".to_string(),
                    time: "".to_string(),
                    value: "".to_string(),
                    result: "".to_string(),
                },
                router: "".to_string(),
                detail_no: "".to_string(),
                pay_time: "".to_string(),
                fund_code: "".to_string(),
                amount: "".to_string(),
                info: "".to_string(),
            };
            if let Some(idx) = line.find("(api_consumer)") {
                if let Some(batch_id) = parse_util::extract_batch_id_before(line, idx) {
                    entity.entity.batch_id = batch_id.clone();
                    if let Some(value) = parse_util::extract_consumer_record_value(line) {
                        entity.entity.value = value;
                    }
                    if let Some(time) = parse_util::extract_time(line) {
                        entity.entity.time = time;
                    }
                    if let Some(router) = parse_util::get_router(line) {
                        entity.router = router;
                    }
                    if entity.router.eq_ignore_ascii_case("B08Out2Lsin001") {
                        if let Ok(json) = serde_json::from_str::<Value>(&entity.entity.value) {
                            if let Some(content) = json.get("Content").and_then(|v| v.as_object()) {
                                if let Some(c0003) = content.get("C0003").and_then(|v| v.as_str()) {
                                    entity.detail_no = c0003.to_string();
                                }
                                if let Some(c0004) = content.get("C0004").and_then(|v| v.as_str()) {
                                    entity.pay_time = c0004.to_string();
                                }
                                if let Some(c0001) = content.get("C0001").and_then(|v| v.as_str()) {
                                    entity.fund_code = c0001.to_string();
                                }
                                if let Some(record) =
                                    content.get("Record").and_then(|v| v.as_array())
                                {
                                    if !record.is_empty() {
                                        if let Some(first_record) = record[0].as_object() {
                                            if let Some(c0019) = first_record.get("C0019") {
                                                if let Some(s) = c0019.as_str() {
                                                    entity.amount = s.to_string();
                                                } else if let Some(n) = c0019.as_f64() {
                                                    entity.amount = n.to_string();
                                                } else if let Some(n) = c0019.as_i64() {
                                                    entity.amount = n.to_string();
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    map.insert(entity.entity.batch_id.clone(), Box::new(entity));
                }
            }
            None
        } else {
            if let Some(idx) = line.find("(api_consumer)消息处理完成，返回数据") {
                if let Some(batch_id) = parse_util::extract_batch_id_before(line, idx) {
                    if let Some(mut data) = map.remove(&batch_id) {
                        if let Some(entity) = data.downcast_mut::<ApiEntity>() {
                            if let Some(result) = parse_util::extract_api_result(line) {
                                entity.entity.result = result.clone();
                                if let Some(info) =
                                    parse_util::extract_api_result_value(line, &result)
                                {
                                    entity.info = info;
                                }
                            }
                            if entity.entity.result.len() >= 32767 {
                                entity.entity.result = "数据超长，请查看原始日志".to_string();
                            }
                            let cloned_entity = entity.clone();
                            return Some(Box::new(cloned_entity));
                        }
                    }
                }
            }
            None
        }
    }
    fn write_header(&self, worksheet: &mut Worksheet) {
        let headers = [
            "batchId", "router", "time", "payTime", "fundCode", "amount", "detailNo", "value",
            "result", "info",
        ];
        for (col, header) in headers.iter().enumerate() {
            worksheet.write_string(0, col as u16, *header).unwrap();
        }
    }
    fn write(&self, worksheet: &mut Worksheet, row: u32, data: &dyn std::any::Any) {
        if let Some(entity) = data.downcast_ref::<ApiEntity>() {
            worksheet
                .write_string(row, 0, &entity.entity.batch_id)
                .unwrap();
            worksheet.write_string(row, 1, &entity.router).unwrap();
            worksheet.write_string(row, 2, &entity.entity.time).unwrap();
            worksheet.write_string(row, 3, &entity.pay_time).unwrap();
            worksheet.write_string(row, 4, &entity.fund_code).unwrap();
            worksheet.write_string(row, 5, &entity.amount).unwrap();
            worksheet.write_string(row, 6, &entity.detail_no).unwrap();
            worksheet
                .write_string(row, 7, &entity.entity.value)
                .unwrap();
            worksheet
                .write_string(row, 8, &entity.entity.result)
                .unwrap();
            worksheet.write_string(row, 9, &entity.info).unwrap();
        }
    }
}
