// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SignalSource {
    XgBoost,
    LlmConsensus,
    CopyTrade,
}

impl SignalSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::XgBoost => "xgboost",
            Self::LlmConsensus => "llm_consensus",
            Self::CopyTrade => "copy_trade",
        }
    }
}
