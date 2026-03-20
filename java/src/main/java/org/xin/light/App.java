package org.xin.light;

import org.apache.commons.io.FileUtils;
import org.apache.poi.ss.usermodel.Row;
import org.apache.poi.ss.usermodel.Sheet;
import org.apache.poi.xssf.streaming.SXSSFWorkbook;
import org.xin.light.impl.ParseApi;
import org.xin.light.impl.ParseKafka;
import org.xin.light.model.ApiEntity;
import org.xin.light.model.Entity;
import org.xin.light.model.KafkaEntity;

import java.io.File;
import java.io.FileOutputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;
import java.time.LocalDateTime;
import java.time.ZoneId;
import java.time.format.DateTimeFormatter;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.stream.Stream;

public class App {
    private static final DateTimeFormatter CHINESE_DATETIME_FORMATTER =
            DateTimeFormatter.ofPattern("yyyy年MM月dd日HH时mm分ss秒");

    static void main(String[] args) {
        Map<String, String> params = ArgParser.parse(args);
        String inputDir = params.getOrDefault("inputDir", System.getProperty("user.dir"));
        String outputDir = params.getOrDefault("outputDir", System.getProperty("user.dir") + File.separator + "AllResult");
        File inputDirFile = new File(inputDir);
        if (!inputDirFile.exists() || inputDirFile.isFile()) {
            LogColor.error("input dir must exists filepath: {}", inputDir);
            return;
        }

        IParse<ApiEntity> parseApi = new ParseApi();
        IParse<KafkaEntity> parseKafka = new ParseKafka();
        List<IParse<? extends Entity>> parses = List.of(parseApi, parseKafka);

        try (SXSSFWorkbook workbook = new SXSSFWorkbook()) {
            for (IParse<? extends Entity> parse : parses) {
                Sheet sheet = workbook.getSheet(parse.sheetName());
                if (sheet == null) {
                    sheet = workbook.createSheet(parse.sheetName());
                }
                Row headerRow = sheet.createRow(0);
                parse.writeHeader(headerRow);
            }

            try (Stream<Path> inputPathFiles = Files.list(Paths.get(inputDir))) {
                inputPathFiles
                        .filter(Files::isRegularFile)
                        .filter(p -> p.toString().endsWith(".log"))
                        .forEach(path -> {
                            LogColor.info("read file: {}", path.getFileName());
                            try (Stream<String> lines = Files.lines(path)) {
                                Map<String, Entity> map = new HashMap<>();
                                lines.forEach(line -> {
                                    for (IParse parse : parses) {
                                        boolean filter = parse.filter(line);
                                        if (!filter) continue;
                                        Entity entity = parse.parse(line, map);
                                        if (Objects.nonNull(entity)) {
                                            map.remove(entity.batchId);
                                            Sheet sheet = workbook.getSheet(parse.sheetName());
                                            int lastRowNum = sheet.getLastRowNum();
                                            Row newRow = sheet.createRow(lastRowNum + 1);
                                            parse.write(newRow, entity);
                                        }
                                    }
                                });
                            } catch (Exception e) {
                                LogColor.error("read [{}] failed：{}", path, e.getMessage());
                                e.printStackTrace();
                            }
                        });
            } catch (Exception e) {
                LogColor.error("open inputDir [{}] failed：{}", inputDir, e.getMessage());
            }
            File outputDirFile = new File(outputDir);
            FileUtils.forceMkdir(outputDirFile);
            File outFile = new File(outputDir + File.separator + LocalDateTime.now(ZoneId.of("Asia/Shanghai")).format(CHINESE_DATETIME_FORMATTER) + ".xlsx");
            try (FileOutputStream outputStream = new FileOutputStream(outFile)) {
                workbook.write(outputStream);
                LogColor.info("Excel writer Success：{}", outFile);
            } catch (Exception e) {
                LogColor.error("Excel writer failed: {}", e.getMessage());
            }
        } catch (Exception e) {
            LogColor.error("SXSS create failed: {}", e.getMessage());
        }
    }
}
