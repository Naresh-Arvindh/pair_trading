use crate::pair_math::PairSignal;
use candle_core::{Device, Tensor};
use candle_transformers::generation::LogitsProcessor;
use candle_transformers::models::quantized_qwen2::ModelWeights as Qwen2;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::sync::OnceLock;
use std::time::Instant;
use tokenizers::Tokenizer;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RiskVerdict {
    pub veto: bool,
    pub catalyst_type: String, // "NOISE" or "STRUCTURAL"
    pub reason: String,
    #[serde(default)]
    pub is_fallback: bool,
    #[serde(default)]
    pub latency_ms: u128,
}

struct LoadedModel {
    model: std::sync::Mutex<Qwen2>,
    tokenizer: Tokenizer,
    device: Device,
}

static MODEL_CACHE: OnceLock<Result<LoadedModel, String>> = OnceLock::new();

fn get_cached_model() -> Result<&'static LoadedModel, String> {
    MODEL_CACHE
        .get_or_init(|| {
            fs::create_dir_all("models").map_err(|e| e.to_string())?;

            let tokenizer_path = "models/tokenizer.json";
            let model_path = "models/qwen2.5-0.5b-instruct-q4_k_m.gguf";

            let need_tokenizer = !Path::new(tokenizer_path).exists()
                || fs::metadata(tokenizer_path).map_err(|e| e.to_string())?.len() < 1_000_000;

            if need_tokenizer {
                println!("Downloading tokenizer.json into models/...");
                let client = reqwest::blocking::Client::new();
                let resp = client.get("https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct/raw/main/tokenizer.json")
                    .send()
                    .map_err(|e| e.to_string())?;
                if !resp.status().is_success() {
                    return Err(format!("Failed to download tokenizer.json: status {}", resp.status()));
                }
                let bytes = resp.bytes().map_err(|e| e.to_string())?;
                let tmp_path = format!("{}.tmp", tokenizer_path);
                fs::write(&tmp_path, &bytes).map_err(|e| e.to_string())?;
                fs::rename(&tmp_path, tokenizer_path).map_err(|e| e.to_string())?;
            }

            let need_model = !Path::new(model_path).exists()
                || fs::metadata(model_path).map_err(|e| e.to_string())?.len() < 1_000_000;

            if need_model {
                println!("Downloading qwen2.5-0.5b-instruct-q4_k_m.gguf into models/...");
                let client = reqwest::blocking::Client::new();
                let resp = client.get("https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/resolve/main/qwen2.5-0.5b-instruct-q4_k_m.gguf")
                    .send()
                    .map_err(|e| e.to_string())?;
                if !resp.status().is_success() {
                    return Err(format!("Failed to download GGUF model: status {}", resp.status()));
                }
                let bytes = resp.bytes().map_err(|e| e.to_string())?;
                let tmp_path = format!("{}.tmp", model_path);
                fs::write(&tmp_path, &bytes).map_err(|e| e.to_string())?;
                fs::rename(&tmp_path, model_path).map_err(|e| e.to_string())?;
            }

            let tokenizer = Tokenizer::from_file(tokenizer_path)
                .map_err(|e| format!("Failed to load tokenizer: {}", e))?;

            let mut file = fs::File::open(model_path).map_err(|e| e.to_string())?;
            let content = candle_core::quantized::gguf_file::Content::read(&mut file)
                .map_err(|e| e.to_string())?;
            let device = Device::Cpu;
            let model = Qwen2::from_gguf(content, &mut file, &device)
                .map_err(|e| e.to_string())?;

            Ok(LoadedModel {
                model: std::sync::Mutex::new(model),
                tokenizer,
                device,
            })
        })
        .as_ref()
        .map_err(|e| e.clone())
}

