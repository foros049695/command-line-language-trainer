#!/usr/bin/env python3
"""
Merge AnkiWeb Ultimate CEFR English Vocabulary Deck (839606507) into CLT's trainer.db:
- Preserves all existing words, custom words, decks, cards, and review_logs.
- Adds all missing CEFR A1-C2 words with calibrated PT-BR translations, IPA, POS, definitions, and examples.
- Enriches existing words that have missing phonetic/definition/example.
- Extracts neural TTS MP3 audio files from the .apkg into ~/.local/share/clt/audio/.
"""

import html
import json
import os
import re
import shutil
import sqlite3
import time
import unicodedata
import zipfile
from concurrent.futures import ThreadPoolExecutor, as_completed
from datetime import datetime, timezone
import requests

APKG_PATH = "/home/cristoforos/.gemini/antigravity/brain/edb6fb4b-fc91-4406-9d68-483a4c1daf04/browser_sandbox/downloads/CEFR__ENG_Vocabulary.apkg"
ANKI_DB_PATH = "/tmp/anki_cefr/collection.anki21"
PTBR_CACHE_PATH = "/tmp/anki_cefr/ptbr_cache.json"
CLT_DB_PATH = os.path.expanduser("~/.local/share/clt/trainer.db")
CLT_AUDIO_DIR = os.path.expanduser("~/.local/share/clt/audio")

DECK_IDS = {
    1: 3,  # CEFR A1 — Beginner Essentials
    2: 4,  # CEFR A2 — Elementary Communication
    3: 5,  # CEFR B1 — Intermediate Fluency
    4: 6,  # CEFR B2 — Upper-Intermediate Mastery
    5: 7,  # CEFR C1 — Advanced Proficiency
    6: 8,  # CEFR C2 — Native Eloquence
}

POS_SHORT = {
    "noun": "n",
    "verb": "v",
    "be-verb": "v",
    "modal verb": "v",
    "auxiliary verb": "v",
    "linking verb": "v",
    "adjective": "adj",
    "adverb": "adv",
    "preposition": "prep",
    "conjunction": "conj",
    "pronoun": "pron",
    "determiner": "det",
    "article": "det",
    "interjection": "interj",
    "exclamation": "interj",
    "number": "num",
    "infinitive-marker": "part",
}

POS_GOOGLE_MAP = {
    "n": "noun",
    "v": "verb",
    "adj": "adjective",
    "adv": "adverb",
    "prep": "preposition",
    "conj": "conjunction",
    "pron": "pronoun",
    "det": "determiner",
    "interj": "interjection",
    "num": "numeral",
}

