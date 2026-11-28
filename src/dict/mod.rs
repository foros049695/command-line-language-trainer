use anyhow::Result;
use serde::Deserialize;

pub fn oxford_url(word: &str) -> String {
    let clean = word.trim().to_lowercase().replace(' ', "-");
    format!("https://www.oxfordlearnersdictionaries.com/definition/english/{}", clean)
}

pub fn open_oxford_in_browser(word: &str) -> Result<()> {
    let url = oxford_url(word);
    open::that(url)?;
    Ok(())
}

#[derive(Debug, Clone, Deserialize)]
pub struct OnlineWordResult {
    pub english: String,
    pub phonetic: String,
    pub pos: String,
    pub definition: String,
    pub example: String,
    pub portuguese: String,
}

/// Query online free dictionary API (dictionaryapi.dev) + MyMemory translation
pub fn query_online_word(query: &str) -> Result<OnlineWordResult> {
    let query_clean = query.trim();

    // Check if query is likely Portuguese or English
    // We try to translate Portuguese to English using MyMemory API
    let trans_url = format!(
        "https://api.mymemory.translated.net/get?q={}&langpair=pt|en",
        urlencoding::encode(query_clean)
    );

    let mut english_word = query_clean.to_string();
    let mut pt_translation = query_clean.to_string();

    if let Ok(resp) = ureq::get(&trans_url).timeout(std::time::Duration::from_secs(4)).call() {
        if let Ok(json) = resp.into_json::<serde_json::Value>() {
            if let Some(trans) = json["responseData"]["translatedText"].as_str() {
                let trans_clean = trans.trim().to_lowercase();
                if !trans_clean.is_empty() && trans_clean != query_clean.to_lowercase() {
                    english_word = trans_clean;
                    pt_translation = query_clean.to_string();
                }
            }
        }
    }

    // Now query dictionaryapi.dev for the English word's phonetics, definition, example
    let dict_url = format!(
        "https://api.dictionaryapi.dev/api/v2/entries/en/{}",
        urlencoding::encode(&english_word)
    );

    let mut phonetic = String::new();
    let mut pos = "noun".to_string();
    let mut definition = format!("Meaning of {}", english_word);
    let mut example = format!("An example with {}", english_word);

    if let Ok(resp) = ureq::get(&dict_url).timeout(std::time::Duration::from_secs(4)).call() {
        if let Ok(json) = resp.into_json::<serde_json::Value>() {
            if let Some(entry) = json.as_array().and_then(|a| a.first()) {
                if let Some(ph) = entry["phonetic"].as_str() {
                    phonetic = ph.to_string();
                } else if let Some(phonetics) = entry["phonetics"].as_array() {
                    for p in phonetics {
                        if let Some(text) = p["text"].as_str() {
                            if !text.is_empty() {
                                phonetic = text.to_string();
                                break;
                            }
                        }
                    }
                }

                if let Some(meanings) = entry["meanings"].as_array().and_then(|m| m.first()) {
                    if let Some(p) = meanings["partOfSpeech"].as_str() {
                        pos = p.to_string();
                    }
                    if let Some(defs) = meanings["definitions"].as_array().and_then(|d| d.first()) {
                        if let Some(d) = defs["definition"].as_str() {
                            definition = d.to_string();
                        }
                        if let Some(ex) = defs["example"].as_str() {
                            example = ex.to_string();
                        }
                    }
                }
            }
        }
    }

    Ok(OnlineWordResult {
        english: english_word,
        phonetic,
        pos,
        definition,
        example,
        portuguese: pt_translation,
    })
}

mod urlencoding {
    pub fn encode(s: &str) -> String {
        let mut encoded = String::new();
        for b in s.bytes() {
            match b {
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    encoded.push(b as char);
                }
                b' ' => encoded.push('+'),
                _ => encoded.push_str(&format!("%{:02X}", b)),
            }
        }
        encoded
    }
}
