#[cfg(test)]
mod tests {
    use clt::srs::{check_answer, normalize_string, update_sm2, AnswerEvaluation, CardDirection, ReviewGrade, SrsItem};
    use clt::db::Database;
    use std::collections::HashSet;

    #[test]
    fn test_normalization() {
        assert_eq!(normalize_string("ônibus"), "onibus");
        assert_eq!(normalize_string("Família!"), "familia");
        assert_eq!(normalize_string("  AÇÃO  "), "acao");
    }

    #[test]
    fn test_typo_tolerance() {
        assert_eq!(
            check_answer("bus", "bus", CardDirection::PtToEn),
            AnswerEvaluation::Correct
        );

        assert_eq!(
            check_answer("onibus", "ônibus", CardDirection::EnToPt),
            AnswerEvaluation::Correct
        );

        // Typo: shoulderr -> shoulder
        match check_answer("shoulderr", "shoulder", CardDirection::PtToEn) {
            AnswerEvaluation::Typo(_) => {}
            other => panic!("Expected Typo, got {:?}", other),
        }

        // Wrong
        assert_eq!(
            check_answer("airplane", "bus", CardDirection::PtToEn),
            AnswerEvaluation::Incorrect
        );
    }

    #[test]
    fn test_sm2_progression() {
        let mut item = SrsItem::default();
        assert_eq!(item.reps, 0);

        // Grade 4: Good
        update_sm2(&mut item, ReviewGrade::Good);
        assert_eq!(item.reps, 1);
        assert_eq!(item.interval_days, 1.0);

        // Grade 4: Good
        update_sm2(&mut item, ReviewGrade::Good);
        assert_eq!(item.reps, 2);
        assert_eq!(item.interval_days, 6.0);

        // Grade 1: Wrong
        update_sm2(&mut item, ReviewGrade::Wrong);
        assert_eq!(item.reps, 0);
        assert_eq!(item.lapses, 1);
        assert_eq!(item.interval_days, 0.1);
    }

    #[test]
    fn test_database_and_search() {
        let temp_dir = tempfile::tempdir().unwrap();
        let db_path = temp_dir.path().join("test.db");
        let db = Database::open(&db_path).unwrap();

        // Search "onibus" -> finds "bus"
        let res = db.search_words("onibus").unwrap();
        assert!(!res.is_empty());
        assert_eq!(res[0].english, "bus");

        // Search "bus" -> finds "bus"
        let res_en = db.search_words("bus").unwrap();
        assert!(!res_en.is_empty());
        assert_eq!(res_en[0].english, "bus");

        // Custom Deck
        let deck_id = db.create_deck("MyDeck").unwrap();
        db.add_word_to_deck(deck_id, res[0].id).unwrap();

        let deck_words = db.get_deck_words(deck_id).unwrap();
        assert_eq!(deck_words.len(), 1);
        assert_eq!(deck_words[0].english, "bus");

        // Study cards
        let mut levels = HashSet::new();
        levels.insert(1);
        let decks = HashSet::new();
        let study = db.get_study_cards(CardDirection::PtToEn, &levels, &decks, 10).unwrap();
        assert!(!study.is_empty());

        // Test editing card
        let word_id = res[0].id;
        db.update_word(
            word_id,
            "bus",
            "/bʌs/",
            "noun",
            "ônibus, coletivo",
            "A large motor vehicle carrying passengers",
            "He caught the {word}.",
            1,
        ).unwrap();

        let updated = db.search_words("bus").unwrap();
        assert_eq!(updated[0].portuguese, "ônibus, coletivo");

        // Test adding new word
        let new_id = db.add_word(
            "cyberpunk",
            "/ˈsaɪbərˌpʌŋk/",
            "noun",
            "ciberpunk",
            "A subgenre of science fiction in a dystopian futuristic setting",
            "He loves {word} stories.",
            3,
            true,
        ).unwrap();
        assert!(new_id > 0);

        let found_new = db.search_words("cyberpunk").unwrap();
        assert_eq!(found_new[0].english, "cyberpunk");
    }

    #[test]
    fn test_image_manager_and_kitty() {
        use clt::image::ImageManager;

        // Abstract words filtering
        assert!(ImageManager::is_abstract_word("about"));
        assert!(ImageManager::is_abstract_word("because"));
        assert!(ImageManager::is_abstract_word("yes"));
        assert!(!ImageManager::is_abstract_word("mountain biking"));
        assert!(!ImageManager::is_abstract_word("traditional"));
        assert!(!ImageManager::is_abstract_word("apple"));

        let mgr = ImageManager::new();
        let path = mgr.get_image_path("mountain biking");
        assert!(path.to_str().unwrap().ends_with("mountain biking.jpg"));
    }
}
