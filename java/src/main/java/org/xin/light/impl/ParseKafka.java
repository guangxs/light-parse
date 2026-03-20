package org.xin.light.impl;

import com.alibaba.fastjson2.JSONArray;
import com.alibaba.fastjson2.JSONObject;
import org.apache.commons.lang3.StringUtils;
import org.apache.poi.ss.usermodel.Row;
import org.xin.light.IParse;
import org.xin.light.ParseUtil;
import org.xin.light.model.KafkaEntity;

import java.util.HashSet;
import java.util.Map;
import java.util.Objects;
import java.util.Set;

public class ParseKafka implements IParse<KafkaEntity> {
    @Override
    public String sheetName() {
        return "Kafka";
    }

    @Override
    public boolean filter(String line) {
        return StringUtils.containsAny(line, "(kafka_consumer)收到消息", "(kafka_consumer)消息处理完成");
    }

    @Override
    public KafkaEntity parse(String line, Map<String, KafkaEntity> map) {
        if (line.contains("(kafka_consumer)收到消息")) {
            KafkaEntity entity = new KafkaEntity();
            int idx = line.indexOf("(kafka_consumer)");
            entity.batchId = ParseUtil.extractBatchIdBefore(line, idx);
            entity.value = ParseUtil.extractKafkaConsumerRecordValue(line);
            entity.time = ParseUtil.extractTime(line);

            JSONObject parse = JSONObject.parse(entity.value);
            entity.itemId = parse.getString("itemId");
            entity.subjectCode = parse.getString("subjectCode");
            entity.eventType = parse.getString("eventType");

            JSONObject rxzf = parse.getJSONObject("RXZF");
            if (Objects.nonNull(rxzf)) {
                entity.tgh = rxzf.getString("TGH");
                JSONArray sqDVPAccounts = rxzf.getJSONArray("sqDVPAccount");
                if (Objects.nonNull(sqDVPAccounts) && !sqDVPAccounts.isEmpty()) {
                    Set<String> tradeaccnos = new HashSet<>();
                    for (Object o : sqDVPAccounts) {
                        JSONObject sqDVPAccount = JSONObject.from(o);
                        if (Objects.nonNull(sqDVPAccount)) {
                            String tradeaccno = sqDVPAccount.getString("TRADEACCNO");
                            if (StringUtils.isNotBlank(tradeaccno)) {
                                tradeaccnos.add(tradeaccno);
                            }
                        }
                    }
                    entity.sqDVPAccount = StringUtils.join(",", tradeaccnos);
                }
                JSONArray zzDVPAccounts = rxzf.getJSONArray("zzDVPAccount");
                if (Objects.nonNull(zzDVPAccounts) && !zzDVPAccounts.isEmpty()) {
                    Set<String> tradeaccnos = new HashSet<>();
                    for (Object o : zzDVPAccounts) {
                        JSONObject zzDVPAccount = JSONObject.from(o);
                        if (Objects.nonNull(zzDVPAccount)) {
                            String tradeaccno = zzDVPAccount.getString("TRADEACCNO");
                            if (StringUtils.isNotBlank(tradeaccno)) {
                                tradeaccnos.add(tradeaccno);
                            }
                        }
                    }
                    entity.zzDVPAccount = StringUtils.join(",", tradeaccnos);
                }

                JSONArray tgFeeAccounts = rxzf.getJSONArray("tgFeeAccount");
                if (Objects.nonNull(tgFeeAccounts) && !tgFeeAccounts.isEmpty()) {
                    Set<String> tradeaccnos = new HashSet<>();
                    for (Object o : tgFeeAccounts) {
                        JSONObject tgFeeAccount = JSONObject.from(o);
                        if (Objects.nonNull(tgFeeAccount)) {
                            String tradeaccno = tgFeeAccount.getString("OPENACCNO");
                            if (StringUtils.isNotBlank(tradeaccno)) {
                                tradeaccnos.add(tradeaccno);
                            }
                        }
                    }
                    entity.tgFeeAccount = StringUtils.join(",", tradeaccnos);
                }
            }
            map.put(entity.batchId, entity);
            return null;
        } else {
            int idx = line.indexOf("(kafka_consumer)");
            String batchId = ParseUtil.extractBatchIdBefore(line, idx);
            if (!map.containsKey(batchId)) return null;
            KafkaEntity entity = map.get(batchId);
            entity.result = ParseUtil.extractKafkaResultValue(line, idx);
            if (StringUtils.length(entity.result) >= MAX_LEN) {
                entity.result = "data too long ...";
            }
            return entity;
        }
    }

    @Override
    public void writeHeader(Row row) {
        row.createCell(0).setCellValue("batchId");
        row.createCell(1).setCellValue("time");
        row.createCell(2).setCellValue("eventType");
        row.createCell(3).setCellValue("subjectCode");
        row.createCell(4).setCellValue("itemId");
        row.createCell(5).setCellValue("tgh");
        row.createCell(6).setCellValue("sqDVPAccount");
        row.createCell(7).setCellValue("zzDVPAccount");
        row.createCell(8).setCellValue("tgFeeAccount");
        row.createCell(9).setCellValue("value");
        row.createCell(10).setCellValue("result");
    }

    @Override
    public void write(Row row, KafkaEntity entity) {
        row.createCell(0).setCellValue(entity.batchId);
        row.createCell(1).setCellValue(entity.time);
        row.createCell(2).setCellValue(entity.eventType);
        row.createCell(3).setCellValue(entity.subjectCode);
        row.createCell(4).setCellValue(entity.itemId);
        row.createCell(5).setCellValue(entity.tgh);
        row.createCell(6).setCellValue(entity.sqDVPAccount);
        row.createCell(7).setCellValue(entity.zzDVPAccount);
        row.createCell(8).setCellValue(entity.tgFeeAccount);
        row.createCell(9).setCellValue(entity.value);
        row.createCell(10).setCellValue(entity.result);
    }
}
