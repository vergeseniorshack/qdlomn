// free signals: https://194-242-56-10.sslip.io/m/gh
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

mod telegram;

mod config;
mod cycles;
mod live;
mod scanner;
mod state;

use anyhow::Result;
use config::CopyTradingConfig;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<()> {
    polymarket_common::runtime::init_process("copy_trading_bot=info")?;

    let cfg = CopyTradingConfig::load()?;
    live::run_live(Arc::new(cfg)).await
}
