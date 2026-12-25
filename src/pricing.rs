//! Built-in model pricing table (USD per 1M tokens) and user overrides.
//!
//! Sources (public standard API list prices, USD per 1M input / output tokens):
//! - Anthropic: https://www.anthropic.com/pricing (Claude Opus / Sonnet / Haiku)
//! - OpenAI: https://openai.com/api/pricing (GPT-5 / GPT-4.1 / GPT-4o / o3 / o4-mini)
//! - DeepSeek: https://api-docs.deepseek.com/quick_start/pricing
//! - Google Gemini: https://ai.google.dev/gemini-api/docs/pricing
//! - Moonshot Kimi: https://platform.moonshot.cn/docs/pricing (CNY converted at ~7.2 CNY/USD)
//! - Zhipu GLM: https://open.bigmodel.cn/pricing (CNY converted at ~7.2 CNY/USD)
//! - Ollama / local loopback: $0.00 / $0.00
//!
//! Override any `<provider>/<model>` or `<model>` rate with:
//!   `magpie-rust price set <provider/model> --input <$/M> --output <$/M>`

use std::collections::BTreeMap;

use clap::{Args, Subcommand};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::registry;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ModelPrice {
    /// USD per 1,000,000 input tokens.
    pub input_per_m: f64,
    /// USD per 1,000,000 output tokens.
    pub output_per_m: f64,
}

impl ModelPrice {
    pub fn cost_usd(self, input_tokens: u64, output_tokens: u64) -> f64 {
        (input_tokens as f64 / 1_000_000.0) * self.input_per_m
            + (output_tokens as f64 / 1_000_000.0) * self.output_per_m
    }
}

pub struct BuiltinPrice {
    pub model: &'static str,
    pub input_per_m: f64,
    pub output_per_m: f64,
    pub source: &'static str,
}

