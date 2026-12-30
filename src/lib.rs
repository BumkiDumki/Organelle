use std::fmt;

const NUC: [(&str, char); 30] = [
    ("ata", 'A'), ("atc", 'B'), ("atg", 'C'), ("aca", 'D'), ("acc", 'E'),
    ("acg", 'F'), ("act", 'G'), ("aga", 'H'), ("agc", 'I'), ("cag", 'J'),
    ("cat", 'K'), ("cga", 'L'), ("cgt", 'M'), ("cta", 'N'), ("ctc", 'O'),
    ("ctg", 'P'), ("ctt", 'Q'), ("gac", 'R'), ("gat", 'S'), ("gca", 'T'),
    ("gcg", 'U'), ("gct", 'V'), ("gga", 'W'), ("ggc", 'X'), ("ggt", 'Y'),
    ("taa", 'Z'), ("ggg", ' '), ("tac", '.'), ("tag", ','), ("tca", '?'),
];

const MIT: [(&str, &str); 20] = [
    ("tatt", "0"), ("atat", "1"), ("acac", "2"), ("agag", "3"), ("cgcg", "4"),
    ("ctct", "5"), ("gaga", "6"), ("gcgc", "7"), ("caca", "8"), ("gtgt", "9"),
    ("tata", "."), ("tctc", "-"), ("tgcg", "/"), ("atgc", "^"), ("tgca", "~"),
    ("adda", "+"), ("suba", "-"), ("mula", "*"), ("diva", "/"), ("eqla", "="),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TranslationError {
    pub message: String,
}
impl TranslationError {
    fn new(message: impl Into<String>) -> Self { Self { message: message.into() } }
}
impl fmt::Display for TranslationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.message) }
}
impl std::error::Error for TranslationError {}

fn nuc_encode(c: char) -> Option<&'static str> {
    let upper = c.to_ascii_uppercase();
    NUC.iter().find(|(_, ch)| *ch == upper).map(|(code, _)| *code)
}
fn nuc_decode(token: &str) -> Option<char> {
    NUC.iter().find(|(code, _)| *code == token).map(|(_, ch)| *ch)
}
fn mit_encode(c: char) -> Option<&'static str> {
    let s = c.to_string();
    MIT.iter().find(|(_, value)| *value == s).map(|(code, _)| *code)
}
fn mit_decode(token: &str) -> Option<&'static str> {
    MIT.iter().find(|(code, _)| *code == token).map(|(_, value)| *value)
}

fn encode_nuc(text: &str) -> Result<String, TranslationError> {
    let mut out = Vec::new();
    for c in text.chars() {
        out.push(nuc_encode(c).ok_or_else(|| TranslationError::new(format!(
            "Unsupported text character {c:?}. The nucleus alphabet supports A-Z, spaces, periods, commas, and question marks."
        )))?);
    }
    Ok(if out.is_empty() { String::new() } else { format!("nuc {} end", out.join(" ")) })
}

fn encode_number_or_expression(input: &str) -> Result<Vec<String>, TranslationError> {
    let chars: Vec<char> = input.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];

        // The guide's compact power notation is ×10^ followed by the exponent.
        if c == '×' || c == '*' || c == 'x' || c == 'X' {
            let mut next = i + 1;
            while chars.get(next).is_some_and(|ch| ch.is_whitespace()) {
                next += 1;
            }
            if chars.get(next) == Some(&'1')
                && chars.get(next + 1) == Some(&'0')
                && chars.get(next + 2) == Some(&'^')
            {
                out.push("atgc".to_string());
                i = next + 3;
                continue;
            }
        }

        // Three dots mark a repeating decimal. Collapse a repeated final digit
        // (for example, 0.333... becomes 0.3 followed by the repeat token).
        if c == '.' && chars.get(i + 1) == Some(&'.') && chars.get(i + 2) == Some(&'.') {
            while out.len() >= 2 && out[out.len() - 1] == out[out.len() - 2] {
                out.pop();
            }
            out.push("tgca".to_string());
            i += 3;
            continue;
        }

        if c.is_ascii_digit() || c == '.' {
            out.push(mit_encode(c).unwrap().to_string());
            i += 1;
        } else if c == '-' {
            let unary = i == 0 || matches!(chars[i - 1], '+' | '-' | '*' | '/' | '=' | '^' | '×');
            out.push(if unary { "tctc" } else { "suba" }.to_string());
            i += 1;
        } else if c == '+' {
            out.push("adda".into());
            i += 1;
        } else if c == '*' || c == 'x' || c == 'X' || c == '×' {
            out.push("mula".into());
            i += 1;
        } else if c == '/' {
            let fraction = i > 0
                && chars[i - 1].is_ascii_digit()
                && chars.get(i + 1).is_some_and(|next| next.is_ascii_digit());
            out.push(if fraction { "tgcg" } else { "diva" }.into());
            i += 1;
        } else if c == '÷' {
            out.push("diva".into());
            i += 1;
        } else if c == '=' {
            out.push("eqla".into());
            i += 1;
        } else if c == '^' {
            out.push("atgc".into());
            i += 1;
        } else if c == '~' {
            out.push("tgca".into());
            i += 1;
        } else if c.is_whitespace() {
            i += 1;
        } else {
            return Err(TranslationError::new(format!("Unsupported math character {c:?}.")));
        }
    }
    Ok(out)
}