# PT-PT -> PT-BR calibration rules (case-insensitive word/phrase replacements)
PT_PT_TO_BR = [
    (r"\bautocarro\b", "ônibus"),
    (r"\bautocarros\b", "ônibus"),
    (r"\bcomboio\b", "trem"),
    (r"\bcomboios\b", "trens"),
    (r"\btelemóvel\b", "celular"),
    (r"\btelemóveis\b", "celulares"),
    (r"\bpequeno-almoço\b", "café da manhã"),
    (r"\bfrigorífico\b", "geladeira"),
    (r"\bcasa de banho\b", "banheiro"),
    (r"\becrã\b", "tela"),
    (r"\becrãs\b", "telas"),
    (r"\bficheiro\b", "arquivo"),
    (r"\bficheiros\b", "arquivos"),
    (r"\bdesporto\b", "esporte"),
    (r"\bdesportos\b", "esportes"),
    (r"\bdesportivo\b", "esportivo"),
    (r"\bsumo\b", "suco"),
    (r"\bsumos\b", "sucos"),
    (r"\bfacto\b", "fato"),
    (r"\bfactos\b", "fatos"),
    (r"\bóptimo\b", "ótimo"),
    (r"\bóptima\b", "ótima"),
    (r"\bacção\b", "ação"),
    (r"\bacções\b", "ações"),
    (r"\bprojecto\b", "projeto"),
    (r"\bprojectos\b", "projetos"),
    (r"\bcorrecto\b", "correto"),
    (r"\bcorrecta\b", "correta"),
    (r"\beléctrico\b", "elétrico"),
    (r"\beléctrica\b", "elétrica"),
    (r"\bcamisola\b", "suéter"),
    (r"\bchávena\b", "xícara"),
    (r"\bchávenas\b", "xícaras"),
    (r"\btalho\b", "açougue"),
    (r"\bpassadeira\b", "esteira"),
    (r"\bhospedeira\b", "comissária de bordo"),
    (r"\bestendal\b", "varal"),
    (r"\bcalças de ganga\b", "calça jeans"),
    (r"\bágua-pé\b", "aguardente"),
    (r"\bplanear\b", "planejar"),
    (r"\bcontactar\b", "contatar"),
    (r"\bcontacto\b", "contato"),
    (r"\bcontactos\b", "contatos"),
    (r"\bactual\b", "atual"),
    (r"\bactualmente\b", "atualmente"),
    (r"\bdirecto\b", "direto"),
    (r"\bdirecta\b", "direta"),
    (r"\badjectivo\b", "adjetivo"),
    (r"\bobjecto\b", "objeto"),
    (r"\bobjectivo\b", "objetivo"),
    (r"\bsubjectivo\b", "subjetivo"),
    (r"\bactivo\b", "ativo"),
    (r"\bactiva\b", "ativa"),
    (r"\befectivo\b", "efetivo"),
    (r"\bselectivo\b", "seletivo"),
    (r"\bcolectivo\b", "coletivo"),
    (r"\badoptar\b", "adotar"),
    (r"\bóptica\b", "ótica"),
    (r"\bbaptismo\b", "batismo"),
    (r"\begípcio\b", "egípcio"),
    (r"\brecepção\b", "recepção"),
]

CURATED_PTBR_OVERRIDES = {
    "a.m.": "da manhã, antes do meio-dia",
    "p.m.": "da tarde, depois do meio-dia",
    "an": "um, uma",
    "am": "sou, estou",
    "alright": "tudo bem, certo",
    "o'clock": "em ponto",
    "tv": "televisão, TV",
    "cd": "CD",
    "dvd": "DVD",
    "ok": "ok, tudo bem",
    "okay": "ok, tudo bem",
    "airplane": "avião, aeroplano",
    "apron": "avental",
    "aisle": "corredor",
    "amused": "divertido, entretido",
    "aborigine": "aborígene, indígena",
    "absentee": "ausente, faltoso",
    "cloak": "manto, capa",
    "concur": "concordar, coincidir",
    "materialize": "materializar-se, concretizar-se",
}


def normalize_text(text: str) -> str:
    nfkd = unicodedata.normalize("NFKD", text)
    stripped = "".join(c for c in nfkd if not unicodedata.combining(c))
    return stripped.lower().strip()


def calibrate_pt_br(text: str) -> str:
    out = text.strip()
    for pat, repl in PT_PT_TO_BR:
        out = re.sub(pat, repl, out, flags=re.IGNORECASE)
    # Deduplicate comma-separated items while preserving order
    parts = [p.strip() for p in out.split(",") if p.strip()]
    seen = set()
    unique_parts = []
    for p in parts:
        key = normalize_text(p)
        if key not in seen:
            seen.add(key)
            unique_parts.append(p)
    return ", ".join(unique_parts[:4])


def parse_anki_back(back_html: str):
    raw = html.unescape(back_html or "")
    ipa = ""
    m_ipa = re.search(r"<b>\s*IPA:\s*</b>\s*([^<\n]+)", raw, re.IGNORECASE)
    if m_ipa:
        ipa = m_ipa.group(1).strip()

    example = ""
    m_ex = re.search(r"<i>\s*Example:\s*(.*?)</i>", raw, re.IGNORECASE | re.DOTALL)
    if m_ex:
        example = re.sub(r"<[^>]+>", "", m_ex.group(1)).strip()

    # Remove IPA and Example sections to isolate definition
    def_str = re.sub(r"<b>\s*IPA:\s*</b>\s*[^<]+", "", raw, flags=re.IGNORECASE)
    def_str = re.sub(r"<i>\s*Example:\s*.*?</i>", "", def_str, flags=re.IGNORECASE | re.DOTALL)
    def_str = re.sub(r"<br\s*/?>", " ", def_str, flags=re.IGNORECASE)
    def_str = re.sub(r"<[^>]+>", "", def_str)
    def_str = re.sub(r"\s+", " ", def_str).strip()
    return ipa, def_str, example


