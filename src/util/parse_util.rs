use regex::Regex;

pub fn extract_time(line: &str) -> Option<String> {
    let time_pattern = Regex::new(r"^(\d{4}-\d{2}-\d{2}\s+\d{2}:\d{2})").unwrap();
    if let Some(captures) = time_pattern.captures(line) {
        Some(captures[1].to_string())
    } else {
        None
    }
}

pub fn get_router(line: &str) -> Option<String> {
    let marker = "(api_consumer)收到消息 路由=";
    if let Some(index) = line.find(marker) {
        let start = index + marker.len();
        if let Some(end) = line[start..].find(',') {
            Some(line[start..start + end].trim().to_string())
        } else {
            Some(line[start..].trim().to_string())
        }
    } else {
        None
    }
}

pub fn extract_batch_id_before(line: &str, consumer_index: usize) -> Option<String> {
    if consumer_index == 0 {
        return None;
    }
    let substring = &line[..consumer_index];
    if let Some(left) = substring.rfind('[') {
        if let Some(right) = line[left..consumer_index].find(']') {
            let batch_id = line[left + 1..left + right].trim();
            if !batch_id.is_empty() {
                Some(batch_id.to_string())
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    }
}

pub fn extract_kafka_consumer_record_value(line: &str) -> Option<String> {
    if let Some(start) = line.find("元数据") {
        let metadata = &line[start..];
        if let Some(key_start) = metadata.find("key = pushParamData, value = ") {
            let value_start = key_start + "key = pushParamData, value = ".len();
            if let Some(end) = metadata[value_start..].find(")】") {
                Some(metadata[value_start..value_start + end].trim().to_string())
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    }
}

pub fn extract_consumer_record_value(line: &str) -> Option<String> {
    if let Some(start) = line.find("元数据：【") {
        let metadata = &line[start + "元数据：【".len()..];
        if let Some(end) = metadata.rfind("】") {
            Some(metadata[..end].trim().to_string())
        } else {
            None
        }
    } else {
        None
    }
}

pub fn find_matching_bracket(s: &str, open_index: usize) -> Option<usize> {
    let open_char = s.chars().nth(open_index)?;
    let close_char = match open_char {
        '{' => '}',
        '[' => ']',
        _ => return None,
    };

    let mut depth = 0;
    let mut in_quotes = false;
    for (i, c) in s.char_indices().skip(open_index) {
        if c == '"' {
            let mut escaped = false;
            let mut j = i;
            while j > 0 {
                j -= 1;
                if s.chars().nth(j)? != '\\' {
                    break;
                }
                escaped = !escaped;
            }
            if !escaped {
                in_quotes = !in_quotes;
            }
        }
        if !in_quotes {
            if c == open_char {
                depth += 1;
            } else if c == close_char {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
        }
    }
    None
}

pub fn extract_kafka_result_value(line: &str, after_index: usize) -> Option<String> {
    let start_index = if after_index >= line.len() {
        0
    } else {
        after_index
    };
    if let Some(r_pos) = line[start_index..].find("failMsg") {
        let r_pos = start_index + r_pos;
        if let Some(eq) = line[r_pos..].find('=') {
            let eq = r_pos + eq + 1;
            let scan_start = line[eq..].chars().skip_while(|c| c.is_whitespace()).count() + eq;
            if scan_start < line.len() {
                let c = line.chars().nth(scan_start)?;
                if c == '{' || c == '[' {
                    if let Some(end) = find_matching_bracket(line, scan_start) {
                        Some(line[scan_start..=end].trim().to_string())
                    } else {
                        Some(line[scan_start..].trim().to_string())
                    }
                } else {
                    let end = line[scan_start..]
                        .chars()
                        .take_while(|ch| {
                            !(*ch == ','
                                || *ch == ']'
                                || *ch == '}'
                                || ch.is_whitespace()
                                || *ch == '，')
                        })
                        .count()
                        + scan_start;
                    Some(line[scan_start..end].trim().to_string())
                }
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    }
}

pub fn extract_api_result(line: &str) -> Option<String> {
    if let Some(start) = line.find("Content=") {
        let content = &line[start + "Content=".len()..];
        if let Some(end) = content.find(")]") {
            Some(content[..end].trim().to_string())
        } else {
            None
        }
    } else {
        None
    }
}

pub fn extract_api_result_value(_line: &str, res: &str) -> Option<String> {
    if let Ok(json) = serde_json::from_str::<serde_json::Value>(res) {
        if let Some(c0033) = json.get("C0033").and_then(|v| v.as_str()) {
            Some(c0033.to_string())
        } else {
            Some("".to_string())
        }
    } else {
        Some("".to_string())
    }
}