fn encode_mit(expr: &str) -> Result<String, TranslationError> {
    let tokens = encode_number_or_expression(expr)?;
    if tokens.is_empty() { Ok(String::new()) }
    else { Ok(format!("mit {} end", tokens.join(" "))) }
}

fn is_math_run(s: &str) -> bool {
    s.chars().any(|c| c.is_ascii_digit())
        || s.chars().any(|c| matches!(c, '+' | '-' | '*' | '/' | '=' | '^' | '×' | '÷'))
}

pub fn encode(input: &str) -> Result<String, TranslationError> {
    let mut compartments = Vec::new();
    let mut text = String::new();
    let mut math = String::new();

    let flush_text = |text: &mut String, compartments: &mut Vec<String>| -> Result<(), TranslationError> {
        if !text.is_empty() {
            compartments.push(encode_nuc(text.trim())?);
            text.clear();
        }
        Ok(())
    };
    let flush_math = |math: &mut String, compartments: &mut Vec<String>| -> Result<(), TranslationError> {
        if !math.is_empty() {
            let encoded = encode_mit(math.trim())?;
            if !encoded.is_empty() { compartments.push(encoded); }
            math.clear();
        }
        Ok(())
    };

    // Split into whitespace-delimited runs, retaining spaces inside text and math.
    for (idx, word) in input.split_whitespace().enumerate() {
        if is_math_run(word) {
            flush_text(&mut text, &mut compartments)?;
            if !math.is_empty() { math.push(' '); }
            math.push_str(word);
        } else {
            flush_math(&mut math, &mut compartments)?;
            if !text.is_empty() { text.push(' '); }
            text.push_str(word);
        }
        let _ = idx;
    }
    flush_text(&mut text, &mut compartments)?;
    flush_math(&mut math, &mut compartments)?;

    let is_equation = input.contains('=');
    Ok(match compartments.len() {
        0 => String::new(),
        1 if is_equation => format!("vac {} end", compartments.remove(0)),
        1 => compartments.remove(0),
        _ => format!("vac {} end", compartments.join(" ves ")),
    })
}

