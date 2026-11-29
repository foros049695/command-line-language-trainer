use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

pub const MIN_EASE_FACTOR: f64 = 1.3;
pub const DEFAULT_EASE_FACTOR: f64 = 2.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewGrade {
    Blackout = 0,
    Wrong = 1,
    Hard = 2,
    Okay = 3,
    Good = 4,
    Perfect = 5,
}

impl ReviewGrade {
    pub fn from_u8(val: u8) -> Self {
        match val {
            0 => ReviewGrade::Blackout,
            1 => ReviewGrade::Wrong,
            2 => ReviewGrade::Hard,
            3 => ReviewGrade::Okay,
            4 => ReviewGrade::Good,
            5 => ReviewGrade::Perfect,
            _ => ReviewGrade::Okay,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ReviewGrade::Blackout => "[0] Blackout",
            ReviewGrade::Wrong => "[1] Wrong",
            ReviewGrade::Hard => "[2] Hard",
            ReviewGrade::Okay => "[3] Okay",
            ReviewGrade::Good => "[4] Good",
            ReviewGrade::Perfect => "[5] Perfect",
        }
    }

    pub fn color_hex(&self) -> &'static str {
        match self {
            ReviewGrade::Blackout => "#ff5555",
            ReviewGrade::Wrong => "#ffb4ab",
            ReviewGrade::Hard => "#f7ba88",
            ReviewGrade::Okay => "#d5c961",
            ReviewGrade::Good => "#b7cf95",
            ReviewGrade::Perfect => "#50fa7b",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CardDirection {
    PtToEn,
    EnToPt,
    DefToEn,
    ClozeToEn,
}

impl CardDirection {
    pub fn as_str(&self) -> &'static str {
        match self {
            CardDirection::PtToEn => "pt_to_en",
            CardDirection::EnToPt => "en_to_pt",
            CardDirection::DefToEn => "def_to_en",
            CardDirection::ClozeToEn => "cloze_to_en",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "en_to_pt" => CardDirection::EnToPt,
            "def_to_en" => CardDirection::DefToEn,
            "cloze_to_en" => CardDirection::ClozeToEn,
            _ => CardDirection::PtToEn,
        }
    }

    pub fn display_title(&self) -> &'static str {
        match self {
            CardDirection::PtToEn => "Portuguese → English",
            CardDirection::EnToPt => "English → Portuguese",
            CardDirection::DefToEn => "Definition → English",
            CardDirection::ClozeToEn => "Example Cloze → English",
        }
    }

    pub fn prompt_title(&self) -> &'static str {
        match self {
            CardDirection::PtToEn => "Write the English word",
            CardDirection::EnToPt => "Write the Portuguese meaning",
            CardDirection::DefToEn => "Write the English word matching definition",
            CardDirection::ClozeToEn => "Fill in the blank with the English word",
        }
    }
}

#[derive(Debug, Clone)]
pub struct SrsItem {
    pub reps: u32,
    pub interval_days: f64,
    pub ease_factor: f64,
    pub due_date: DateTime<Utc>,
    pub lapses: u32,
}

impl Default for SrsItem {
    fn default() -> Self {
        Self {
            reps: 0,
            interval_days: 0.0,
            ease_factor: DEFAULT_EASE_FACTOR,
            due_date: Utc::now(),
            lapses: 0,
        }
    }
}