def parse_anki_deck():
    conn = sqlite3.connect(ANKI_DB_PATH)
    cur = conn.cursor()
    decks = json.loads(cur.execute("SELECT decks FROM col").fetchone()[0])
    lvl_map = {"A1": 1, "A2": 2, "B1": 3, "B2": 4, "C1": 5, "C2": 6}
    did_to_lvl = {}
    for did, d in decks.items():
        m = re.search(r"::(A1|A2|B1|B2|C1|C2)$", d["name"])
        if m:
            did_to_lvl[int(did)] = lvl_map[m.group(1)]

    rows = cur.execute(
        "SELECT DISTINCT n.flds, c.did FROM cards c JOIN notes n ON c.nid = n.id"
    ).fetchall()
    conn.close()

    entries = {}
    for flds, did in rows:
        lvl = did_to_lvl.get(did)
        if not lvl:
            continue
        parts = flds.split("\x1f")
        if len(parts) < 4:
            continue
        word = parts[0].strip()
        if not word:
            continue
        key = word.lower()
        pos_raw = parts[1].strip().lower()
        pos = POS_SHORT.get(pos_raw, pos_raw or "n")
        ipa, definition, example = parse_anki_back(parts[2])
        audio_field = parts[3].strip()
        m_aud = re.search(r"\[sound:([^\]]+)\]", audio_field)
        audio_file = m_aud.group(1).strip() if m_aud else ""

        if key not in entries:
            entries[key] = {
                "english": word,
                "phonetic": ipa,
                "pos": pos,
                "definition": definition,
                "example": example,
                "cefr_level": lvl,
                "audio_file": audio_file,
            }
        else:
            existing = entries[key]
            # Keep lowest CEFR level
            if lvl < existing["cefr_level"]:
                existing["cefr_level"] = lvl
            # Merge POS if distinct
            pos_list = [p.strip() for p in existing["pos"].split(",")]
            if pos and pos not in pos_list:
                existing["pos"] = ", ".join((pos_list + [pos])[:2])
            # Prefer richer example/definition/ipa
            if not existing["example"] and example:
                existing["example"] = example
            if not existing["definition"] and definition:
                existing["definition"] = definition
            if not existing["phonetic"] and ipa:
                existing["phonetic"] = ipa
            if not existing["audio_file"] and audio_file:
                existing["audio_file"] = audio_file

    return entries


def translate_word_ptbr(session: requests.Session, word: str, pos: str) -> str:
    key = word.lower()
    if key in CURATED_PTBR_OVERRIDES:
        return CURATED_PTBR_OVERRIDES[key]

    target_pos = POS_GOOGLE_MAP.get(pos.split(",")[0].strip(), "")
    for attempt in range(3):
        try:
            r = session.get(
                "https://translate.googleapis.com/translate_a/single",
                params={
                    "client": "gtx",
                    "sl": "en",
                    "tl": "pt",
                    "dt": ["t", "bd"],
                    "q": word,
                },
                timeout=8,
            )
            if r.status_code == 200:
                data = r.json()
                candidates = []
                # 1. Dictionary entries matching POS
                if len(data) > 1 and isinstance(data[1], list):
                    # First pass: exact POS match
                    for block in data[1]:
                        if isinstance(block, list) and len(block) >= 2:
                            b_pos = str(block[0]).lower()
                            terms = block[1] if isinstance(block[1], list) else []
                            if target_pos and b_pos == target_pos:
                                for t in terms[:3]:
                                    if isinstance(t, str) and t.strip():
                                        candidates.append(t.strip())
                    # Second pass: any POS if we still have < 2 candidates
                    if len(candidates) < 2:
                        for block in data[1]:
                            if isinstance(block, list) and len(block) >= 2:
                                terms = block[1] if isinstance(block[1], list) else []
                                for t in terms[:2]:
                                    if isinstance(t, str) and t.strip():
                                        candidates.append(t.strip())

                # 2. Primary machine translation
                if data and isinstance(data[0], list) and data[0] and isinstance(data[0][0], list):
                    primary = data[0][0][0]
                    if isinstance(primary, str) and primary.strip():
                        # Put primary first if no exact POS dictionary match was found
                        if not candidates:
                            candidates.insert(0, primary.strip())
                        elif normalize_text(primary) not in {normalize_text(c) for c in candidates}:
                            candidates.append(primary.strip())

                if candidates:
                    return calibrate_pt_br(", ".join(candidates[:3]))
            elif r.status_code == 429:
                time.sleep(1.5 * (attempt + 1))
        except Exception:
            time.sleep(0.5 * (attempt + 1))
    return word


