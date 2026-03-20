use crate::model::entity::KafkaEntity;
use crate::parsers::AbstractParse;
use crate::util::parse_util;
use rust_xlsxwriter::Worksheet;
use serde_json::Value;
use std::collections::HashSet;
#[derive(Clone)]
pub struct KafkaParser;
impl AbstractParse for KafkaParser {
    fn sheet_name(&self) -> &str {
        "Kafka"
    }
    fn filter(&self, line: &str) -> bool {
        line.contains("(kafka_consumer)收到消息") || line.contains("(kafka_consumer)消息处理完成")
    }
    fn parse(
        &self,
        line: &str,
        map: &mut std::collections::HashMap<String, Box<dyn std::any::Any>>,
    ) -> Option<Box<dyn std::any::Any>> {
        if line.contains("(kafka_consumer)收到消息") {
            let mut entity = KafkaEntity {
                entity: crate::model::entity::Entity {
                    batch_id: "".to_string(),
                    time: "".to_string(),
                    value: "".to_string(),
                    result: "".to_string(),
                },
                item_id: "".to_string(),
                subject_code: "".to_string(),
                event_type: "".to_string(),
                tgh: "".to_string(),
                sq_dvp_account: "".to_string(),
                zz_dvp_account: "".to_string(),
                tg_fee_account: "".to_string(),
            };
            if let Some(idx) = line.find("(kafka_consumer)") {
                if let Some(batch_id) = parse_util::extract_batch_id_before(line, idx) {
                    entity.entity.batch_id = batch_id.clone();
                    if let Some(value) = parse_util::extract_kafka_consumer_record_value(line) {
                        entity.entity.value = value;
                    }
                    if let Some(time) = parse_util::extract_time(line) {
                        entity.entity.time = time;
                    }
                    if let Ok(json) = serde_json::from_str::<Value>(&entity.entity.value) {
                        if let Some(item_id) = json.get("itemId").and_then(|v| v.as_str()) {
                            entity.item_id = item_id.to_string();
                        }
                        if let Some(subject_code) = json.get("subjectCode").and_then(|v| v.as_str())
                        {
                            entity.subject_code = subject_code.to_string();
                        }
                        if let Some(event_type) = json.get("eventType").and_then(|v| v.as_str()) {
                            entity.event_type = event_type.to_string();
                        }
                        if let Some(rxzf) = json.get("RXZF").and_then(|v| v.as_object()) {
                            if let Some(tgh) = rxzf.get("TGH").and_then(|v| v.as_str()) {
                                entity.tgh = tgh.to_string();
                            }
                            if let Some(sq_dvp_accounts) =
                                rxzf.get("sqDVPAccount").and_then(|v| v.as_array())
                            {
                                if !sq_dvp_accounts.is_empty() {
                                    let mut tradeaccnos = HashSet::new();
                                    for acc in sq_dvp_accounts {
                                        if let Some(acc_obj) = acc.as_object() {
                                            if let Some(tradeaccno) =
                                                acc_obj.get("TRADEACCNO").and_then(|v| v.as_str())
                                            {
                                                if !tradeaccno.is_empty() {
                                                    tradeaccnos.insert(tradeaccno.to_string());
                                                }
                                            }
                                        }
                                    }
                                    entity.sq_dvp_account =
                                        tradeaccnos.into_iter().collect::<Vec<_>>().join(",");
                                }
                            }
                            if let Some(zz_dvp_accounts) =
                                rxzf.get("zzDVPAccount").and_then(|v| v.as_array())
                            {
                                if !zz_dvp_accounts.is_empty() {
                                    let mut tradeaccnos = HashSet::new();
                                    for acc in zz_dvp_accounts {
                                        if let Some(acc_obj) = acc.as_object() {
                                            if let Some(tradeaccno) =
                                                acc_obj.get("TRADEACCNO").and_then(|v| v.as_str())
                                            {
                                                if !tradeaccno.is_empty() {
                                                    tradeaccnos.insert(tradeaccno.to_string());
                                                }
                                            }
                                        }
                                    }
                                    entity.zz_dvp_account =
                                        tradeaccnos.into_iter().collect::<Vec<_>>().join(",");
                                }
                            }
                            if let Some(tg_fee_accounts) =
                                rxzf.get("tgFeeAccount").and_then(|v| v.as_array())
                            {
                                if !tg_fee_accounts.is_empty() {
                                    let mut tradeaccnos = HashSet::new();
                                    for acc in tg_fee_accounts {
                                        if let Some(acc_obj) = acc.as_object() {
                                            if let Some(openaccno) =
                                                acc_obj.get("OPENACCNO").and_then(|v| v.as_str())
                                            {
                                                if !openaccno.is_empty() {
                                                    tradeaccnos.insert(openaccno.to_string());
                                                }
                                            }
                                        }
                                    }
                                    entity.tg_fee_account =
                                        tradeaccnos.into_iter().collect::<Vec<_>>().join(",");
                                }
                            }
                        }
                    }
                    map.insert(entity.entity.batch_id.clone(), Box::new(entity));
                }
            }
            None
        } else {
            if let Some(idx) = line.find("(kafka_consumer)") {
                if let Some(batch_id) = parse_util::extract_batch_id_before(line, idx) {
                    if let Some(mut data) = map.remove(&batch_id) {
                        if let Some(entity) = data.downcast_mut::<KafkaEntity>() {
                            if let Some(result) = parse_util::extract_kafka_result_value(line, idx)
                            {
                                entity.entity.result = result;
                            }
                            if entity.entity.result.len() >= 32767 {
                                entity.entity.result = "data too long ...".to_string();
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
            "batchId",
            "time",
            "eventType",
            "subjectCode",
            "itemId",
            "tgh",
            "sqDVPAccount",
            "zzDVPAccount",
            "tgFeeAccount",
            "value",
            "result",
        ];
        for (col, header) in headers.iter().enumerate() {
            worksheet.write_string(0, col as u16, *header).unwrap();
        }
    }
    fn write(&self, worksheet: &mut Worksheet, row: u32, data: &dyn std::any::Any) {
        if let Some(entity) = data.downcast_ref::<KafkaEntity>() {
            worksheet
                .write_string(row, 0, &entity.entity.batch_id)
                .unwrap();
            worksheet.write_string(row, 1, &entity.entity.time).unwrap();
            worksheet.write_string(row, 2, &entity.event_type).unwrap();
            worksheet
                .write_string(row, 3, &entity.subject_code)
                .unwrap();
            worksheet.write_string(row, 4, &entity.item_id).unwrap();
            worksheet.write_string(row, 5, &entity.tgh).unwrap();
            worksheet
                .write_string(row, 6, &entity.sq_dvp_account)
                .unwrap();
            worksheet
                .write_string(row, 7, &entity.zz_dvp_account)
                .unwrap();
            worksheet
                .write_string(row, 8, &entity.tg_fee_account)
                .unwrap();
            worksheet
                .write_string(row, 9, &entity.entity.value)
                .unwrap();
            worksheet
                .write_string(row, 10, &entity.entity.result)
                .unwrap();
        }
    }
}