pub fn evaluate_catalyst(
    pair_name: &str,
    _signal: &PairSignal,
    headlines: &[&str],
) -> RiskVerdict {
    let cached = match get_cached_model() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Warning: SLM model cache error: {}. Using default verdict.", e);
            let start_time = Instant::now();
            let default_reason = headlines.first().copied().unwrap_or("Model inference fallback triggered.");
            return RiskVerdict {
                reason: default_reason.to_string(),
                catalyst_type: "STRUCTURAL".to_string(),
                veto: true,
                is_fallback: true,
                latency_ms: start_time.elapsed().as_millis(),
            };
        }
    };

    let start_time = Instant::now();
    let first_headline = headlines.first().copied().unwrap_or("Model inference fallback triggered.");
    let default_verdict = RiskVerdict {
        reason: first_headline.to_string(),
        catalyst_type: "STRUCTURAL".to_string(),
        veto: true,
        is_fallback: true,
        latency_ms: start_time.elapsed().as_millis(),
    };

    let result = (|| -> Result<RiskVerdict, Box<dyn std::error::Error>> {
        let mut model_guard = cached.model.lock().map_err(|e| e.to_string())?;
        let model = &mut *model_guard;
        let tokenizer = &cached.tokenizer;
        let device = &cached.device;

        let headlines_joined = headlines
            .iter()
            .enumerate()
            .map(|(i, h)| format!("{}. {}", i + 1, h))
            .collect::<Vec<_>>()
            .join("\n");

        let system_prompt = "Classify headline risk for pair trading. Output ONLY JSON: {\"risk\": \"LOW\" or \"HIGH\", \"reason\": \"<copy 4-8 exact words from the headline>\"}. Default to \"LOW\" for macro interest rates, sector chatter, routine regulatory updates, or analyst ratings. Output \"HIGH\" ONLY if a company suffered a catastrophic crisis: factory breakdown, product recall, halting shipments, fleet grounding, regulatory ban, accounting weakness, foundry delay, or dividend suspension.";

        let user_prompt = format!(
            "Pair: {}\nHeadline: {}",
            pair_name, headlines_joined
        );

        let prompt = format!(
            "<|im_start|>system\n{}<|im_end|>\n<|im_start|>user\n{}<|im_end|>\n<|im_start|>assistant\n{{\"risk\": \"",
            system_prompt, user_prompt
        );

        let prompt_tokens = tokenizer.encode(prompt, true)
            .map_err(|e| format!("Tokenization failed: {}", e))?;
        let input_ids = prompt_tokens.get_ids();
        let mut input_tensor = Tensor::new(input_ids, device)?.unsqueeze(0)?;
        let mut index_pos = 0;

        let mut logits_processor = LogitsProcessor::new(299792458, Some(0.0), None);

        let max_tokens = 60;
        let mut output_text = String::from("{\"risk\": \"");
        let im_end_id = tokenizer.token_to_id("<|im_end|>").unwrap_or(151645);
        let eot_id = tokenizer.token_to_id("<|endoftext|>").unwrap_or(151643);

        let mut brace_depth = 0;
        let mut json_started = false;

        for _index in 0..max_tokens {
            let logits = model.forward(&input_tensor, index_pos)?;
            let logits = logits.squeeze(0)?.squeeze(0)?;
            let next_token = logits_processor.sample(&logits)?;

            index_pos += input_tensor.dim(1)?;

            if next_token == im_end_id || next_token == eot_id {
                break;
            }

            if let Ok(token_text) = tokenizer.decode(&[next_token], true) {
                for ch in token_text.chars() {
                    if ch == '{' {
                        if !json_started {
                            json_started = true;
                            brace_depth = 1;
                        } else {
                            brace_depth += 1;
                        }
                    } else if ch == '}' && json_started {
                        if brace_depth > 0 {
                            brace_depth -= 1;
                        }
                    }
                }
                output_text.push_str(&token_text);
            }

            if json_started && brace_depth == 0 {
                break;
            }

            input_tensor = Tensor::new(&[next_token], device)?.unsqueeze(0)?;
        }

        let elapsed_ms = start_time.elapsed().as_millis();
        eprintln!("\n=== Raw SLM Output ===\n{}\n=======================", output_text);

        let cleaned_json = extract_json(&output_text);
        let parsed_val: serde_json::Value = match serde_json::from_str(&cleaned_json) {
            Ok(v) => v,
            Err(_) => {
                let json_slice = (|| {
                    let start = output_text.find('{')?;
                    let end = output_text.rfind('}')?;
                    if end > start {
                        Some(&output_text[start..=end])
                    } else {
                        None
                    }
                })().ok_or("Failed to find JSON object bounds in SLM output")?;
                serde_json::from_str(json_slice)?
            }
        };

        let risk_str = parsed_val.get("risk")
            .and_then(|v| v.as_str())
            .unwrap_or("LOW");

        let is_high = risk_str.trim().eq_ignore_ascii_case("HIGH");

        let raw_reason = parsed_val.get("reason")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        let reason = if raw_reason.is_empty() {
            first_headline.to_string()
        } else {
            raw_reason.to_string()
        };

        let veto = is_high;
        let catalyst_type = if is_high { "STRUCTURAL".to_string() } else { "NOISE".to_string() };

        let verdict = RiskVerdict {
            veto,
            catalyst_type,
            reason,
            is_fallback: false,
            latency_ms: elapsed_ms,
        };

        Ok(verdict)
    })();

    match result {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Warning: SLM inference error: {}. Using default verdict.", e);
            default_verdict
        }
    }
}

fn extract_json(s: &str) -> String {
    if let Some(start) = s.find("```json") {
        let sub = &s[start + 7..];
        if let Some(end) = sub.find("```") {
            return sub[..end].trim().to_string();
        }
    } else if let Some(start) = s.find("```") {
        let sub = &s[start + 3..];
        if let Some(end) = sub.find("```") {
            return sub[..end].trim().to_string();
        }
    }
    if let Some(start) = s.find('{') {
        if let Some(end) = s.rfind('}') {
            if end > start {
                return s[start..=end].trim().to_string();
            }
        }
    }
    s.trim().to_string()
}
