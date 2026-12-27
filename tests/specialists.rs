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
        let (weights, tokenizer) = match repo {
            "whisper-tiny-mlx" | "whisper-tiny-mlx-4bit" => ("weights.npz", Some("openai/whisper-medium")),
            "whisper-large-v3-turbo" => ("weights.safetensors", Some("openai/whisper-large-v3")),
            _ => {
                assert!(!repo.contains('/'));
                match task {
                    "asr" => assert!(repo.starts_with("Qwen3-ASR-")),
                    "tts" => assert!(repo.starts_with("Qwen3-TTS-")),
                    "speakers" => assert_eq!(repo, "diar_streaming_sortformer_4spk-v2.1-fp16"),
                    "denoise" => assert_eq!(repo, "DeepFilterNet-mlx"),
                    "reply" => assert_eq!(repo, "LFM2.5-Audio-1.5B-6bit"),
                    "sound" => assert!(repo.starts_with("stable-audio-3-")),
                    other => panic!("unexpected task {other}"),
                }
                ("model.safetensors", None)
            }
        };
        if let Some(source) = tokenizer {
            assert_eq!(task, "asr");
            assert_eq!(model["tokenizer"]["repo"], source);
            assert!(hex(model["tokenizer"]["revision"].as_str().unwrap(), 40));
            let files = model["tokenizer"]["files"].as_array().unwrap();
            assert_eq!(files.len(), 3);
            for required in ["generation_config.json", "tokenizer_config.json", "tokenizer.json"] {
                assert!(files.iter().any(|file| file["name"] == required));
            }
        } else {
            assert!(model["tokenizer"].is_null());
        }
        assert_eq!(model["source_dir"].as_str(), (task == "denoise").then_some("v3"));
        let nested = match task {
            "tts" => Some("speech_tokenizer"),
            "reply" => Some("audio_detokenizer"),
            "sound" => Some("t5gemma-b-b-ul2"),
            _ => None,
        };
        let mut names = HashSet::new();
        let extra = model["tokenizer"]["files"].as_array().into_iter().flatten();
        for file in model["files"].as_array().unwrap().iter().chain(extra) {
            let name = file["name"].as_str().unwrap();
            let leaf = if let Some((dir, leaf)) = name.split_once('/') {
                assert_eq!(Some(dir), nested);
                leaf
            } else {
                name
            };
            assert!(names.insert(name) && !leaf.starts_with('.') && !leaf.contains(['/', '\\']));
            assert!(file["size"].as_u64().unwrap() > 0);
            let digest = file["digest"].as_str().unwrap();
            assert!(hex(digest, 40) || hex(digest, 64));
            match leaf.rsplit_once('.').map(|(_, ext)| ext) {
                Some("json" | "txt") => {}
                Some("npz" | "safetensors") => {
                    assert!(name == weights || (leaf == "model.safetensors" && name != leaf));
                    assert!(hex(digest, 64));
                }
                _ => assert!(matches!(
                    name,
                    "LICENSE.md" | "LICENSE_GEMMA.md" | "NOTICE" | "t5gemma-b-b-ul2/tokenizer.model"
                )),
            }
        }
        for required in ["config.json", weights] {
            assert!(names.contains(required));
        }
        if matches!(task, "asr" | "tts" | "reply") {
            assert!(names.contains("tokenizer_config.json"));
            assert!(names.contains("tokenizer.json") || (names.contains("merges.txt") && names.contains("vocab.json")));
        }
        if let Some(dir) = nested {
            for leaf in ["config.json", "model.safetensors"] {
                assert!(names.contains(format!("{dir}/{leaf}").as_str()));
            }
        }
        if task == "sound" {
            assert!(names.contains("t5gemma-b-b-ul2/tokenizer.json"));
            assert!(names.contains("t5gemma-b-b-ul2/tokenizer_config.json"));
        }
    }
    assert_eq!(tasks, HashSet::from(["asr", "tts", "speakers", "denoise", "reply", "sound"]));
}