def translate_missing_words(missing_entries):
    cache = {}
    if os.path.exists(PTBR_CACHE_PATH):
        with open(PTBR_CACHE_PATH, "r", encoding="utf-8") as f:
            cache = json.load(f)

    to_fetch = [e for e in missing_entries if e["english"].lower() not in cache]
    print(f"PT-BR cache hits: {len(missing_entries) - len(to_fetch)}, to translate: {len(to_fetch)}")

    if to_fetch:
        session = requests.Session()
        session.headers.update({"User-Agent": "Mozilla/5.0"})
        done = 0
        with ThreadPoolExecutor(max_workers=10) as ex:
            futures = {
                ex.submit(translate_word_ptbr, session, e["english"], e["pos"]): e["english"].lower()
                for e in to_fetch
            }
            for fut in as_completed(futures):
                k = futures[fut]
                try:
                    cache[k] = fut.result()
                except Exception:
                    cache[k] = k
                done += 1
                if done % 250 == 0 or done == len(to_fetch):
                    print(f"  Translated {done}/{len(to_fetch)}...")
                    with open(PTBR_CACHE_PATH, "w", encoding="utf-8") as f:
                        json.dump(cache, f, ensure_ascii=False)
        with open(PTBR_CACHE_PATH, "w", encoding="utf-8") as f:
            json.dump(cache, f, ensure_ascii=False)

    # Apply overrides + calibration to all cached results
    for e in missing_entries:
        k = e["english"].lower()
        if k in CURATED_PTBR_OVERRIDES:
            e["portuguese"] = CURATED_PTBR_OVERRIDES[k]
        else:
            e["portuguese"] = calibrate_pt_br(cache.get(k, e["english"]))
        e["portuguese_normalized"] = normalize_text(e["portuguese"])


def extract_anki_audio(anki_entries):
    os.makedirs(CLT_AUDIO_DIR, exist_ok=True)
    with zipfile.ZipFile(APKG_PATH) as z:
        media_map = json.loads(z.read("media").decode("utf-8"))
        # Invert media_map: filename -> zip_member_name
        name_to_zip = {v: k for k, v in media_map.items()}
        extracted = 0
        for key, e in anki_entries.items():
            af = e.get("audio_file", "")
            if not af or af not in name_to_zip:
                continue
            target_path = os.path.join(CLT_AUDIO_DIR, f"{key}.mp3")
            if os.path.exists(target_path) and os.path.getsize(target_path) > 500:
                continue
            zip_key = name_to_zip[af]
            try:
                data = z.read(zip_key)
                if len(data) > 500:
                    with open(target_path, "wb") as out:
                        out.write(data)
                    extracted += 1
            except KeyError:
                pass
    print(f"Extracted {extracted} new MP3 audio files into {CLT_AUDIO_DIR}")