pub fn decode(code: &str) -> Result<String, TranslationError> {
    let words: Vec<String> = code.split_whitespace().map(|w| w.to_ascii_lowercase()).collect();
    if words.is_empty() { return Ok(String::new()); }
    let mut output = Vec::new();
    let mut i = 0;
    let mut saw_compartment = false;
    let wrapped_in_vac = words.first().map(String::as_str) == Some("vac");
    if wrapped_in_vac { i += 1; }
    while i < words.len() {
        match words[i].as_str() {
            "ves" => i += 1,
            "end" if wrapped_in_vac && i == words.len() - 1 => break,
            "end" => return Err(TranslationError::new(format!("Unexpected 'end' at token {}.", i + 1))),
            "nuc" => {
                saw_compartment = true; i += 1;
                let mut text = String::new();
                while i < words.len() && words[i] != "end" {
                    let ch = nuc_decode(&words[i]).ok_or_else(|| TranslationError::new(
                        format!("Unknown nucleus token '{}' at position {}.", words[i], i + 1)
                    ))?;
                    text.push(ch); i += 1;
                }
                if i == words.len() { return Err(TranslationError::new("Nucleus compartment is missing 'end'.")); }
                i += 1; output.push(text);
            }
            "mit" => {
                saw_compartment = true; i += 1;
                let mut text = String::new();
                while i < words.len() && words[i] != "end" {
                    if words[i] == "ggg" {
                        if !text.is_empty() && !text.ends_with(' ') { text.push(' '); }
                    } else {
                        let value = mit_decode(&words[i]).ok_or_else(|| TranslationError::new(
                            format!("Unknown mitochondria token '{}' at position {}.", words[i], i + 1)
                        ))?;
                        text.push_str(value);
                    }
                    i += 1;
                }
                if i == words.len() { return Err(TranslationError::new("Mitochondria compartment is missing 'end'.")); }
                i += 1; output.push(text.trim().to_string());
            }
            other => return Err(TranslationError::new(format!("Unexpected token '{other}' at position {}.", i + 1))),
        }
    }
    if !saw_compartment { return Err(TranslationError::new("No nuc or mit compartment was found.")); }
    Ok(output.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" "))
}

pub fn translate(input: &str) -> Result<String, TranslationError> {
    let first = input.split_whitespace().next().unwrap_or("").to_ascii_lowercase();
    if matches!(first.as_str(), "nuc" | "mit" | "vac") { decode(input) } else { encode(input) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn nucleus_round_trip() {
        let encoded = encode("HI") .unwrap();
        assert_eq!(encoded, "nuc aga agc end");
        assert_eq!(decode(&encoded).unwrap(), "HI");
    }
    #[test] fn numeric_mapping() {
        assert_eq!(encode("2026").unwrap(), "mit acac tatt acac gaga end");
    }
    #[test] fn mixed_compartments() {
        let encoded = encode("HI 2026").unwrap();
        assert_eq!(encoded, "vac nuc aga agc end ves mit acac tatt acac gaga end end");
        assert_eq!(decode(&encoded).unwrap(), "HI 2026");
    }
    #[test] fn arithmetic_without_spaces() {
        assert_eq!(encode("2+3").unwrap(), "mit acac adda agag end");
        assert_eq!(decode("mit acac adda agag end").unwrap(), "2+3");
    }
    #[test] fn rejects_unknown_tokens() {
        assert!(decode("nuc xyz end").is_err());
        assert!(decode("mit xxxx end").is_err());
    }

    #[test]
    fn guide_negative_decimal_and_fraction_examples() {
        assert_eq!(encode("-75").unwrap(), "mit tctc gcgc ctct end");
        assert_eq!(encode("3.14159").unwrap(), "mit agag tata atat cgcg atat ctct gtgt end");
        assert_eq!(encode("1/2").unwrap(), "mit atat tgcg acac end");
        assert_eq!(encode("3/4").unwrap(), "mit agag tgcg cgcg end");
    }

    #[test]
    fn guide_vacuole_record_example() {
        assert_eq!(
            encode("SCORE 98.5").unwrap(),
            "vac nuc gat atg ctc gac acc end ves mit gtgt caca tata ctct end end"
        );
    }

    #[test]
    fn guide_vacuole_equation_example() {
        assert_eq!(
            encode("1/2 + 1/2 = 1").unwrap(),
            "vac mit atat tgcg acac adda atat tgcg acac eqla atat end end"
        );
    }

    #[test]
    fn guide_repeating_decimal_example() {
        assert_eq!(encode("0.333...").unwrap(), "mit tatt tata agag tgca end");
    }

    #[test]
    fn guide_power_example() {
        assert_eq!(encode("5 × 10^24").unwrap(), "mit ctct atgc acac cgcg end");
    }

    #[test]
    fn guide_decodes_fraction_and_equation_examples() {
        assert_eq!(decode("mit atat tgcg acac end").unwrap(), "1/2");
        assert_eq!(
            decode("vac mit atat tgcg acac adda atat tgcg acac eqla atat end end").unwrap(),
            "1/2+1/2=1"
        );
    }

}
