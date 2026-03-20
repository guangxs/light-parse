package org.xin.light;

import java.util.HashMap;
import java.util.Map;

/**
 * 命令行参数解析工具
 * 适配 GraalVM 原生打包 EXE
 * 支持 --key=val 、-key=val、key=val
 */
public class ArgParser {

    public static Map<String, String> parse(String[] args) {
        Map<String, String> map = new HashMap<>();

        if (args == null || args.length == 0) {
            return map;
        }

        for (String arg : args) {
            // 去掉开头的 -- 或 -
            String key = arg;
            String value = "";

            int index = arg.indexOf('=');
            if (index > 0) {
                key = arg.substring(0, index);
                value = arg.substring(index + 1);
            }

            // 清理前缀 - 或 --
            key = key.replaceFirst("^-+", "");
            map.put(key, value);
        }
        return map;
    }
}