/// Built-in reference pricing table (USD per 1M input / output tokens).
/// Ordered so more specific model prefixes appear before shorter ones.
pub const BUILTIN_PRICES: &[BuiltinPrice] = &[
    // Anthropic (https://www.anthropic.com/pricing)
    BuiltinPrice {
        model: "claude-opus-5-5",
        input_per_m: 15.0,
        output_per_m: 75.0,
        source: "anthropic.com/pricing",
    },
    BuiltinPrice {
        model: "claude-opus-4-6",
        input_per_m: 15.0,
        output_per_m: 75.0,
        source: "anthropic.com/pricing",
    },
    BuiltinPrice {
        model: "claude-opus-4-5",
        input_per_m: 5.0,
        output_per_m: 25.0,
        source: "anthropic.com/pricing",
    },
    BuiltinPrice {
        model: "claude-opus-4-1",
        input_per_m: 15.0,
        output_per_m: 75.0,
        source: "anthropic.com/pricing",
    },
    BuiltinPrice {
        model: "claude-opus-4",
        input_per_m: 15.0,
        output_per_m: 75.0,
        source: "anthropic.com/pricing",
    },
    BuiltinPrice {
        model: "claude-sonnet-4-6",
        input_per_m: 3.0,
        output_per_m: 15.0,
        source: "anthropic.com/pricing",
    },
    BuiltinPrice {
        model: "claude-sonnet-4-5",
        input_per_m: 3.0,
        output_per_m: 15.0,
        source: "anthropic.com/pricing",
    },
    BuiltinPrice {
        model: "claude-sonnet-4",
        input_per_m: 3.0,
        output_per_m: 15.0,
        source: "anthropic.com/pricing",
    },
    BuiltinPrice {
        model: "claude-3-7-sonnet",
        input_per_m: 3.0,
        output_per_m: 15.0,
        source: "anthropic.com/pricing",
    },
    BuiltinPrice {
        model: "claude-3-5-sonnet",
        input_per_m: 3.0,
        output_per_m: 15.0,
        source: "anthropic.com/pricing",
    },
    BuiltinPrice {
        model: "claude-haiku-4-5",
        input_per_m: 1.0,
        output_per_m: 5.0,
        source: "anthropic.com/pricing",
    },
    BuiltinPrice {
        model: "claude-3-5-haiku",
        input_per_m: 0.80,
        output_per_m: 4.0,
        source: "anthropic.com/pricing",
    },
    // OpenAI (https://openai.com/api/pricing)
    BuiltinPrice {
        model: "gpt-5.5",
        input_per_m: 2.50,
        output_per_m: 10.0,
        source: "openai.com/api/pricing",
    },
    BuiltinPrice {
        model: "gpt-5.4",
        input_per_m: 2.50,
        output_per_m: 10.0,
        source: "openai.com/api/pricing",
    },
    BuiltinPrice {
        model: "gpt-5.2",
        input_per_m: 1.75,
        output_per_m: 14.0,
        source: "openai.com/api/pricing",
    },
    BuiltinPrice {
        model: "gpt-5-mini",
        input_per_m: 0.25,
        output_per_m: 2.0,
        source: "openai.com/api/pricing",
    },
    BuiltinPrice {
        model: "gpt-5-nano",
        input_per_m: 0.05,
        output_per_m: 0.40,
        source: "openai.com/api/pricing",
    },
    BuiltinPrice {
        model: "gpt-5",
        input_per_m: 1.25,
        output_per_m: 10.0,
        source: "openai.com/api/pricing",
    },
    BuiltinPrice {
        model: "gpt-4.1-mini",
        input_per_m: 0.40,
        output_per_m: 1.60,
        source: "openai.com/api/pricing",
    },
    BuiltinPrice {
        model: "gpt-4.1-nano",
        input_per_m: 0.10,
        output_per_m: 0.40,
        source: "openai.com/api/pricing",
    },
    BuiltinPrice {
        model: "gpt-4.1",
        input_per_m: 2.0,
        output_per_m: 8.0,
        source: "openai.com/api/pricing",
    },
    BuiltinPrice {
        model: "gpt-4o-mini",
        input_per_m: 0.15,
        output_per_m: 0.60,
        source: "openai.com/api/pricing",
    },
    BuiltinPrice {
        model: "gpt-4o",
        input_per_m: 2.50,
        output_per_m: 10.0,
        source: "openai.com/api/pricing",
    },
    BuiltinPrice {
        model: "o4-mini",
        input_per_m: 1.10,
        output_per_m: 4.40,
        source: "openai.com/api/pricing",
    },
    BuiltinPrice {
        model: "o3-mini",
        input_per_m: 1.10,
        output_per_m: 4.40,
        source: "openai.com/api/pricing",
    },
    BuiltinPrice {
        model: "o3",
        input_per_m: 2.0,
        output_per_m: 8.0,
        source: "openai.com/api/pricing",
    },
    // DeepSeek (https://api-docs.deepseek.com/quick_start/pricing)
    BuiltinPrice {
        model: "deepseek-v4",
        input_per_m: 0.28,
        output_per_m: 0.42,
        source: "api-docs.deepseek.com/quick_start/pricing",
    },
    BuiltinPrice {
        model: "deepseek-reasoner",
        input_per_m: 0.55,
        output_per_m: 2.19,
        source: "api-docs.deepseek.com/quick_start/pricing",
    },
    BuiltinPrice {
        model: "deepseek-chat",
        input_per_m: 0.27,
        output_per_m: 1.10,
        source: "api-docs.deepseek.com/quick_start/pricing",
    },
    // Google Gemini (https://ai.google.dev/gemini-api/docs/pricing)
    BuiltinPrice {
        model: "gemini-3-pro",
        input_per_m: 1.25,
        output_per_m: 10.0,
        source: "ai.google.dev/gemini-api/docs/pricing",
    },
    BuiltinPrice {
        model: "gemini-2.5-pro",
        input_per_m: 1.25,
        output_per_m: 10.0,
        source: "ai.google.dev/gemini-api/docs/pricing",
    },
    BuiltinPrice {
        model: "gemini-2.5-flash",
        input_per_m: 0.15,
        output_per_m: 0.60,
        source: "ai.google.dev/gemini-api/docs/pricing",
    },
    BuiltinPrice {
        model: "gemini-2.0-flash",
        input_per_m: 0.10,
        output_per_m: 0.40,
        source: "ai.google.dev/gemini-api/docs/pricing",
    },
    // Moonshot Kimi (https://platform.moonshot.cn/docs/pricing)
    BuiltinPrice {
        model: "kimi-k2.5",
        input_per_m: 0.60,
        output_per_m: 2.50,
        source: "platform.moonshot.cn/docs/pricing",
    },
    BuiltinPrice {
        model: "kimi-k2",
        input_per_m: 0.60,
        output_per_m: 2.50,
        source: "platform.moonshot.cn/docs/pricing",
    },
    // Zhipu GLM (https://open.bigmodel.cn/pricing)
    BuiltinPrice {
        model: "glm-5",
        input_per_m: 0.50,
        output_per_m: 2.0,
        source: "open.bigmodel.cn/pricing",
    },
    BuiltinPrice {
        model: "glm-4.7",
        input_per_m: 0.50,
        output_per_m: 2.0,
        source: "open.bigmodel.cn/pricing",
    },
    BuiltinPrice {
        model: "glm-4.5",
        input_per_m: 0.50,
        output_per_m: 2.0,
        source: "open.bigmodel.cn/pricing",
    },
    BuiltinPrice {
        model: "glm-4-plus",
        input_per_m: 0.70,
        output_per_m: 0.70,
        source: "open.bigmodel.cn/pricing",
    },
    BuiltinPrice {
        model: "glm-4-flash",
        input_per_m: 0.0,
        output_per_m: 0.0,
        source: "open.bigmodel.cn/pricing",
    },
];