def main():
    if not os.path.exists(CLT_DB_PATH):
        raise FileNotFoundError(f"CLT DB not found: {CLT_DB_PATH}")

    backup_path = CLT_DB_PATH + ".pre_anki.bak"
    if not os.path.exists(backup_path):
        shutil.copy2(CLT_DB_PATH, backup_path)
        print(f"Backed up {CLT_DB_PATH} -> {backup_path}")

    anki_entries = parse_anki_deck()
    print(f"Parsed {len(anki_entries)} unique words from Anki deck.")

    conn = sqlite3.connect(CLT_DB_PATH)
    cur = conn.cursor()

    existing_rows = cur.execute(
        "SELECT id, english, phonetic, pos, portuguese, definition, example, cefr_level FROM words"
    ).fetchall()
    existing_by_lower = {r[1].strip().lower(): r for r in existing_rows}

    missing_entries = [
        e for k, e in anki_entries.items() if k not in existing_by_lower
    ]
    print(f"Existing CLT words: {len(existing_by_lower)}, Missing words to add: {len(missing_entries)}")

    translate_missing_words(missing_entries)
    extract_anki_audio(anki_entries)

    now_str = datetime.now(timezone.utc).isoformat()
    directions = ["pt_to_en", "en_to_pt", "def_to_en", "cloze_to_en"]

    cur.execute("BEGIN TRANSACTION;")

    # 1. Calibrate PT-BR & enrich missing phonetic/definition/example on existing words
    enriched_count = 0
    calibrated_count = 0
    for k, row in existing_by_lower.items():
        wid, eng, phon, pos, pt, defn, ex, lvl = row
        new_pt = calibrate_pt_br(pt)
        new_phon = phon
        new_defn = defn
        new_ex = ex
        if k in anki_entries:
            ae = anki_entries[k]
            if not new_phon and ae["phonetic"]:
                new_phon = ae["phonetic"]
            if not new_defn and ae["definition"]:
                new_defn = ae["definition"]
            if not new_ex and ae["example"]:
                new_ex = ae["example"]
        if (new_pt != pt) or (new_phon != phon) or (new_defn != defn) or (new_ex != ex):
            if new_pt != pt:
                calibrated_count += 1
            if (new_phon != phon) or (new_defn != defn) or (new_ex != ex):
                enriched_count += 1
            cur.execute(
                """UPDATE words
                   SET phonetic = ?, portuguese = ?, portuguese_normalized = ?, definition = ?, example = ?
                   WHERE id = ?""",
                (new_phon, new_pt, normalize_text(new_pt), new_defn, new_ex, wid),
            )

    # 2. Insert new words, deck links, and 4 SRS cards per word
    added_words = 0
    for e in sorted(missing_entries, key=lambda x: (x["cefr_level"], x["english"].lower())):
        cur.execute(
            """INSERT OR IGNORE INTO words
               (english, phonetic, pos, portuguese, portuguese_normalized, definition, example, cefr_level, is_custom)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, 0)""",
            (
                e["english"],
                e["phonetic"],
                e["pos"],
                e["portuguese"],
                e["portuguese_normalized"],
                e["definition"],
                e["example"],
                e["cefr_level"],
            ),
        )
        if cur.rowcount > 0:
            wid = cur.lastrowid
            added_words += 1
            deck_id = DECK_IDS[e["cefr_level"]]
            cur.execute(
                "INSERT OR IGNORE INTO deck_words (deck_id, word_id) VALUES (?, ?)",
                (deck_id, wid),
            )
            for d in directions:
                cur.execute(
                    """INSERT OR IGNORE INTO cards
                       (word_id, direction, reps, interval_days, ease_factor, due_date, lapses, suspended)
                       VALUES (?, ?, 0, 0.0, 2.5, ?, 0, 0)""",
                    (wid, d, now_str),
                )

    cur.execute("COMMIT;")

    print(f"Calibrated PT-BR on {calibrated_count} existing words; enriched {enriched_count} existing words.")
    print(f"Added {added_words} new words with cards and CEFR deck links.")
    print("\nUpdated CEFR Deck counts:")
    for r in cur.execute(
        "SELECT d.name, count(dw.word_id) FROM decks d LEFT JOIN deck_words dw ON d.id = dw.deck_id GROUP BY d.id ORDER BY d.id"
    ).fetchall():
        print(f"  {r[0]}: {r[1]}")
    conn.close()


if __name__ == "__main__":
    main()