pub fn update_sm2(item: &mut SrsItem, grade: ReviewGrade) {
    let q = grade as u8 as f64;
    let now = Utc::now();

    // Update Ease Factor (EF)
    let ef_delta = 0.1 - (5.0 - q) * (0.08 + (5.0 - q) * 0.02);
    item.ease_factor = (item.ease_factor + ef_delta).max(MIN_EASE_FACTOR);

    if (grade as u8) < 3 {
        // Failed review
        item.reps = 0;
        item.lapses += 1;
        item.interval_days = 0.1; // ~2.4 hours for review
        item.due_date = now + Duration::minutes(15);
    } else {
        // Successful review
        match item.reps {
            0 => item.interval_days = 1.0,
            1 => item.interval_days = 6.0,
            _ => item.interval_days = (item.interval_days * item.ease_factor).round().max(1.0),
        }
        item.reps += 1;
        let days_to_add = item.interval_days.max(1.0) as i64;
        item.due_date = now + Duration::days(days_to_add);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnswerEvaluation {
    Correct,
    Typo(String),
    Incorrect,
}

pub fn normalize_string(input: &str) -> String {
    let s = input
        .trim()
        .to_lowercase()
        .replace(['.', ',', ';', '!', '?', '-', '_', '(', ')', '"', '\''], " ")
        .replace('á', "a")
        .replace('à', "a")
        .replace('ã', "a")
        .replace('â', "a")
        .replace('é', "e")
        .replace('ê', "e")
        .replace('í', "i")
        .replace('ó', "o")
        .replace('ô', "o")
        .replace('õ', "o")
        .replace('ú', "u")
        .replace('ç', "c");
    
    // Collapse multiple spaces
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn strip_prefix(s: &str) -> &str {
    let trimmed = s.trim();
    if let Some(rest) = trimmed.strip_prefix("to ") {
        rest.trim()
    } else if let Some(rest) = trimmed.strip_prefix("a ") {
        rest.trim()
    } else if let Some(rest) = trimmed.strip_prefix("an ") {
        rest.trim()
    } else if let Some(rest) = trimmed.strip_prefix("the ") {
        rest.trim()
    } else if let Some(rest) = trimmed.strip_prefix("o ") {
        rest.trim()
    } else if let Some(rest) = trimmed.strip_prefix("a ") {
        rest.trim()
    } else if let Some(rest) = trimmed.strip_prefix("os ") {
        rest.trim()
    } else if let Some(rest) = trimmed.strip_prefix("as ") {
        rest.trim()
    } else if let Some(rest) = trimmed.strip_prefix("um ") {
        rest.trim()
    } else if let Some(rest) = trimmed.strip_prefix("uma ") {
        rest.trim()
    } else {
        trimmed
    }
}

static SYNONYM_CLUSTERS: &[&[&str]] = &[
    &["de novo", "novamente", "outra vez", "mais uma vez", "repetidamente"],
    &["acima", "sobre", "em cima", "em cima de", "por cima"],
    &["adicionar", "acrescentar", "somar", "juntar", "incluir"],
    &["rapido", "veloz", "depressa", "rapidamente", "ligeiro"],
    &["ajuda", "socorro", "auxilio", "assistencia", "apoio"],
    &["ajudar", "auxiliar", "socorrer", "apoiar"],
    &["comecar", "iniciar", "principiar"],
    &["terminar", "finalizar", "acabar", "concluir"],
    &["olhar", "ver", "enxergar", "assistir", "observar"],
    &["ouvir", "escutar"],
    &["entender", "compreender", "perceber"],
    &["lembrar", "recordar"],
    &["esquecer", "deslembrar"],
    &["morar", "residir", "habitar", "viver"],
    &["verdade", "realidade", "fato"],
    &["mentira", "falsidade"],
    &["bonito", "lindo", "belo", "formoso"],
    &["garoto", "menino", "rapaz", "moco"],
    &["garota", "menina", "moca"],
    &["responder", "contestar", "replicar"],
    &["perguntar", "indagar", "questionar", "interrogar"],
    &["mostrar", "exibir", "apresentar", "demonstrar"],
    &["esconder", "ocultar"],
    &["falar", "conversar", "dizer", "discursar"],
    &["comprar", "adquirir"],
    &["vender", "comercializar"],
    &["medo", "receio", "temor", "pavor"],
    &["feliz", "contente", "alegre", "satisfeito"],
    &["triste", "chateado", "desanimado", "melancolico"],
    &["facil", "simples"],
    &["dificil", "complicado", "arduo", "duro"],
    &["pequeno", "diminuto", "baixo", "miudo"],
    &["grande", "enorme", "amplo", "alto", "vasto"],
    &["sempre", "eternamente", "constantemente"],
    &["nunca", "jamais"],
    &["tambem", "igualmente"],
    &["talvez", "porventura", "quica"],
    &["bastante", "muito", "demais"],
    &["pouco", "ligeiramente"],
    &["casa", "lar", "residencia", "moradia"],
    &["carro", "automovel", "veiculo"],
    &["onibus", "autocarro"],
    &["rua", "estrada", "avenida", "via"],
    &["cidade", "municipio"],
    &["pais", "nacao", "patria"],
    &["comida", "alimento", "refeicao"],
    &["trabalho", "emprego", "servico", "ocupacao"],
    &["amigo", "colega", "companheiro"],
    &["tradicional", "costumeiro", "classico"],
    &["distinguir", "diferenciar", "discernir", "separar"],
    &["atividade", "acao", "exercicio", "tarefa"],
    &["roupa", "roupas", "vestuario", "traje", "veste"],
    &["idade", "era", "epoca"],
    &["porque", "pois", "visto que", "ja que"],
    &["bolha", "borbulha"],
];

pub fn are_synonyms(a: &str, b: &str) -> bool {
    let a_clean = normalize_string(strip_prefix(a));
    let b_clean = normalize_string(strip_prefix(b));

    if a_clean == b_clean {
        return true;
    }

    for cluster in SYNONYM_CLUSTERS {
        let has_a = cluster.iter().any(|syn| {
            let syn_norm = normalize_string(syn);
            syn_norm == a_clean || a_clean == normalize_string(strip_prefix(syn))
        });
        let has_b = cluster.iter().any(|syn| {
            let syn_norm = normalize_string(syn);
            syn_norm == b_clean || b_clean == normalize_string(strip_prefix(syn))
        });

        if has_a && has_b {
            return true;
        }
    }

    false
}

pub fn check_answer(user_input: &str, expected: &str, _direction: CardDirection) -> AnswerEvaluation {
    let user_norm = normalize_string(user_input);
    if user_norm.is_empty() {
        return AnswerEvaluation::Incorrect;
    }

    let user_stripped = normalize_string(strip_prefix(&user_norm));

    // Split multiple expected answers if any (e.g. "de novo, novamente, outra vez", "to go / walk")
    let valid_options: Vec<String> = expected
        .split([';', '/', ',', '|'])
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(normalize_string)
        .collect();

    // 1. Direct match or synonym equivalence check
    for opt in &valid_options {
        let opt_stripped = normalize_string(strip_prefix(opt));
        if user_norm == *opt || user_stripped == opt_stripped {
            return AnswerEvaluation::Correct;
        }

        if are_synonyms(&user_norm, opt) || are_synonyms(&user_stripped, &opt_stripped) {
            return AnswerEvaluation::Correct;
        }
    }

    // 2. Typo tolerance check with Levenshtein distance
    for opt in &valid_options {
        let opt_stripped = normalize_string(strip_prefix(opt));
        let dist = strsim::levenshtein(&user_stripped, &opt_stripped).min(strsim::levenshtein(&user_norm, opt));
        let max_allowed_typo = if opt_stripped.len() <= 3 {
            0
        } else if opt_stripped.len() <= 6 {
            1
        } else {
            2
        };

        if dist <= max_allowed_typo {
            return AnswerEvaluation::Typo(format!("Close match: '{}'", opt));
        }
    }

    AnswerEvaluation::Incorrect
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_synonym_novamente_de_novo() {
        let res = check_answer("novamente", "de novo", CardDirection::EnToPt);
        assert_eq!(res, AnswerEvaluation::Correct);

        let res2 = check_answer("de novo", "novamente", CardDirection::EnToPt);
        assert_eq!(res2, AnswerEvaluation::Correct);

        let res3 = check_answer("outra vez", "de novo, novamente", CardDirection::EnToPt);
        assert_eq!(res3, AnswerEvaluation::Correct);
    }

    #[test]
    fn test_synonym_above_sobre_acima() {
        let res = check_answer("acima", "sobre", CardDirection::EnToPt);
        assert_eq!(res, AnswerEvaluation::Correct);

        let res2 = check_answer("sobre", "acima", CardDirection::EnToPt);
        assert_eq!(res2, AnswerEvaluation::Correct);
    }

    #[test]
    fn test_synonym_add_adicionar_acrescentar() {
        let res = check_answer("acrescentar", "adicionar", CardDirection::EnToPt);
        assert_eq!(res, AnswerEvaluation::Correct);

        let res2 = check_answer("somar", "adicionar", CardDirection::EnToPt);
        assert_eq!(res2, AnswerEvaluation::Correct);
    }
}