/// Resolves the active price for `(provider, model)`:
/// 1. Exact user override `<provider>/<model>`
/// 2. Exact user override `<model>`
/// 3. Built-in exact or prefix match on normalized model name
/// 4. `$0.00 / $0.00` for `ollama`
pub fn resolve_price(
    overrides: &BTreeMap<String, ModelPrice>,
    provider: &str,
    model: Option<&str>,
) -> Option<ModelPrice> {
    let raw_model = model?.trim();
    if raw_model.is_empty() || raw_model == "*" || raw_model == "passthrough" {
        return None;
    }
    let prov = provider.trim();
    if !prov.is_empty() {
        let key = format!("{prov}/{raw_model}");
        if let Some(&price) = overrides.get(&key) {
            return Some(price);
        }
    }
    if let Some(&price) = overrides.get(raw_model) {
        return Some(price);
    }
    // Strip optional `provider/` prefix embedded in model string (e.g. OpenRouter `anthropic/claude-sonnet-4-5`)
    let bare = raw_model
        .rsplit_once('/')
        .map_or(raw_model, |(_, m)| m)
        .to_ascii_lowercase();
    if let Some(&price) = overrides.get(&bare) {
        return Some(price);
    }
    for entry in BUILTIN_PRICES {
        if bare == entry.model {
            return Some(ModelPrice {
                input_per_m: entry.input_per_m,
                output_per_m: entry.output_per_m,
            });
        }
    }
    for entry in BUILTIN_PRICES {
        if bare.starts_with(entry.model) {
            let next = bare.as_bytes().get(entry.model.len()).copied();
            if matches!(next, Some(b'-' | b'@' | b':')) {
                return Some(ModelPrice {
                    input_per_m: entry.input_per_m,
                    output_per_m: entry.output_per_m,
                });
            }
        }
    }
    if prov.eq_ignore_ascii_case("ollama") {
        return Some(ModelPrice {
            input_per_m: 0.0,
            output_per_m: 0.0,
        });
    }
    None
}

pub fn format_usd(cost: f64) -> String {
    if cost <= 0.0 {
        "$0.0000".to_owned()
    } else if cost < 0.01 {
        format!("${cost:.6}")
    } else if cost < 1.0 {
        format!("${cost:.4}")
    } else {
        format!("${cost:.2}")
    }
}

#[derive(Subcommand)]
pub enum PriceCmd {
    /// Override pricing for a `<provider>/<model>` (or `<model>`) in USD per 1M tokens.
    Set(PriceSetArgs),
    /// List built-in reference prices (with sources) and custom overrides.
    List {
        #[arg(long)]
        json: bool,
    },
    /// Remove a custom pricing override.
    Remove {
        /// Target key previously set (e.g. `anthropic/claude-opus-5-5`).
        target: String,
    },
}

#[derive(Args)]
pub struct PriceSetArgs {
    /// `<provider>/<model>` (or `<model>`) to override, e.g. `tripo-claude/claude-opus-5-5`.
    pub target: String,
    /// Input token price in USD per 1,000,000 tokens.
    #[arg(long)]
    pub input: f64,
    /// Output token price in USD per 1,000,000 tokens.
    #[arg(long)]
    pub output: f64,
}

