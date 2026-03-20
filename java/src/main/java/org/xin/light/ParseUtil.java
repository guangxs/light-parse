package org.xin.light;

import com.alibaba.fastjson2.JSONObject;

import java.util.Objects;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class ParseUtil {

    public static Pattern TIME_PATTERN = Pattern.compile("^(\\d{4}-\\d{2}-\\d{2}\\s+\\d{2}:\\d{2})");//:\d{2}\.\d{3}

    // 从行首提取时间戳（如 2025-09-16 14:39:16.726）
    public static String extractTime(String line) {
        Matcher m = TIME_PATTERN.matcher(line);
        return m.find() ? m.group(1) : null;
    }

    public static String getRouter(String line) {
        int index = line.indexOf("(api_consumer)收到消息 路由=") + "(api_consumer)收到消息 路由=".length();
        String substring = line.substring(index);
        return substring.split(",")[0];
    }

    // 在 consumerIndex 之前寻找最近一对方括号 [ ... ] 并返回内部字符串（batchId）
    public static String extractBatchIdBefore(String line, int consumerIndex) {
        if (consumerIndex <= 0) return null;
        int left = line.lastIndexOf('[', consumerIndex - 1);
        if (left < 0) return null;
        int right = line.indexOf(']', left);
        if (right < 0 || right >= consumerIndex) return null;
        String val = line.substring(left + 1, right).trim();
        return val.isEmpty() ? null : val;
    }

    public static String extractKafkaConsumerRecordValue(String line) {
        String mateValue = line.substring(line.indexOf("元数据"));
        mateValue = mateValue.substring(mateValue.indexOf("key = pushParamData, value = ") + "key = pushParamData, value = ".length(), mateValue.indexOf(")】"));
        return mateValue;
    }

    public static String extractConsumerRecordValue(String line) {
        String mateValue = line.substring(line.indexOf("元数据：【"));
        mateValue = mateValue.substring("元数据：【".length(), mateValue.lastIndexOf("】"));
        return mateValue;
    }


    // 找到从 openIndex 开始的匹配括号的结束位置，支持跳过引号内的内容和转义
    public static int findMatchingBracket(String s, int openIndex) {
        char open = s.charAt(openIndex);
        char close = (open == '{') ? '}' : (open == '[' ? ']' : 0);
        if (close == 0) return -1;

        int depth = 0;
        boolean inQuotes = false;
        for (int i = openIndex; i < s.length(); i++) {
            char c = s.charAt(i);
            // 处理引号（考虑转义）
            if (c == '"') {
                boolean escaped = false;
                int j = i - 1;
                int backslashes = 0;
                while (j >= 0 && s.charAt(j) == '\\') {
                    backslashes++;
                    j--;
                }
                escaped = (backslashes % 2 == 1);
                if (!escaped) inQuotes = !inQuotes;
            }
            if (!inQuotes) {
                if (c == open) depth++;
                else if (c == close) {
                    depth--;
                    if (depth == 0) return i;
                }
            }
        }
        return -1; // 未找到匹配
    }

    // 从处理完成行中尝试提取 result 值（支持简单值或 JSON 对象/数组）
    public static String extractKafkaResultValue(String line, int afterIndex) {
        int rPos = line.indexOf("failMsg", afterIndex >= 0 ? afterIndex : 0);
        if (rPos < 0) return null;
        int eq = line.indexOf('=', rPos);
        if (eq < 0) return null;
        int scanStart = eq + 1;
        while (scanStart < line.length() && Character.isWhitespace(line.charAt(scanStart))) scanStart++;
        if (scanStart >= line.length()) return null;
        char c = line.charAt(scanStart);
        if (c == '{' || c == '[') {
            int end = findMatchingBracket(line, scanStart);
            return end >= 0 ? line.substring(scanStart, end + 1).trim() : line.substring(scanStart).trim();
        } else {
            int end = scanStart;
            while (end < line.length()) {
                char ch = line.charAt(end);
                if (ch == ',' || ch == ']' || ch == '}' || Character.isWhitespace(ch) || ch == '，') break;
                end++;
            }
            return line.substring(scanStart, end).trim();
        }
    }

    public static String extractApiResult(String line) {
        String mateValue = line.substring(line.indexOf("Content="));
        return mateValue.substring("Content=".length(), mateValue.indexOf(")]"));
    }

    public static String extractApiResultValue(String line, String res) {
        try {
            JSONObject object = JSONObject.parse(res);
            if (Objects.nonNull(object)) {
                return object.getString("C0033");
            }
            return "";
        } catch (Exception e) {
            return "";
        }
    }
}
