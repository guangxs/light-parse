package org.xin.light.impl;

import com.alibaba.fastjson2.JSONArray;
import com.alibaba.fastjson2.JSONObject;
import org.apache.commons.lang3.StringUtils;
import org.apache.poi.ss.usermodel.Row;
import org.xin.light.IParse;
import org.xin.light.ParseUtil;
import org.xin.light.model.ApiEntity;

import java.util.Map;

public class ParseApi implements IParse<ApiEntity> {
    @Override
    public String sheetName() {
        return "Api";
    }

    @Override
    public boolean filter(String line) {
        return StringUtils.containsAny(line, "(api_consumer)收到消息 路由=", "(api_consumer)消息处理完成，返回数据");
    }

    @Override
    public ApiEntity parse(String line, Map<String, ApiEntity> map) {
        if (line.contains("(api_consumer)收到消息 路由=")) {
            ApiEntity entity = new ApiEntity();
            int idx = line.indexOf("(api_consumer)");
            entity.batchId = ParseUtil.extractBatchIdBefore(line, idx);
            entity.value = ParseUtil.extractConsumerRecordValue(line);
            entity.time = ParseUtil.extractTime(line);
            entity.router = ParseUtil.getRouter(line);
            //特殊数据
            JSONObject content = JSONObject.of();
            if ("B08Out2Lsin001".equalsIgnoreCase(entity.router)) {
                //特殊数据
                JSONObject parse = JSONObject.parse(entity.value);
                content = parse.getJSONObject("Content");
            }

            entity.detailNo = content.getString("C0003");
            entity.payTime = content.getString("C0004");
            entity.fundCode = content.getString("C0001");

            JSONObject Record = JSONObject.of();
            if ("B08Out2Lsin001".equalsIgnoreCase(entity.router)) {
                JSONArray _record = content.getJSONArray("Record");
                if (!_record.isEmpty()) {
                    Record = content.getJSONArray("Record").getJSONObject(0);
                }
            }
            entity.amount = Record.getString("C0019");
            map.put(entity.batchId, entity);
            return null;
        } else {

            int idx = line.indexOf("(api_consumer)消息处理完成，返回数据");
            String batchId = ParseUtil.extractBatchIdBefore(line, idx);
            if (!map.containsKey(batchId)) return null;
            ApiEntity entity = map.get(batchId);
            entity.result = ParseUtil.extractApiResult(line);
            entity.info = ParseUtil.extractApiResultValue(line, entity.result);
            if (StringUtils.length(entity.result) >= MAX_LEN) {
                entity.result = "数据超长，请查看原始日志";
            }
            return entity;
        }
    }

    @Override
    public void writeHeader(Row row) {
        row.createCell(0).setCellValue("batchId");
        row.createCell(1).setCellValue("router");
        row.createCell(2).setCellValue("time");
        row.createCell(3).setCellValue("payTime");
        row.createCell(4).setCellValue("fundCode");
        row.createCell(5).setCellValue("amount");
        row.createCell(6).setCellValue("detailNo");
        row.createCell(7).setCellValue("value");
        row.createCell(8).setCellValue("result");
        row.createCell(9).setCellValue("info");
    }

    @Override
    public void write(Row row, ApiEntity entity) {
        row.createCell(0).setCellValue(entity.batchId);
        row.createCell(1).setCellValue(entity.router);
        row.createCell(2).setCellValue(entity.time);
        row.createCell(3).setCellValue(entity.payTime);
        row.createCell(4).setCellValue(entity.fundCode);
        row.createCell(5).setCellValue(entity.amount);
        row.createCell(6).setCellValue(entity.detailNo);
        row.createCell(7).setCellValue(entity.value);
        row.createCell(8).setCellValue(entity.result);
        row.createCell(9).setCellValue(entity.info);
    }
}
