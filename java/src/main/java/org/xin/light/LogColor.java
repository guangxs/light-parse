package org.xin.light;

import org.apache.commons.lang3.StringUtils;
import org.apache.poi.util.ArrayUtil;

import java.nio.ByteBuffer;
import java.nio.charset.Charset;
import java.nio.charset.StandardCharsets;

public class LogColor {
    public static final String RESET = "\033[0m";
    public static final String RED = "\033[31m";
    public static final String GREEN = "\033[32m";
    public static final String YELLOW = "\033[33m";
    public static final String BLUE = "\033[34m";

    public static void info(String template, Object... params) {
        System.out.println(BLUE + "[INFO] " + formatWith(template, params) + RESET);
    }

    public static void success(String template, Object... params) {
        System.out.println(GREEN + "[SUCCESS] " + formatWith(template, params) + RESET);
    }

    public static void warn(String template, Object... params) {
        System.out.println(YELLOW + "[WARN] " + formatWith(template, params) + RESET);
    }

    public static void error(String template, Object... params) {
        System.err.println(RED + "[ERROR] " + formatWith(template, params) + RESET);
    }

    private static final String placeHolder = "{}";
    public static String formatWith(String strPattern, Object... argArray) {
        if (StringUtils.isBlank(strPattern) || StringUtils.isBlank(placeHolder) || argArray.length == 0) {
            return strPattern;
        }
        final int strPatternLength = strPattern.length();
        final int placeHolderLength = placeHolder.length();

        // 初始化定义好的长度以获得更好的性能
        final StringBuilder sbuf = new StringBuilder(strPatternLength + 50);

        int handledPosition = 0;// 记录已经处理到的位置
        int delimIndex;// 占位符所在位置
        for (int argIndex = 0; argIndex < argArray.length; argIndex++) {
            delimIndex = strPattern.indexOf(placeHolder, handledPosition);
            if (delimIndex == -1) {// 剩余部分无占位符
                if (handledPosition == 0) { // 不带占位符的模板直接返回
                    return strPattern;
                }
                // 字符串模板剩余部分不再包含占位符，加入剩余部分后返回结果
                sbuf.append(strPattern, handledPosition, strPatternLength);
                return sbuf.toString();
            }

            // 转义符
            if (delimIndex > 0 && strPattern.charAt(delimIndex - 1) == '\\') {// 转义符
                if (delimIndex > 1 && strPattern.charAt(delimIndex - 2) == '\\') {// 双转义符
                    // 转义符之前还有一个转义符，占位符依旧有效
                    sbuf.append(strPattern, handledPosition, delimIndex - 1);
                    sbuf.append(utf8Str(argArray[argIndex]));
                    handledPosition = delimIndex + placeHolderLength;
                } else {
                    // 占位符被转义
                    argIndex--;
                    sbuf.append(strPattern, handledPosition, delimIndex - 1);
                    sbuf.append(placeHolder.charAt(0));
                    handledPosition = delimIndex + 1;
                }
            } else {// 正常占位符
                sbuf.append(strPattern, handledPosition, delimIndex);
                sbuf.append(utf8Str(argArray[argIndex]));
                handledPosition = delimIndex + placeHolderLength;
            }
        }

        // 加入最后一个占位符后所有的字符
        sbuf.append(strPattern, handledPosition, strPatternLength);

        return sbuf.toString();
    }

    public static String utf8Str(Object obj) {
        if (null == obj) {
            return null;
        }
        return obj.toString();
    }
}
