// SPDX-License-Identifier: AGPL-3.0-only
use serde_json::Value;
use std::collections::HashSet;

#[test]
fn pinned_specialists_keep_their_tokenizers_and_weight_hashes() {
    let models: Vec<Value> = serde_json::from_str(include_str!("../specialists.json")).unwrap();
    let mut ids = HashSet::new();
    let mut tasks = HashSet::new();
    let hex = |s: &str, n| s.len() == n && s.bytes().all(|b| b.is_ascii_hexdigit());
    for model in &models {
        let id = model["id"].as_str().unwrap();
        let task = model["task"].as_str().unwrap();
        tasks.insert(task);
        assert!(ids.insert(id) && id.starts_with(&format!("{task}-")));
        assert!(id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
        assert!(hex(model["revision"].as_str().unwrap(), 40));
        let repo = model["repo"].as_str().unwrap().strip_prefix("mlx-community/").unwrap();
        assert!(repo.starts_with("Qwen3-") && !repo.contains('/'));
        let mut names = HashSet::new();
        for file in model["files"].as_array().unwrap() {
            let name = file["name"].as_str().unwrap();
            let leaf = name.strip_prefix("speech_tokenizer/").unwrap_or(name);
            assert!(names.insert(name) && !leaf.starts_with('.') && !leaf.contains(['/', '\\']));
            assert!(matches!(leaf.rsplit_once('.').unwrap().1, "json" | "txt" | "safetensors"));
            assert!(file["size"].as_u64().unwrap() > 0);
            let digest = file["digest"].as_str().unwrap();
            assert!(hex(digest, 64) || (!name.ends_with(".safetensors") && hex(digest, 40)));
        }
        for required in ["config.json", "model.safetensors", "tokenizer_config.json"] {
            assert!(names.contains(required));
        }
        assert!(names.contains("tokenizer.json") || (names.contains("merges.txt") && names.contains("vocab.json")));
        for nested in ["speech_tokenizer/config.json", "speech_tokenizer/model.safetensors"] {
            assert_eq!(names.contains(nested), task == "tts");
        }
    }
    assert_eq!(tasks, HashSet::from(["asr", "tts"]));
}
