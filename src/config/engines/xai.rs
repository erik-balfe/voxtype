//! xAI Grok Speech-to-Text engine configuration.

use serde::{Deserialize, Serialize};

use super::super::default_true;

/// xAI Grok Speech-to-Text (`POST https://api.x.ai/v1/stt`).
///
/// Auth is generic: `[xai] api_key`, then `VOXTYPE_XAI_API_KEY` / `XAI_API_KEY`,
/// then a Voxtype-owned OAuth session from `voxtype setup xai --login`
/// (SuperGrok / X Premium+). Tokens live under the Voxtype data dir, not
/// another application's.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct XaiConfig {
    /// Console API key. Optional if OAuth is configured.
    #[serde(default)]
    pub api_key: Option<String>,

    /// Full STT URL. Default: `https://api.x.ai/v1/stt`.
    #[serde(default)]
    pub endpoint: Option<String>,

    /// Language hint (`en`, `ru`, …). Empty or `auto` = autodetect.
    /// xAI requires a language when `format` is true, so autodetect disables ITN.
    #[serde(default)]
    pub language: Option<String>,

    /// STT model slug. Default: `grok-voice-transcribe-2.0`.
    ///
    /// The field must be sent on every request: omitting it makes the API
    /// fall back to legacy Transcribe 1.0.
    #[serde(default)]
    pub model: Option<String>,

    /// Inverse text normalization. Default true when a language is set.
    #[serde(default = "default_true")]
    pub format: bool,

    /// HTTP timeout in seconds. Default 120.
    #[serde(default)]
    pub timeout_secs: Option<u64>,
}

impl Default for XaiConfig {
    fn default() -> Self {
        Self {
            api_key: None,
            endpoint: None,
            language: None,
            model: None,
            format: true,
            timeout_secs: Some(120),
        }
    }
}
