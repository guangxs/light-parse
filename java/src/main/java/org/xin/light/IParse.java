package org.xin.light;

import org.apache.poi.ss.usermodel.Row;
import org.xin.light.model.Entity;

import java.util.Map;

public interface IParse<T extends Entity> {
    int MAX_LEN = 32767;
    String sheetName();
    boolean filter(String line);
    T parse(String line, Map<String, T> map);
    void writeHeader(Row row);
    void write(Row row, T entity);
}