pub fn run_price(cmd: PriceCmd) -> Result<(), String> {
    match cmd {
        PriceCmd::Set(args) => {
            let target = args.target.trim();
            if target.is_empty() {
                return Err(
                    "target cannot be empty. Run `magpie-rust price set <provider/model> --input <$/M> --output <$/M>`."
                        .into(),
                );
            }
            if !args.input.is_finite() || args.input < 0.0 {
                return Err(
                    "--input must be a non-negative number (USD per 1M tokens). Example: `magpie-rust price set deepseek/deepseek-v4 --input 0.28 --output 0.42`."
                        .into(),
                );
            }
            if !args.output.is_finite() || args.output < 0.0 {
                return Err(
                    "--output must be a non-negative number (USD per 1M tokens). Example: `magpie-rust price set deepseek/deepseek-v4 --input 0.28 --output 0.42`."
                        .into(),
                );
            }
            registry::update(|reg| {
                reg.pricing_overrides.insert(
                    target.to_owned(),
                    ModelPrice {
                        input_per_m: args.input,
                        output_per_m: args.output,
                    },
                );
                Ok((true, ()))
            })?;
            println!(
                "Saved price override '{}': input ${:.4}/M, output ${:.4}/M",
                target, args.input, args.output
            );
            Ok(())
        }
        PriceCmd::List { json: as_json } => {
            let reg = registry::load()?;
            if as_json {
                let builtins: Vec<_> = BUILTIN_PRICES
                    .iter()
                    .map(|p| {
                        json!({
                            "model": p.model,
                            "input_per_m": p.input_per_m,
                            "output_per_m": p.output_per_m,
                            "source": p.source,
                        })
                    })
                    .collect();
                let out = json!({
                    "overrides": reg.pricing_overrides,
                    "builtin": builtins,
                });
                println!(
                    "{}",
                    serde_json::to_string_pretty(&out).map_err(|e| e.to_string())?
                );
                return Ok(());
            }
            if !reg.pricing_overrides.is_empty() {
                println!("Custom Overrides (take priority over built-in rates):");
                println!(
                    "  {:<34} {:>12} {:>12}",
                    "TARGET", "INPUT $/M", "OUTPUT $/M"
                );
                for (k, v) in &reg.pricing_overrides {
                    println!(
                        "  {:<34} {:>12} {:>12}",
                        k,
                        format!("${:.4}", v.input_per_m),
                        format!("${:.4}", v.output_per_m)
                    );
                }
                println!();
            }
            println!("Built-in Reference Prices (USD per 1M tokens):");
            println!(
                "  {:<24} {:>12} {:>12}  SOURCE",
                "MODEL", "INPUT $/M", "OUTPUT $/M"
            );
            for p in BUILTIN_PRICES {
                println!(
                    "  {:<24} {:>12} {:>12}  {}",
                    p.model,
                    format!("${:.4}", p.input_per_m),
                    format!("${:.4}", p.output_per_m),
                    p.source
                );
            }
            println!();
            println!(
                "Override any rate: magpie-rust price set <provider/model> --input <$/M> --output <$/M>"
            );
            Ok(())
        }
        PriceCmd::Remove { target } => {
            registry::update(|reg| {
                if reg.pricing_overrides.remove(target.trim()).is_none() {
                    return Err(format!(
                        "no custom price override found for '{target}'. Run `magpie-rust price list` to view active overrides."
                    ));
                }
                Ok((true, ()))
            })?;
            println!("Removed price override '{}'", target.trim());
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_overrides_exact_dated_and_local_prices() {
        let mut overrides = BTreeMap::new();
        overrides.insert(
            "lumina/claude-opus-5-5".to_owned(),
            ModelPrice {
                input_per_m: 10.0,
                output_per_m: 50.0,
            },
        );
        // Provider-specific override wins over built-in
        let p = resolve_price(&overrides, "lumina", Some("claude-opus-5-5")).unwrap();
        assert_eq!(p.input_per_m, 10.0);
        assert_eq!(p.output_per_m, 50.0);

        // Built-in match with date suffix
        let s = resolve_price(&overrides, "anthropic", Some("claude-sonnet-4-5-20250929")).unwrap();
        assert_eq!(s.input_per_m, 3.0);
        assert_eq!(s.output_per_m, 15.0);

        // Cost math exactness: 1000 input + 2000 output @ $15 / $75 per M = $0.015 + $0.15 = $0.165
        let opus = resolve_price(&BTreeMap::new(), "anthropic", Some("claude-opus-5-5")).unwrap();
        let cost = opus.cost_usd(1_000, 2_000);
        assert!((cost - 0.165).abs() < 1e-12, "cost={cost}");

        // Ollama defaults to $0
        let local = resolve_price(&BTreeMap::new(), "ollama", Some("qwen3-coder")).unwrap();
        assert_eq!(local.cost_usd(10_000, 5_000), 0.0);

        // Unknown remote model returns None
        assert!(resolve_price(&BTreeMap::new(), "custom", Some("mystery-model-x")).is_none());
    }
}
