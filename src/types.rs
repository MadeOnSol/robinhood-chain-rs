//! Request and response types for every Robinhood Chain endpoint.
//!
//! Robinhood Chain is an EVM chain (id 4663), so every wire field is EVM-native:
//! `token_address` (lowercase `0x…`), `eth_amount`, `tx_hash`, `block_number`,
//! `net_flow_eth`. Field names mirror the JSON wire format exactly so you can paste
//! API examples straight from the docs at <https://madeonsol.com/api-docs>.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

// ─── Shared enums ────────────────────────────────────────────────────────────

/// Trade side.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TradeAction {
    Buy,
    Sell,
}

impl TradeAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Buy => "buy",
            Self::Sell => "sell",
        }
    }
}

/// Rolling window for the KOL leaderboard.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum KolLeaderboardPeriod {
    #[serde(rename = "24h")]
    H24,
    #[serde(rename = "7d")]
    D7,
    #[serde(rename = "30d")]
    D30,
}

impl KolLeaderboardPeriod {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::H24 => "24h",
            Self::D7 => "7d",
            Self::D30 => "30d",
        }
    }
}

/// Rolling consensus window for hot tokens.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum HotTokensWindow {
    #[serde(rename = "5m")]
    M5,
    #[serde(rename = "15m")]
    M15,
    #[serde(rename = "1h")]
    H1,
    #[serde(rename = "6h")]
    H6,
    #[serde(rename = "24h")]
    H24,
}

impl HotTokensWindow {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::M5 => "5m",
            Self::M15 => "15m",
            Self::H1 => "1h",
            Self::H6 => "6h",
            Self::H24 => "24h",
        }
    }
}

/// Uniswap DEX version filter for the trade tape.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum TradeDex {
    #[serde(rename = "uniswap-v2")]
    UniswapV2,
    #[serde(rename = "uniswap-v3")]
    UniswapV3,
    #[serde(rename = "uniswap-v4")]
    UniswapV4,
}

impl TradeDex {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::UniswapV2 => "uniswap-v2",
            Self::UniswapV3 => "uniswap-v3",
            Self::UniswapV4 => "uniswap-v4",
        }
    }
}

/// Ordering for token discovery (all descending).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TokensSort {
    LastTrade,
    MarketCap,
    Liquidity,
    PeakMc,
}

impl TokensSort {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::LastTrade => "last_trade",
            Self::MarketCap => "market_cap",
            Self::Liquidity => "liquidity",
            Self::PeakMc => "peak_mc",
        }
    }
}

/// Deployer reputation tier (filter + response value).
///
/// ⚠️ Tier semantics (migrations 267 + 269): `Elite` and `Good` are earned on the
/// $100K `runner_rate` and require 24h of deployer history — the $40K
/// graduation bar proved farmable by operators mass-relaunching one ticker
/// across rotating wallets. `graduation_rate` is still returned and still means
/// the $40K bar, but it NO LONGER sets the tier; `Spammer` is the one exception
/// that still keys off it. Call
/// [`DeployerHunter::stats`](crate::api::deployer_hunter::DeployerHunter::stats)
/// for the live thresholds.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DeployerTier {
    Elite,
    Good,
    Neutral,
    Spammer,
}

impl DeployerTier {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Elite => "elite",
            Self::Good => "good",
            Self::Neutral => "neutral",
            Self::Spammer => "spammer",
        }
    }
}

/// Ordering for the deployer-hunter leaderboard (all descending, NULLs last).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DeployerLeaderboardSort {
    GraduationRate,
    RunnerRate,
    TokensDeployed,
    BestPeakMcUsd,
    LastDeployAt,
    /// Deployer Hunter v2 sorts (server maps a pre-v2 name: see
    /// `DeployerLeaderboardResponse::sort_requested` / `sort_note`).
    RecentRate,
    LifetimeRate,
    OrganicRunners,
    ResolvedLaunches,
    #[serde(rename = "survival_1h_rate")]
    Survival1hRate,
    IndependentTradersMedian,
}

impl DeployerLeaderboardSort {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::GraduationRate => "graduation_rate",
            Self::RunnerRate => "runner_rate",
            Self::TokensDeployed => "tokens_deployed",
            Self::BestPeakMcUsd => "best_peak_mc_usd",
            Self::LastDeployAt => "last_deploy_at",
            Self::RecentRate => "recent_rate",
            Self::LifetimeRate => "lifetime_rate",
            Self::OrganicRunners => "organic_runners",
            Self::ResolvedLaunches => "resolved_launches",
            Self::Survival1hRate => "survival_1h_rate",
            Self::IndependentTradersMedian => "independent_traders_median",
        }
    }
}

/// Behavioural classification filter for alpha-wallet ranking.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AlphaClassification {
    All,
    Human,
    Bot,
    SmartMoney,
}

impl AlphaClassification {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Human => "human",
            Self::Bot => "bot",
            Self::SmartMoney => "smart_money",
        }
    }
}

/// Identity filter for alpha-wallet ranking.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AlphaIdentity {
    All,
    KnownKol,
    Unknown,
}

impl AlphaIdentity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::All => "all",
            Self::KnownKol => "known_kol",
            Self::Unknown => "unknown",
        }
    }
}

/// Ordering for alpha-wallet ranking.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AlphaSort {
    NetEth,
    WinRate,
    Trades,
    Tokens,
    BuyEth,
    MemecoinShare,
    LastTradeAt,
}

impl AlphaSort {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NetEth => "net_eth",
            Self::WinRate => "win_rate",
            Self::Trades => "trades",
            Self::Tokens => "tokens",
            Self::BuyEth => "buy_eth",
            Self::MemecoinShare => "memecoin_share",
            Self::LastTradeAt => "last_trade_at",
        }
    }
}

/// Sort direction.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SortOrder {
    Desc,
    Asc,
}

impl SortOrder {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Desc => "desc",
            Self::Asc => "asc",
        }
    }
}

/// Confidence band on a buyer-quality read.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    Low,
    Medium,
    High,
}

/// Directional signal on a buyer-quality read.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum QualitySignal {
    Positive,
    Neutral,
    Negative,
}

/// Launch-bundle kind. Robinhood Chain is an Arbitrum Orbit L2 with no atomic
/// multi-signer transaction, so there is no `atomic_tx` kind — a detected bundle
/// is `same_block`, else `none`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BundleKind {
    SameBlock,
    None,
}

/// Window for the reputable-deployer best-tokens ranking.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum BestTokensPeriod {
    #[serde(rename = "24h")]
    H24,
    #[serde(rename = "7d")]
    D7,
    #[serde(rename = "30d")]
    D30,
    #[serde(rename = "all")]
    All,
}

impl BestTokensPeriod {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::H24 => "24h",
            Self::D7 => "7d",
            Self::D30 => "30d",
            Self::All => "all",
        }
    }
}

/// Ordering for one deployer's paginated launch history.
///
/// `PeakMcUsd` is a **page-scoped** sort — peak MC lives in another table and is
/// applied after enrichment of the requested page only, so it is not a global
/// "top tokens by peak MC" ranking. Use
/// [`DeployerHunter::best_tokens`](crate::api::deployer_hunter::DeployerHunter::best_tokens)
/// for a real ranking.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DeployerTokensSort {
    FirstSeenAt,
    PeakMcUsd,
}

impl DeployerTokensSort {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FirstSeenAt => "first_seen_at",
            Self::PeakMcUsd => "peak_mc_usd",
        }
    }
}

/// Rolling window for KOL coordination.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum CoordinationPeriod {
    #[serde(rename = "1h")]
    H1,
    #[serde(rename = "6h")]
    H6,
    #[serde(rename = "24h")]
    H24,
    #[serde(rename = "7d")]
    D7,
}

impl CoordinationPeriod {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::H1 => "1h",
            Self::H6 => "6h",
            Self::H24 => "24h",
            Self::D7 => "7d",
        }
    }
}

/// Deployer-alert kind. Robinhood Chain has no `bonded`/`kol_buy` alerts — most
/// launchpads are direct-to-DEX and alerts carry no KOL join.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DeployerAlertType {
    NewDeploy,
    Graduated,
}

impl DeployerAlertType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::NewDeploy => "new_deploy",
            Self::Graduated => "graduated",
        }
    }
}

/// Deployer-alert priority. Robinhood Chain has no `low` priority.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DeployerAlertPriority {
    High,
    Medium,
}

impl DeployerAlertPriority {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Medium => "medium",
        }
    }
}

/// Direction of a KOL cohort's in-window flow on a coordination row.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CoordinationSignal {
    Accumulating,
    Distributing,
}

/// Direction of a deployer's launch quality over time.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TrajectoryTrend {
    Improving,
    Declining,
    Stable,
}

// ─── KOL: feed ───────────────────────────────────────────────────────────────

/// Query parameters for [`Kol::feed`](crate::api::kol::Kol::feed).
#[derive(Debug, Clone, Default, Serialize)]
pub struct KolFeedParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Cursor — return trades strictly older than this ISO 8601 timestamp.
    /// Pass `next_before` from the previous response to page backwards.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<TradeAction>,
    /// Filter to a single KOL by their EVM wallet address (0x, 40 hex).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kol: Option<String>,
    /// Minimum trade size in ETH.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_eth: Option<f64>,
}

/// A single KOL trade on Robinhood Chain.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcKolTrade {
    /// The KOL's Robinhood-Chain wallet (0x).
    pub evm_address: String,
    #[serde(default)]
    pub kol_name: Option<String>,
    #[serde(default)]
    pub kol_twitter: Option<String>,
    pub token_address: String,
    #[serde(default)]
    pub token_symbol: Option<String>,
    #[serde(default)]
    pub token_name: Option<String>,
    /// `pons` | `flap` | `clanker` | `hood.fun` | `virtuals` | null.
    #[serde(default)]
    pub launchpad: Option<String>,
    #[serde(default)]
    pub is_graduated: Option<bool>,
    /// Reputation tier of the token's deployer (`elite`/`good`/`neutral`/`spammer`).
    #[serde(default)]
    pub deployer_tier: Option<String>,
    /// Token age at request time (first-seen → now), in minutes.
    #[serde(default)]
    pub token_age_minutes: Option<i64>,
    pub action: TradeAction,
    /// Trade size in ETH.
    #[serde(default)]
    pub eth_amount: Option<f64>,
    #[serde(default)]
    pub token_amount: Option<f64>,
    #[serde(default)]
    pub price_usd_at_trade: Option<f64>,
    /// Token market cap when the KOL traded.
    #[serde(default)]
    pub market_cap_usd_at_trade: Option<f64>,
    /// Token market cap now.
    #[serde(default)]
    pub current_mc_usd: Option<f64>,
    /// All-time-high market cap observed since ingestion.
    #[serde(default)]
    pub peak_mc_usd: Option<f64>,
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
    /// `current_mc_usd ÷ market_cap_usd_at_trade` — how far the token ran after the trade.
    #[serde(default)]
    pub mc_multiple_since_trade: Option<f64>,
    /// `uniswap-v2/v3/v4` or the launchpad name for curve trades.
    pub dex: String,
    #[serde(default)]
    pub pool: Option<String>,
    pub tx_hash: String,
    pub block_number: i64,
    pub traded_at: String,
    /// The KOL's row in mv_rhc_kol_scores. `None` = no row yet (too few
    /// closed positions), never "not looked up".
    #[serde(default)]
    pub kol_score: Option<RhcKolScore>,
}

/// KOL score snapshot attached to each `/rhc/kol/feed` trade.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcKolScore {
    /// 0–1, CLOSED positions only (sold ≥ 90 % of bought).
    #[serde(default)]
    pub winrate_7d: Option<f64>,
    #[serde(default)]
    pub winrate_30d: Option<f64>,
    /// Hold-time bucket: scalper | day_trader | swing | inactive | unscored.
    #[serde(default)]
    pub strategy: Option<String>,
    #[serde(default)]
    pub closed_positions_30d: Option<i64>,
}

/// Echo of the KOL-score filters on `/rhc/kol/feed` (`None` = not applied).
#[derive(Debug, Clone, Deserialize)]
pub struct KolFeedFilteredBy {
    #[serde(default)]
    pub min_kol_winrate: Option<f64>,
    #[serde(default)]
    pub strategy: Option<String>,
}

/// Response of [`Kol::feed`](crate::api::kol::Kol::feed).
#[derive(Debug, Clone, Deserialize)]
pub struct KolFeedResponse {
    /// Always `"robinhood"`.
    pub chain: String,
    pub trades: Vec<RhcKolTrade>,
    pub count: u32,
    /// Echo of the score filters.
    #[serde(default)]
    pub filtered_by: Option<KolFeedFilteredBy>,
    /// KOLs matching `min_kol_winrate`/`strategy`; `None` when neither is set.
    #[serde(default)]
    pub matched_kols: Option<i64>,
    /// Opaque keyset cursor for the next (older) page — pass as `cursor`. Preferred over `next_before`.
    #[serde(default)]
    pub next_cursor: Option<String>,
    /// `false` only when the feed is exhausted.
    #[serde(default)]
    pub has_more: Option<bool>,
    /// Present when a filter was applied after the candidate fetch.
    #[serde(default)]
    pub scan: Option<FeedScan>,
    /// Age of the newest row, in seconds.
    #[serde(default)]
    pub data_age_seconds: Option<i64>,
    /// Cursor for the next page — pass as `before` to fetch older trades.
    #[serde(default)]
    pub next_before: Option<String>,
}

// ─── KOL: leaderboard ────────────────────────────────────────────────────────

/// Query parameters for [`Kol::leaderboard`](crate::api::kol::Kol::leaderboard).
#[derive(Debug, Clone, Default, Serialize)]
pub struct KolLeaderboardParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<KolLeaderboardPeriod>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// A single row of the KOL activity leaderboard.
#[derive(Debug, Clone, Deserialize)]
pub struct KolLeaderboardEntry {
    #[serde(default)]
    pub kol_name: Option<String>,
    #[serde(default)]
    pub kol_twitter: Option<String>,
    pub trades: i64,
    pub buys: i64,
    pub sells: i64,
    /// Total ETH bought in the window.
    pub buy_eth: f64,
    /// Total ETH sold in the window.
    pub sell_eth: f64,
    /// `buy_eth − sell_eth` (flow, not realized PnL).
    pub net_eth: f64,
    /// Distinct tokens traded in the window.
    pub tokens_traded: i64,
    pub last_trade_at: String,
}

/// Response of [`Kol::leaderboard`](crate::api::kol::Kol::leaderboard).
#[derive(Debug, Clone, Deserialize)]
pub struct KolLeaderboardResponse {
    pub chain: String,
    pub period: String,
    pub leaderboard: Vec<KolLeaderboardEntry>,
    pub count: u32,
}

// ─── KOL: hot tokens ─────────────────────────────────────────────────────────

/// Query parameters for [`Kol::hot_tokens`](crate::api::kol::Kol::hot_tokens).
#[derive(Debug, Clone, Default, Serialize)]
pub struct HotTokensParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<HotTokensWindow>,
}

/// A consensus token — bought by 2+ distinct KOLs in the window.
#[derive(Debug, Clone, Deserialize)]
pub struct HotToken {
    pub token_address: String,
    #[serde(default)]
    pub token_symbol: Option<String>,
    #[serde(default)]
    pub token_name: Option<String>,
    /// `noxa | flap | pons | hood.fun | clanker | null`.
    #[serde(default)]
    pub launchpad: Option<String>,
    #[serde(default)]
    pub is_graduated: Option<bool>,
    /// `elite | good | neutral | spammer | null`.
    #[serde(default)]
    pub deployer_tier: Option<String>,
    /// Distinct KOL buyers in the window (>= 2).
    pub kols_buying: i64,
    pub buys: i64,
    pub sells: i64,
    pub buy_eth: f64,
    /// `buy_eth − sell_eth`.
    pub net_eth: f64,
    /// Current market cap.
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    pub last_trade_at: String,
}

/// Response of [`Kol::hot_tokens`](crate::api::kol::Kol::hot_tokens).
#[derive(Debug, Clone, Deserialize)]
pub struct HotTokensResponse {
    pub chain: String,
    pub window: String,
    pub tokens: Vec<HotToken>,
    pub count: u32,
}

// ─── KOL: profile ────────────────────────────────────────────────────────────

/// Aggregate stats over a KOL's last 200 RHC trades.
#[derive(Debug, Clone, Deserialize)]
pub struct KolProfileStats {
    pub trades: i64,
    pub buys: i64,
    pub sells: i64,
    pub buy_eth: f64,
    pub sell_eth: f64,
    pub net_eth: f64,
    pub tokens_traded: i64,
    /// e.g. `"last 200 trades"`.
    pub window: String,
}

/// Response of [`Kol::wallet`](crate::api::kol::Kol::wallet).
#[derive(Debug, Clone, Deserialize)]
pub struct KolProfileResponse {
    pub chain: String,
    pub evm_address: String,
    #[serde(default)]
    pub kol_name: Option<String>,
    #[serde(default)]
    pub kol_twitter: Option<String>,
    pub stats: KolProfileStats,
    /// 50 most recent trades (token, action, eth_amount, price/MC at trade, dex,
    /// tx_hash, traded_at). Left as raw JSON — shape is not schema-pinned upstream.
    #[serde(default)]
    pub trades: Vec<serde_json::Value>,
}

// ─── KOL: coordination ───────────────────────────────────────────────────────

/// Query parameters for
/// [`Kol::coordination`](crate::api::kol::Kol::coordination).
#[derive(Debug, Clone, Default, Serialize)]
pub struct CoordinationParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<CoordinationPeriod>,
    /// Minimum distinct KOL buyers for a token to qualify (2..=50, default 2).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_kols: Option<u32>,
    /// Max tokens (1..=50, default 20).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Minimum market cap at the FIRST KOL buy (USD). Tokens with an unknown
    /// entry MC are excluded whenever a band is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<f64>,
    /// Maximum market cap at the first KOL buy (USD).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mc_usd: Option<f64>,
}

/// One KOL's leg of a coordination cohort.
#[derive(Debug, Clone, Deserialize)]
pub struct CoordinationKol {
    pub evm_address: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub twitter_url: Option<String>,
    pub buy_eth: f64,
    pub sell_eth: f64,
    /// True when this KOL sold more ETH than it bought in the window.
    pub exited: bool,
}

/// A token bought by N+ distinct KOLs in the window, with cohort composition.
#[derive(Debug, Clone, Deserialize)]
pub struct CoordinationToken {
    pub token_address: String,
    #[serde(default)]
    pub token_symbol: Option<String>,
    #[serde(default)]
    pub token_name: Option<String>,
    #[serde(default)]
    pub launchpad: Option<String>,
    #[serde(default)]
    pub is_graduated: Option<bool>,
    #[serde(default)]
    pub deployer_tier: Option<String>,
    #[serde(default)]
    pub token_age_minutes: Option<i64>,
    /// Distinct KOL buyers in the window.
    pub kol_count: i64,
    pub total_buys: i64,
    pub buy_eth: f64,
    pub sell_eth: f64,
    /// `buy_eth − sell_eth` over the window.
    pub net_eth: f64,
    pub signal: CoordinationSignal,
    /// KOLs that sold more than they bought.
    pub exited_count: i64,
    pub holders_count: i64,
    pub first_buy_at: String,
    pub last_buy_at: String,
    /// How fast the cohort piled in, first → last buy.
    pub time_to_consensus_sec: i64,
    #[serde(default)]
    pub market_cap_usd_at_first_buy: Option<f64>,
    #[serde(default)]
    pub current_mc_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_usd: Option<f64>,
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
    /// Per-KOL breakdown, largest buyer first.
    #[serde(default)]
    pub kols: Vec<CoordinationKol>,
}

/// Response of [`Kol::coordination`](crate::api::kol::Kol::coordination).
#[derive(Debug, Clone, Deserialize)]
pub struct CoordinationResponse {
    pub chain: String,
    pub coordination: Vec<CoordinationToken>,
    pub count: u32,
    pub period: String,
    pub min_kols: i64,
}

// ─── KOL: first touches ──────────────────────────────────────────────────────

/// Query parameters for
/// [`Kol::first_touches`](crate::api::kol::Kol::first_touches).
#[derive(Debug, Clone, Default, Serialize)]
pub struct FirstTouchesParams {
    /// Max events (1..=100, default 50). Clamped to 20 below PRO.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// ISO 8601 — only first-touches strictly newer. The polling idiom: pass back
    /// the newest timestamp you saw.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// ISO 8601 cursor — only first-touches strictly older. Pass `next_before`
    /// from the previous response to page back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// Minimum first-buy size in ETH (0..=100000).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_eth: Option<f64>,
    /// Only tokens younger than N minutes at first touch (1..=43200).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_age_max_min: Option<u32>,
    /// Filter by launchpad: pons, flap, clanker, hood.fun, noxa, virtuals.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launchpad: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mc_usd: Option<f64>,
}

/// The KOL behind a first touch. `evm_address` is ULTRA/BUSINESS only.
#[derive(Debug, Clone, Deserialize)]
pub struct FirstTouchKol {
    /// ULTRA/BUSINESS only — omitted on lower tiers.
    #[serde(default)]
    pub evm_address: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub twitter_url: Option<String>,
}

/// The first time ANY tracked KOL bought a given token.
#[derive(Debug, Clone, Deserialize)]
pub struct FirstTouchEvent {
    pub token_address: String,
    #[serde(default)]
    pub token_symbol: Option<String>,
    #[serde(default)]
    pub token_name: Option<String>,
    #[serde(default)]
    pub launchpad: Option<String>,
    #[serde(default)]
    pub is_graduated: Option<bool>,
    pub first_buy_at: String,
    #[serde(default)]
    pub eth_amount: Option<f64>,
    #[serde(default)]
    pub token_amount: Option<f64>,
    pub tx_hash: String,
    /// Token age at the first KOL buy, in minutes.
    #[serde(default)]
    pub token_age_minutes: Option<i64>,
    #[serde(default)]
    pub market_cap_usd_at_first_buy: Option<f64>,
    #[serde(default)]
    pub price_usd_at_first_buy: Option<f64>,
    #[serde(default)]
    pub current_mc_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_usd: Option<f64>,
    pub first_kol: FirstTouchKol,
}

/// Response of [`Kol::first_touches`](crate::api::kol::Kol::first_touches).
#[derive(Debug, Clone, Deserialize)]
pub struct FirstTouchesResponse {
    pub chain: String,
    pub events: Vec<FirstTouchEvent>,
    pub count: u32,
    /// Cursor for the next page — pass as `before` to fetch older events.
    #[serde(default)]
    pub next_before: Option<String>,
    #[serde(default)]
    pub data_age_seconds: Option<i64>,
}

// ─── Trades: DEX tape ────────────────────────────────────────────────────────

/// Query parameters for [`Trades::list`](crate::api::trades::Trades::list).
#[derive(Debug, Clone, Default, Serialize)]
pub struct TradesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Filter to one token address (0x, 40 hex).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dex: Option<TradeDex>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<TradeAction>,
    /// Minimum trade size in ETH.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_eth: Option<f64>,
    /// Cursor: trades strictly older than this `block_time`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
}

/// A single Uniswap swap on Robinhood Chain.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTrade {
    pub pair_status: Option<String>,
    pub block_number: i64,
    pub block_time: String,
    pub tx_hash: String,
    pub log_index: i64,
    pub dex: String,
    pub pool: String,
    /// Swap-log recipient — the ROUTER for aggregated swaps. Use `trader_eoa`
    /// for wallet analytics.
    #[serde(default)]
    pub trader: Option<String>,
    /// The effective trading account — `tx.from` on an ordinary transaction, or
    /// the ERC-4337 userOp sender when the trade was bundled. Never the router
    /// or the bundler. An EOA either way: userOp senders on this chain carry an
    /// EIP-7702 delegation rather than being contract accounts.
    #[serde(default)]
    pub trader_eoa: Option<String>,
    /// Router/aggregator contract (tx.to).
    #[serde(default)]
    pub router: Option<String>,
    #[serde(default)]
    pub token_address: Option<String>,
    #[serde(default)]
    pub action: Option<TradeAction>,
    #[serde(default)]
    pub eth_amount: Option<f64>,
    #[serde(default)]
    pub price_native: Option<f64>,
    #[serde(default)]
    pub price_usd: Option<f64>,
    #[serde(default)]
    pub mc_usd_at_trade: Option<f64>,
    /// Effective gas price, gwei.
    #[serde(default)]
    pub gas_price: Option<f64>,
    /// Transaction position within the block (ordering / sandwich detection).
    #[serde(default)]
    pub tx_index: Option<i64>,
    /// 4-byte calldata selector.
    #[serde(default)]
    pub method_selector: Option<String>,
    /// v3/v4 in-range liquidity at the trade.
    #[serde(default)]
    pub liquidity: Option<f64>,
    #[serde(default)]
    pub launchpad: Option<String>,
    /// True if `trader_eoa` is a tracked KOL wallet.
    #[serde(default)]
    pub is_kol: bool,
    #[serde(default)]
    pub kol_name: Option<String>,
    /// Set if `trader_eoa` is a known deployer.
    #[serde(default)]
    pub deployer_tier: Option<String>,
    /// The other side of THIS pool swap (server 2026-11-14): WETH/ETH/USDG/VIRTUAL
    /// or, on a token-to-token swap, the other token. `None` when absent or when
    /// the token side is not identified.
    #[serde(default)]
    pub quote: Option<RhcTradeQuote>,
    /// Decimals of the quote leg; `None` when unknown.
    #[serde(default)]
    pub quote_decimals: Option<i64>,
}

/// `quote` on [`RhcTrade`].
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTradeQuote {
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub decimals: Option<i64>,
}

/// Response of [`Trades::list`](crate::api::trades::Trades::list).
#[derive(Debug, Clone, Deserialize)]
pub struct TradesResponse {
    pub chain: String,
    pub trades: Vec<RhcTrade>,
    pub count: u32,
    /// Pagination cursor (last row's `block_time`).
    #[serde(default)]
    pub next_before: Option<String>,
    /// Data contract (`rhc-trades.v1`). Absent on older servers.
    #[serde(default)]
    pub data_contract: Option<RhcDataContract>,
    /// Only when a request opted in with `exact_integers=true` (raw query; this
    /// crate does not send it).
    #[serde(default)]
    pub exact_integers: Option<ExactIntegersMarker>,
}

/// Marker present only when a request opted in with `exact_integers=true`
/// (server 2026-12-03).
#[derive(Debug, Clone, Deserialize)]
pub struct ExactIntegersMarker {
    /// Always `true` when present.
    pub applied: bool,
    /// JSON paths served as exact decimal strings, e.g. `trades[].liquidity`.
    #[serde(default)]
    pub fields: Vec<String>,
    /// Values served as null because no exact source exists.
    pub unavailable: i64,
}

/// `source_cursor` on [`RhcDataContract`].
#[derive(Debug, Clone, Deserialize)]
pub struct RhcDataContractCursor {
    #[serde(default)]
    pub position: Option<i64>,
    /// `slot` | `block`.
    #[serde(default)]
    pub unit: Option<String>,
}

/// `ingest_watermark.writer_state`: rhc-dex-stream's state at its last committed write.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcWriterState {
    #[serde(default)]
    pub head_block: Option<i64>,
    #[serde(default)]
    pub lag_blocks: Option<i64>,
    /// `received` | `work` | `loss_owed` | `owed_window` | `reconnect_owed`.
    #[serde(default)]
    pub binding: Option<String>,
    #[serde(default)]
    pub open_loss_owed_ranges: Option<i64>,
    #[serde(default)]
    pub lowest_open_loss_owed_block: Option<i64>,
}

/// A position recorded by the WRITER of the source table (never a derived time).
#[derive(Debug, Clone, Deserialize)]
pub struct RhcIngestWatermark {
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub collector: Option<String>,
    #[serde(default)]
    pub stream: Option<String>,
    #[serde(default)]
    pub position: Option<i64>,
    /// `slot` | `block`.
    #[serde(default)]
    pub position_unit: Option<String>,
    #[serde(default)]
    pub position_time: Option<String>,
    #[serde(default)]
    pub recorded_at: Option<String>,
    #[serde(default)]
    pub recorded_age_seconds: Option<i64>,
    #[serde(default)]
    pub semantics: Option<String>,
    #[serde(default)]
    pub fresh_within_seconds: Option<i64>,
    #[serde(default)]
    pub writer_state: Option<RhcWriterState>,
}

/// `method` on [`RhcDataContract`].
#[derive(Debug, Clone, Deserialize)]
pub struct RhcDataContractMethod {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
}

/// `data_contract` on trades, holders and wallet PnL: when the answer was
/// assembled (not source freshness), the writer's ingest watermark, method and
/// evidence per component (`verified` | `inferred` | `unknown`; unknown is
/// never zero). Additive; absent on older servers.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcDataContract {
    /// e.g. `rhc-trades.v1`, `rhc-holders.v1`, `rhc-wallet-pnl.v1`.
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub assembled_at: Option<String>,
    #[serde(default)]
    pub source_as_of: Option<String>,
    #[serde(default)]
    pub source_as_of_evidence: Option<String>,
    #[serde(default)]
    pub source_as_of_basis: Option<String>,
    #[serde(default)]
    pub source_cursor: Option<RhcDataContractCursor>,
    #[serde(default)]
    pub ingest_watermark: Option<RhcIngestWatermark>,
    /// `measured` | `stale` | `unmeasured` | `not_applicable`.
    #[serde(default)]
    pub ingest_watermark_status: Option<String>,
    #[serde(default)]
    pub ingest_watermark_evidence: Option<String>,
    #[serde(default)]
    pub ingest_note: Option<String>,
    #[serde(default)]
    pub method: Option<RhcDataContractMethod>,
    /// Open-ended summary of the body's own coverage fields.
    #[serde(default)]
    pub coverage: Option<serde_json::Value>,
    /// Evidence per component (rows, completeness, holders, holder_count, realized_pnl, holdings).
    #[serde(default)]
    pub evidence: Option<HashMap<String, String>>,
}

// ─── Trades: liquidity removals (lp-events) ──────────────────────────────────

/// Query parameters for [`Trades::lp_events`](crate::api::trades::Trades::lp_events).
#[derive(Debug, Clone, Default, Serialize)]
pub struct LpEventsParams {
    /// Page size (1..=200).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Filter to one token address (0x, 40 hex).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// Pool address (v2/v3) or bytes32 poolId (v4).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pool: Option<String>,
    /// Filter to one liquidity provider — the wallet that pulled (0x, 40 hex).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dex: Option<TradeDex>,
    /// Opaque cursor from a previous response's `next_before`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
}

/// One liquidity REMOVAL on Robinhood Chain (`GET /rhc/lp-events`).
///
/// Every row is `event: "remove"` — adds are not persisted. Raw amounts are
/// on-chain uint256 integers returned as decimal **strings**; never parse them
/// into an `f64`.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcLpEvent {
    /// Always `"remove"`.
    pub event: String,
    pub pool: String,
    /// `uniswap-v2` / `uniswap-v3` / `uniswap-v4`.
    pub dex: String,
    #[serde(default)]
    pub fee_tier: Option<i64>,
    pub token_address: String,
    #[serde(default)]
    pub token_symbol: Option<String>,
    #[serde(default)]
    pub token_name: Option<String>,
    #[serde(default)]
    pub token_decimals: Option<i64>,
    #[serde(default)]
    pub launchpad: Option<String>,
    /// Wallet that removed liquidity.
    #[serde(default)]
    pub provider: Option<String>,
    /// True when the provider is the token's own deployer — the classic rug shape.
    #[serde(default)]
    pub provider_is_token_deployer: bool,
    #[serde(default)]
    pub provider_deployer_tier: Option<String>,
    #[serde(default)]
    pub provider_kol_name: Option<String>,
    /// Raw liquidity units removed (v3/v4). uint256 as a decimal string.
    #[serde(default)]
    pub liquidity: Option<String>,
    /// Raw token0 amount (v2/v3 only — v4 emits none). uint256 as a decimal string.
    #[serde(default)]
    pub amount0: Option<String>,
    /// Raw token1 amount (v2/v3 only — v4 emits none). uint256 as a decimal string.
    #[serde(default)]
    pub amount1: Option<String>,
    #[serde(default)]
    pub token0: Option<String>,
    #[serde(default)]
    pub token1: Option<String>,
    /// `amount0` or `amount1`, whichever is the token side.
    #[serde(default)]
    pub token_amount_raw: Option<String>,
    #[serde(default)]
    pub quote_token: Option<String>,
    #[serde(default)]
    pub quote_amount_raw: Option<String>,
    pub block_number: i64,
    /// Exact block header timestamp (ISO 8601).
    pub block_time: String,
    pub tx_hash: String,
    pub log_index: i64,
    /// Position range lower tick (v3/v4); `None` on v2 and on rows before 2026-09-23.
    #[serde(default)]
    pub tick_lower: Option<i64>,
    /// Position range upper tick (v3/v4).
    #[serde(default)]
    pub tick_upper: Option<i64>,
    /// Signed liquidity change (+ add, - remove), v3/v4. String — int256.
    #[serde(default)]
    pub liquidity_delta: Option<String>,
    /// tick_lower <= current tick < tick_upper just before the event; `None` when unknown.
    #[serde(default)]
    pub in_range: Option<bool>,
    /// Change to ACTIVE liquidity: `liquidity_delta` in range, "0" out of range. String — int256.
    #[serde(default)]
    pub active_liquidity_delta: Option<String>,
    /// |active delta| / active liquidity before (v3/v4); adds can exceed 1.
    #[serde(default)]
    pub active_share: Option<f64>,
    /// Why `active_share` is `None`: `pool_created` | `not_concentrated` |
    /// `pool_state_unknown` | `active_liquidity_unknown` | `no_active_liquidity`.
    /// `None` = `active_share` is present (or an older server).
    #[serde(default)]
    pub active_share_reason: Option<String>,
    /// v2 only: amount / reserve before, from the pair's Sync.
    #[serde(default)]
    pub share_of_reserves: Option<f64>,
    /// `true` = a REMOVAL of ≥ 25 % of reserves / active liquidity; `None` for adds, creations, unknown shares.
    #[serde(default)]
    pub material: Option<bool>,
}

/// The `coverage` honesty block on [`LpEventsResponse`].
#[derive(Debug, Clone, Deserialize)]
pub struct LpEventsCoverage {
    /// Event kinds persisted — currently only `["remove"]`.
    #[serde(default)]
    pub events: Vec<String>,
    /// Always `false`: liquidity ADDS are not persisted (v4 adds share the topic
    /// and are dropped at decode time; v2/v3 `Mint` is not subscribed).
    #[serde(default)]
    pub adds_persisted: bool,
    #[serde(default)]
    pub note: Option<String>,
    /// First date with data (2026-08-05).
    #[serde(default)]
    pub since: Option<String>,
}

/// Response of [`Trades::lp_events`](crate::api::trades::Trades::lp_events).
#[derive(Debug, Clone, Deserialize)]
pub struct LpEventsResponse {
    pub chain: String,
    pub events: Vec<RhcLpEvent>,
    #[serde(default)]
    pub count: u32,
    #[serde(default)]
    pub has_more: bool,
    /// Opaque `(block_time, id)` keyset cursor — pass back as `before`.
    #[serde(default)]
    pub next_before: Option<String>,
    /// Removals-only honesty block (`adds_persisted: false`).
    #[serde(default)]
    pub coverage: Option<LpEventsCoverage>,
}

// ─── Tokens: discovery ───────────────────────────────────────────────────────

/// Query parameters for [`Tokens::list`](crate::api::tokens::Tokens::list).
#[derive(Debug, Clone, Default, Serialize)]
pub struct TokensListParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<TokensSort>,
    /// Minimum current market cap (USD).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<f64>,
    /// Minimum current liquidity (USD).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_liquidity_usd: Option<f64>,
    /// Filter by launchpad: pons, flap, clanker, hood.fun, noxa, virtuals.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launchpad: Option<String>,
}

/// A single token in the discovery list.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTokenSummary {
    pub token_address: String,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub launchpad: Option<String>,
    #[serde(default)]
    pub is_graduated: Option<bool>,
    #[serde(default)]
    pub deployer_address: Option<String>,
    #[serde(default)]
    pub deployer_tier: Option<String>,
    #[serde(default)]
    pub price_usd: Option<f64>,
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    #[serde(default)]
    pub fdv_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_at: Option<String>,
    /// Percent below all-time-high MC.
    #[serde(default)]
    pub drawdown_from_peak_pct: Option<i64>,
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
    #[serde(default)]
    pub primary_dex: Option<String>,
    #[serde(default)]
    pub primary_pool: Option<String>,
    #[serde(default)]
    pub last_trade_time: Option<String>,
}

/// Response of [`Tokens::list`](crate::api::tokens::Tokens::list).
#[derive(Debug, Clone, Deserialize)]
pub struct TokensListResponse {
    pub chain: String,
    pub tokens: Vec<RhcTokenSummary>,
    pub count: u32,
    pub sort: String,
    /// sort=newest only — echoes the request's `since`.
    #[serde(default)]
    pub since: Option<String>,
    /// sort=newest only — feed back as `since` to poll for newer launches.
    #[serde(default)]
    pub next_since: Option<String>,
    /// sort=newest / sort=oldest only — first_seen_at semantics + cursor contract.
    #[serde(default)]
    pub note: Option<String>,
    /// sort=oldest only — echoes the request's `after`.
    #[serde(default)]
    pub after: Option<String>,
    /// sort=oldest only — `false` ONLY when the candidates ran out.
    #[serde(default)]
    pub has_more: Option<bool>,
    /// sort=oldest only — echoes the request's `cursor`.
    #[serde(default)]
    pub cursor: Option<String>,
    /// sort=oldest only (PREFERRED) — feed back as `cursor`; `None` = walk complete.
    #[serde(default)]
    pub next_cursor: Option<String>,
    /// sort=oldest only, LEGACY inclusive cursor — feed back as `after` (dedupe on token_address).
    #[serde(default)]
    pub next_after: Option<String>,
    /// Present when a filter had to be scanned after the candidate fetch.
    #[serde(default)]
    pub scan: Option<FeedScan>,
}

// ─── Tokens: tokenized equities ──────────────────────────────────────────────

/// Ordering for [`Tokens::equities`](crate::api::tokens::Tokens::equities).
/// `Volume` (default) / `Trades` / `MarketCap` / `LastTrade` are descending;
/// `Symbol` is ascending.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EquitiesSort {
    Volume,
    Trades,
    MarketCap,
    LastTrade,
    Symbol,
}

impl EquitiesSort {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Volume => "volume",
            Self::Trades => "trades",
            Self::MarketCap => "market_cap",
            Self::LastTrade => "last_trade",
            Self::Symbol => "symbol",
        }
    }
}

/// Query parameters for [`Tokens::equities`](crate::api::tokens::Tokens::equities).
#[derive(Debug, Clone, Default, Serialize)]
pub struct EquitiesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<EquitiesSort>,
    /// Rows (1..=300, default 100).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Exact ticker, case-insensitive (e.g. `NVDA`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol: Option<String>,
    /// Substring of symbol or name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
}

/// One beacon-verified Robinhood tokenized equity (`GET /rhc/equities`).
///
/// Listed only when the contract is an EIP-1967 beacon proxy on Robinhood's
/// issuer beacon `0xe10b6f6b…151b00` — identity is the beacon, never the name.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcEquity {
    pub token_address: String,
    #[serde(default)]
    pub symbol: Option<String>,
    /// Underlying name with the "• Robinhood Token" suffix stripped (display only).
    #[serde(default)]
    pub name: Option<String>,
    /// Raw ERC-20 name.
    #[serde(default)]
    pub onchain_name: Option<String>,
    /// Always `"equity"`.
    #[serde(default)]
    pub asset_class: Option<String>,
    /// Always true here — beacon-verified by construction.
    #[serde(default)]
    pub verified: bool,
    #[serde(default)]
    pub issuer_beacon: Option<String>,
    #[serde(default)]
    pub decimals: Option<i64>,
    #[serde(default)]
    pub listed_at: Option<String>,
    #[serde(default)]
    pub price_usd: Option<f64>,
    #[serde(default)]
    pub price_native: Option<f64>,
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    #[serde(default)]
    pub fdv_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_usd: Option<f64>,
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
    #[serde(default)]
    pub liquidity_basis: Option<String>,
    #[serde(default)]
    pub primary_dex: Option<String>,
    #[serde(default)]
    pub primary_pool: Option<String>,
    #[serde(default)]
    pub last_trade_time: Option<String>,
    #[serde(default)]
    pub trades_24h: i64,
    #[serde(default)]
    pub volume_eth_24h: f64,
    #[serde(default)]
    pub buys_24h: i64,
    #[serde(default)]
    pub sells_24h: i64,
    /// Distinct buyer wallets in the window.
    #[serde(default)]
    pub buyers_24h: i64,
    /// Distinct seller wallets in the window.
    #[serde(default)]
    pub sellers_24h: i64,
}

/// The `identity` block on [`EquitiesResponse`] — how equities are recognised.
#[derive(Debug, Clone, Deserialize)]
pub struct EquitiesIdentity {
    /// Always `"beacon"`.
    #[serde(default)]
    pub method: Option<String>,
    /// Robinhood's issuer beacon (`0xe10b6f6b275de231345c20d14ab812db62151b00`).
    #[serde(default)]
    pub issuer_beacon: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// Response of [`Tokens::equities`](crate::api::tokens::Tokens::equities).
#[derive(Debug, Clone, Deserialize)]
pub struct EquitiesResponse {
    pub chain: String,
    pub equities: Vec<RhcEquity>,
    #[serde(default)]
    pub count: u32,
    /// Total beacon-verified equities known, before `limit` / filters.
    #[serde(default)]
    pub total_equities: u32,
    #[serde(default)]
    pub sort: Option<String>,
    #[serde(default)]
    pub identity: Option<EquitiesIdentity>,
    /// Always `"24h"`.
    #[serde(default)]
    pub stats_window: Option<String>,
    /// When the (60 s cached) 24h stats were computed.
    #[serde(default)]
    pub stats_as_of: Option<String>,
}

// ─── Tokens: single-token bundle snapshot ────────────────────────────────────

/// Deployer reputation block on a token snapshot.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenDeployer {
    pub address: String,
    pub tier: String,
    pub tokens_deployed: i64,
    #[serde(default)]
    pub graduation_rate: Option<f64>,
    #[serde(default)]
    pub runner_rate: Option<f64>,
    pub runners: i64,
    #[serde(default)]
    pub best_peak_mc_usd: Option<f64>,
    #[serde(default)]
    pub launchpads: Vec<String>,
}

/// KOL activity summary on a token snapshot.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenKolActivity {
    pub distinct_kols: i64,
    #[serde(default)]
    pub names: Vec<String>,
    pub buys: i64,
    pub sells: i64,
    pub net_eth: f64,
}

/// Response of [`Tokens::get`](crate::api::tokens::Tokens::get).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenDetailResponse {
    pub chain: String,
    pub token_address: String,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub decimals: Option<i64>,
    #[serde(default)]
    pub launchpad: Option<String>,
    #[serde(default)]
    pub is_graduated: Option<bool>,
    #[serde(default)]
    pub graduated_pool: Option<String>,
    #[serde(default)]
    pub graduated_at: Option<String>,
    #[serde(default)]
    pub deployer_address: Option<String>,
    #[serde(default)]
    pub first_seen_at: Option<String>,
    #[serde(default)]
    pub token_age_minutes: Option<i64>,
    #[serde(default)]
    pub price_usd: Option<f64>,
    #[serde(default)]
    pub price_native: Option<f64>,
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    #[serde(default)]
    pub fdv_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_at: Option<String>,
    #[serde(default)]
    pub drawdown_from_peak_pct: Option<i64>,
    #[serde(default)]
    pub total_supply_raw: Option<String>,
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
    #[serde(default)]
    pub primary_dex: Option<String>,
    #[serde(default)]
    pub primary_pool: Option<String>,
    #[serde(default)]
    pub last_trade_time: Option<String>,
    /// Deployer reputation.
    #[serde(default)]
    pub deployer: Option<TokenDeployer>,
    /// Up to 10 other tokens by the same deployer (symbol or address).
    #[serde(default)]
    pub deployer_other_tokens: Vec<String>,
    #[serde(default)]
    pub kol_activity: Option<TokenKolActivity>,
    /// Up to 20 pools with reserves/liquidity/sqrt_price. Raw JSON — shape is
    /// not schema-pinned upstream.
    #[serde(default)]
    pub pools: Vec<serde_json::Value>,
    /// `known` | `unresolved` | `unavailable` — whether the creator is recorded (independent of reputation).
    #[serde(default)]
    pub deployer_identity_status: Option<String>,
    /// The last trade that set the native price — the price's own age anchor.
    #[serde(default)]
    pub price_observed_at: Option<String>,
    /// Seconds since `price_observed_at`.
    #[serde(default)]
    pub price_age_seconds: Option<i64>,
    /// `true` when `price_age_seconds` > 900.
    #[serde(default)]
    pub price_is_stale: Option<bool>,
    /// Row write time — can move without a trade; NOT a price-age anchor.
    #[serde(default)]
    pub price_updated_at: Option<String>,
    /// `v4_virtual_ceiling` | `measured` — basis of `liquidity_usd`.
    #[serde(default)]
    pub liquidity_basis: Option<String>,
    /// Constant statement of the uniswap-v4 ceiling semantics.
    #[serde(default)]
    pub liquidity_note: Option<String>,
    /// Where `liquidity_usd` comes from: `pool_balances` | `v4_virtual_ceiling` |
    /// `bonding_curve_reserve` | `unknown_venue`.
    #[serde(default)]
    pub liquidity_source: Option<String>,
    /// `available` | `verified_zero` | `unavailable`. `unavailable` means
    /// `liquidity_usd` is null (unknown); null never means zero.
    #[serde(default)]
    pub liquidity_status: Option<String>,
    /// Blocks whose lookup failed (e.g. `deployer_other_tokens`) — their values
    /// are unknown, not empty. Empty when every lookup succeeded.
    #[serde(default)]
    pub degraded_fields: Vec<String>,
    /// Project-published information (socials, description, logo) with
    /// per-field provenance. `None` fields are unknown, never a verified absence.
    #[serde(default)]
    pub project: Option<RhcTokenProject>,
    /// Only when a request opted in with `exact_integers=true` (raw query; this
    /// crate does not send it).
    #[serde(default)]
    pub exact_integers: Option<ExactIntegersMarker>,
}

/// Where one `project` field came from.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTokenProjectSource {
    /// Metadata document URL, or `dexscreener`.
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub observed_at: Option<String>,
}

/// One further metadata document on `project.additional_documents`.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTokenProjectDocument {
    #[serde(default)]
    pub source: Option<String>,
    /// The document verbatim (deployer-controlled, no fixed schema); `None` when truncated.
    #[serde(default)]
    pub metadata: Option<serde_json::Value>,
    #[serde(default)]
    pub truncated: Option<bool>,
}

/// `project.website_check`: whether the project website mentions this token.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcWebsiteCheck {
    /// `not_checked` | `found` | `not_found_on_checked_page` | `unreachable`.
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub token: Option<String>,
    #[serde(default)]
    pub observed_at: Option<String>,
}

/// `project` on [`TokenDetailResponse`].
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTokenProject {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub github: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
    #[serde(default)]
    pub twitter: Option<String>,
    #[serde(default)]
    pub telegram: Option<String>,
    #[serde(default)]
    pub discord: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub image_url: Option<String>,
    /// The metadata document (token URI) the snapshot was read from.
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub observed_at: Option<String>,
    #[serde(default)]
    pub created_on: Option<String>,
    /// Per-field provenance keyed by project field name.
    #[serde(default)]
    pub sources: Option<HashMap<String, RhcTokenProjectSource>>,
    /// Publisher metadata document verbatim (deployer-controlled, no fixed schema).
    #[serde(default)]
    pub metadata: Option<serde_json::Value>,
    #[serde(default)]
    pub onchain_metadata: Option<serde_json::Value>,
    #[serde(default)]
    pub additional_documents: Option<Vec<RhcTokenProjectDocument>>,
    #[serde(default)]
    pub metadata_truncated: Option<bool>,
    #[serde(default)]
    pub website_check: Option<RhcWebsiteCheck>,
}

// ─── Tokens: token intel (top-traders / flow / peak-history / holders) ───────

/// Query parameters for [`Tokens::top_traders`](crate::api::tokens::Tokens::top_traders).
#[derive(Debug, Clone, Default, Serialize)]
pub struct TopTradersParams {
    /// Rows to return. Capped at 50 on PRO, 200 on ULTRA/BUSINESS. Default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Page offset (0..=10000).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
    /// `Some(true)` opts this request in to the async FIFO outcome (sent as
    /// `async=true`, the query form of `Prefer: respond-async`) when the server
    /// offers it: a FIFO computation that misses the interactive budget is
    /// queued and answered `fifo_status: "pending"` with `fifo_job`; poll it with
    /// [`Tokens::fifo_job`](crate::api::tokens::Tokens::fifo_job). Key mode only.
    #[serde(rename = "async", skip_serializing_if = "Option::is_none")]
    pub respond_async: Option<bool>,
}

/// Query parameters for [`Tokens::flow`](crate::api::tokens::Tokens::flow).
#[derive(Debug, Clone, Default, Serialize)]
pub struct FlowParams {
    /// Lookback window: `1h`, `6h`, `24h` or `7d`. Default `24h`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
}

/// Query parameters for [`Tokens::peak_history`](crate::api::tokens::Tokens::peak_history).
#[derive(Debug, Clone, Default, Serialize)]
pub struct PeakHistoryParams {
    /// Curve window: `24h`, `7d`, `30d` or `all`. Default `7d`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    /// `"false"` to skip the series and return only the peak summary.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curve: Option<String>,
}

/// Query parameters for [`Tokens::holders`](crate::api::tokens::Tokens::holders).
#[derive(Debug, Clone, Default, Serialize)]
pub struct HoldersParams {
    /// Rows to return. Capped at 50 on PRO, 200 on ULTRA/BUSINESS. Default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Page offset (0..=10000).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
    /// Opt in to per-holder `wallet_flags` + top-level `wallet_flags_meta`
    /// (current holder page only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_wallet_flags: Option<bool>,
}

/// One holder-growth window (`1h` / `24h` / `7d`) inside
/// [`HolderGrowth`] on `GET /rhc/tokens/{address}/holders`.
///
/// Every count is `None` when the window could not be resolved (the chain had
/// no ingested trades in it). Pools and burn addresses are excluded from all
/// counts.
#[derive(Debug, Clone, Deserialize)]
pub struct HolderGrowthWindow {
    /// Lowest block observed at-or-after now()−window (from our trade ingest, ~10 blocks/s).
    #[serde(default)]
    pub cutoff_block: Option<i64>,
    /// Addresses whose FIRST `Transfer` of this token landed at-or-after `cutoff_block` (any current balance).
    #[serde(default)]
    pub entered: Option<i64>,
    /// `entered` ∩ balance > 0.
    #[serde(default)]
    pub entered_still_holding: Option<i64>,
    /// Pre-existing holders whose last `Transfer` in the window left them at zero.
    #[serde(default)]
    pub exited: Option<i64>,
    /// `entered_still_holding − exited` ≈ change in `holder_count` over the window.
    #[serde(default)]
    pub net: Option<i64>,
}

/// The `holder_growth` object on `GET /rhc/tokens/{address}/holders`
/// ([`Tokens::holders`](crate::api::tokens::Tokens::holders)).
///
/// Entered / exited holders per window, read from the `Transfer`-log fold
/// (`first_seen_block` + `last_block`, zero-balance rows retained). The whole
/// object is `null` on the wire only if the growth read failed; a single window
/// is `None` when the chain had no ingested trades in it. Deserialize it from
/// the response with `serde_json::from_value(resp["holder_growth"].clone())`.
#[derive(Debug, Clone, Deserialize)]
pub struct HolderGrowth {
    #[serde(rename = "1h", default)]
    pub h1: Option<HolderGrowthWindow>,
    #[serde(rename = "24h", default)]
    pub h24: Option<HolderGrowthWindow>,
    #[serde(rename = "7d", default)]
    pub d7: Option<HolderGrowthWindow>,
    /// Server-side explanation of the semantics.
    #[serde(default)]
    pub note: Option<String>,
}

// ─── Tokens: candles ─────────────────────────────────────────────────────────

/// Query parameters for [`Tokens::candles`](crate::api::tokens::Tokens::candles).
#[derive(Debug, Clone, Default, Serialize)]
pub struct CandlesParams {
    /// Number of candles (most recent first, returned chronological). 1..=1000, default 240.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Lower bound on `bucket_start` (ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Upper bound on `bucket_start` (ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

/// A single 1-minute OHLC candle.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcCandle {
    pub bucket_start: String,
    pub open_price_usd: f64,
    pub high_price_usd: f64,
    pub low_price_usd: f64,
    pub close_price_usd: f64,
    #[serde(default)]
    pub open_mc_usd: Option<f64>,
    #[serde(default)]
    pub high_mc_usd: Option<f64>,
    #[serde(default)]
    pub low_mc_usd: Option<f64>,
    #[serde(default)]
    pub close_mc_usd: Option<f64>,
    #[serde(default)]
    pub close_liquidity_usd: Option<f64>,
    #[serde(default)]
    pub close_supply: Option<f64>,
    pub volume_usd: f64,
    #[serde(default)]
    pub volume_buy_usd: Option<f64>,
    #[serde(default)]
    pub volume_sell_usd: Option<f64>,
    pub trades: i64,
    #[serde(default)]
    pub buy_count: Option<i64>,
    #[serde(default)]
    pub sell_count: Option<i64>,
    #[serde(default)]
    pub dex: Option<String>,
    #[serde(default)]
    pub pool_address: Option<String>,
}

/// Response of [`Tokens::candles`](crate::api::tokens::Tokens::candles).
#[derive(Debug, Clone, Deserialize)]
pub struct CandlesResponse {
    pub chain: String,
    pub token_address: String,
    pub timeframe: String,
    pub candles: Vec<RhcCandle>,
    pub count: u32,
    /// Requested window bounds (ISO 8601), echoed.
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
    /// `true` when the server's page budget ran out before `limit` candles or `from` were reached.
    #[serde(default)]
    pub truncated: Option<bool>,
    /// Oldest instant actually searched; equals `from` when the whole window was scanned.
    #[serde(default)]
    pub covered_from: Option<String>,
    /// `none` (server 2026-11-07): only stored candles are returned; an empty
    /// bucket is absent, never synthesized.
    #[serde(default)]
    pub gap_fill: Option<String>,
    /// Start of the bucket containing `as_of` (server 2026-11-07). A candle at or
    /// after it is still OPEN and will change.
    #[serde(default)]
    pub open_bucket_start: Option<String>,
}

// ─── Tokens: KOL consensus ───────────────────────────────────────────────────

/// The KOL cohort's position on a token.
#[derive(Debug, Clone, Deserialize)]
pub struct KolConsensus {
    pub total_kol_buyers: i64,
    pub total_kol_sellers: i64,
    /// Fraction of KOL buyers who also sold (0–1).
    pub kol_exit_rate: f64,
    pub net_flow_eth: f64,
    pub total_buy_eth: f64,
    pub total_sell_eth: f64,
    #[serde(default)]
    pub first_kol_buy_at: Option<String>,
    #[serde(default)]
    pub last_kol_buy_at: Option<String>,
    #[serde(default)]
    pub first_touch_wallet: Option<String>,
    #[serde(default)]
    pub first_touch_at: Option<String>,
    /// Median MC at KOL buy. Null when the RHC pricer withheld MC under its
    /// liquidity gate.
    #[serde(default)]
    pub median_entry_mc_usd: Option<f64>,
    /// Number of buys with a `market_cap_usd_at_trade` — the median's sample size.
    #[serde(default)]
    pub entry_mc_samples: i64,
    pub total_trades: i64,
    /// ULTRA only — distinct KOL buyer wallets.
    #[serde(default)]
    pub buyers: Vec<String>,
    /// ULTRA only — KOL wallets that bought and sold.
    #[serde(default)]
    pub exited: Vec<String>,
}

/// Response of [`Tokens::kol_consensus`](crate::api::tokens::Tokens::kol_consensus).
#[derive(Debug, Clone, Deserialize)]
pub struct KolConsensusResponse {
    pub chain: String,
    pub token_address: String,
    #[serde(default)]
    pub current_mc_usd: Option<f64>,
    #[serde(default)]
    pub current_price_usd: Option<f64>,
    /// Null when no tracked KOL has traded the token.
    #[serde(default)]
    pub consensus: Option<KolConsensus>,
}

// ─── Tokens: buyer quality ───────────────────────────────────────────────────

/// Per-factor breakdown of a buyer-quality read.
#[derive(Debug, Clone, Deserialize)]
pub struct BuyerQualityBreakdown {
    pub early_buyers_analyzed: i64,
    pub alpha_wallet_count: i64,
    pub kol_count: i64,
    /// Early buyers flagged as part of a same-block launch bundle.
    pub bundle_buyer_count: i64,
    /// Early buyers on the rolling dump-cluster list (informational — does not
    /// move the score).
    pub dump_cluster_count: i64,
    /// Early buyers with ≥5 recent early-buyer appearances of any kind.
    pub recycled_early_buyer_count: i64,
    /// Percent (0–100), non-bot buyers with ≥3 tokens of history.
    #[serde(default)]
    pub avg_historical_win_rate: Option<f64>,
    pub bot_dominated: bool,
}

/// The 0–100 buyer-quality read.
#[derive(Debug, Clone, Deserialize)]
pub struct BuyerQuality {
    pub score: i64,
    pub confidence: Confidence,
    pub signal: QualitySignal,
    pub breakdown: BuyerQualityBreakdown,
}

/// Signal-availability block on a buyer-quality response.
#[derive(Debug, Clone, Deserialize)]
pub struct BuyerQualityCoverage {
    #[serde(default)]
    pub bundle_detection: Option<String>,
    #[serde(default)]
    pub dump_cluster_signal: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// Response of [`Tokens::buyer_quality`](crate::api::tokens::Tokens::buyer_quality).
#[derive(Debug, Clone, Deserialize)]
pub struct BuyerQualityResponse {
    pub chain: String,
    pub token_address: String,
    #[serde(default)]
    pub current_mc_usd: Option<f64>,
    /// `distinct_first_buy` (first 20 DISTINCT buyer EOAs) or `legacy_row_window` (fallback).
    #[serde(default)]
    pub cohort_selection: Option<String>,
    pub quality: BuyerQuality,
    #[serde(default)]
    pub coverage: Option<BuyerQualityCoverage>,
    /// Only with `include_balances=true` (PRO+): the early buyers counted in
    /// `dump_cluster_count` and what they hold NOW. Totals only when every
    /// member was read.
    #[serde(default)]
    pub dump_cluster_held_now: Option<DumpClusterHeldNow>,
    /// Present only when buyer data is insufficient.
    #[serde(default)]
    pub note: Option<String>,
}

/// Query parameters for
/// [`Tokens::buyer_quality_with`](crate::api::tokens::Tokens::buyer_quality_with).
#[derive(Debug, Clone, Default, Serialize)]
pub struct BuyerQualityParams {
    /// PRO+: add `dump_cluster_held_now` (current balances of the dump-cluster
    /// early buyers). The base response is unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_balances: Option<bool>,
}

/// `dump_cluster_held_now` on a buyer-quality response.
#[derive(Debug, Clone, Deserialize)]
pub struct DumpClusterHeldNow {
    #[serde(default)]
    pub cohort_size: Option<i64>,
    /// Dump-cluster members among the early buyers (= `dump_cluster_count`).
    #[serde(default)]
    pub members: Option<i64>,
    #[serde(default)]
    pub held_now: Option<RhcHeldNow>,
    #[serde(default)]
    pub wallets: Vec<RhcWalletBalanceNow>,
    #[serde(default)]
    pub note: Option<String>,
}

// ─── Tokens: launch-bundle detection ─────────────────────────────────────────

/// The scalar bundle signal.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcBundle {
    /// Bundle-cohort size (0 when none).
    pub wallet_count: i64,
    /// `same_block` = 3+ early buyers first-bought in one block; `none` = no cluster.
    pub bundle_kind: BundleKind,
    /// Net tokens still held ÷ tokens bought, [0,1]. The primary signal.
    #[serde(default)]
    pub held_ratio: Option<f64>,
    /// Net tokens held ÷ total supply, [0,1]; null when supply is unknown.
    #[serde(default)]
    pub held_pct_of_supply: Option<f64>,
    /// True when the cohort holds ≤0.5% of what it bought.
    pub fully_exited: bool,
    /// Cohort cumulative buy-side token volume (human-scaled).
    pub buy_volume: f64,
    /// Cohort net position (Σbuys − Σsells, human-scaled).
    pub tokens_held: f64,
    /// `swap_only` | `swap_and_transfers`. `swap_only` = token transfers are not
    /// applied; use `held_now` (opt-in) for balance-based figures.
    #[serde(default)]
    pub holdings_basis: Option<String>,
}

/// A single wallet in the bundle cohort. Empty for BASIC; top-10 for PRO;
/// full cohort for ULTRA. ULTRA-only identity fields default when absent.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcBundleWallet {
    /// Early-buyer rank (1 = first buyer).
    pub rank: i64,
    /// Buyer wallet (lowercase 0x).
    pub wallet: String,
    #[serde(default)]
    pub held_ratio: Option<f64>,
    pub has_sold: bool,
    /// Wallet is a tracked RHC KOL.
    #[serde(default)]
    pub is_kol: bool,
    /// ULTRA only — historical win-rate [0,1].
    #[serde(default)]
    pub win_rate: Option<f64>,
    /// ULTRA only — bot heuristic from `mv_rhc_alpha_wallets`.
    #[serde(default)]
    pub likely_bot: Option<bool>,
    /// ULTRA only — net position, human-scaled.
    #[serde(default)]
    pub tokens_held: Option<f64>,
    /// Only with `include_balances=true` (PRO+): this wallet's current
    /// `balanceOf(token)` from our node. `unverified` never means zero.
    #[serde(default)]
    pub balance_now: Option<RhcBalanceNow>,
}

/// Response of [`Tokens::bundle`](crate::api::tokens::Tokens::bundle).
#[derive(Debug, Clone, Deserialize)]
pub struct RhcBundleResponse {
    pub chain: String,
    pub token_address: String,
    pub bundle: RhcBundle,
    /// Only with `include_balances=true` (PRO+): the cohort's CURRENT balances,
    /// next to the swap-derived `bundle.*` figures. Totals only when every
    /// cohort wallet was read.
    #[serde(default)]
    pub held_now: Option<RhcHeldNow>,
    /// Empty for BASIC; top-10 for PRO; full cohort for ULTRA.
    #[serde(default)]
    pub wallets: Vec<RhcBundleWallet>,
}

/// Query parameters for [`Tokens::bundle_with`](crate::api::tokens::Tokens::bundle_with).
#[derive(Debug, Clone, Default, Serialize)]
pub struct BundleParams {
    /// PRO+: add `held_now` and per-wallet `balance_now` (current `balanceOf`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_balances: Option<bool>,
}

// ─── Tokens: batch ───────────────────────────────────────────────────────────

/// JSON body for the two batch POST endpoints: `{"addresses": [...]}`.
///
/// Built for you by [`Tokens::batch`](crate::api::tokens::Tokens::batch) and
/// [`Tokens::batch_buyer_quality`](crate::api::tokens::Tokens::batch_buyer_quality) —
/// exposed so callers can log or reuse the exact wire body.
#[derive(Debug, Clone, Default, Serialize)]
pub struct BatchAddressesRequest {
    pub addresses: Vec<String>,
}

/// Deployer reputation block on a batch token entry.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenBatchDeployer {
    /// Deployer wallet (lowercase 0x).
    pub address: String,
    /// How the deployer was attributed (e.g. the launchpad event).
    #[serde(default)]
    pub source: Option<String>,
    /// Present only when the deployer has a reputation row.
    #[serde(default)]
    pub tier: Option<String>,
    #[serde(default)]
    pub tokens_deployed: Option<i64>,
    /// Tokens that reached a $40K+ peak MC.
    #[serde(default)]
    pub graduated: Option<i64>,
    /// The $40K bar. Still returned, but it NO LONGER sets the tier.
    #[serde(default)]
    pub graduation_rate: Option<f64>,
    /// Tokens that peaked ≥ $100K MC.
    #[serde(default)]
    pub runners: Option<i64>,
    /// The $100K bar — this is what `tier` now rides on.
    #[serde(default)]
    pub runner_rate: Option<f64>,
}

/// One token in a batch response. Every REQUESTED address is echoed back, so
/// unknown tokens appear as `found: false` with the rest of the fields absent.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenBatchEntry {
    pub address: String,
    pub found: bool,
    /// Why a price field is null: `ok` | `no_price_yet` | `mc_unavailable` | `not_seen_yet`.
    #[serde(default)]
    pub status: Option<String>,
    /// Explanation, `found: false` only.
    #[serde(default)]
    pub hint: Option<String>,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub decimals: Option<i64>,
    #[serde(default)]
    pub launchpad: Option<String>,
    #[serde(default)]
    pub is_graduated: Option<bool>,
    #[serde(default)]
    pub graduated_at: Option<String>,
    #[serde(default)]
    pub first_seen_at: Option<String>,
    #[serde(default)]
    pub price_usd: Option<f64>,
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    #[serde(default)]
    pub fdv_usd: Option<f64>,
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
    /// Where `liquidity_usd` comes from: `pool_balances` | `v4_virtual_ceiling` |
    /// `bonding_curve_reserve` | `unknown_venue`.
    #[serde(default)]
    pub liquidity_source: Option<String>,
    /// `available` | `verified_zero` | `unavailable` (null liquidity, never zero).
    #[serde(default)]
    pub liquidity_status: Option<String>,
    #[serde(default)]
    pub peak_mc_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_at: Option<String>,
    #[serde(default)]
    pub primary_dex: Option<String>,
    #[serde(default)]
    pub last_trade_time: Option<String>,
    #[serde(default)]
    pub deployer: Option<TokenBatchDeployer>,
}

/// Response of [`Tokens::batch`](crate::api::tokens::Tokens::batch).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenBatchResponse {
    pub chain: String,
    /// One entry per requested address, in the order sent (de-duplicated).
    pub tokens: Vec<TokenBatchEntry>,
    pub requested: i64,
    /// How many of the requested addresses resolved to a known token.
    pub found: i64,
}

/// One token in a batch buyer-quality response.
///
/// Per-token failures degrade to an entry carrying `error` rather than failing
/// the whole batch — one unpriced token never costs you the other 19 results.
#[derive(Debug, Clone, Deserialize)]
pub struct BatchBuyerQualityEntry {
    pub chain: String,
    pub token_address: String,
    #[serde(default)]
    pub current_mc_usd: Option<f64>,
    /// `None` when this token failed to score — see `error`.
    #[serde(default)]
    pub quality: Option<BuyerQuality>,
    /// Present only when buyer data is insufficient.
    #[serde(default)]
    pub note: Option<String>,
    /// Present only when this one token failed to score.
    #[serde(default)]
    pub error: Option<String>,
}

/// Response of
/// [`Tokens::batch_buyer_quality`](crate::api::tokens::Tokens::batch_buyer_quality).
#[derive(Debug, Clone, Deserialize)]
pub struct BatchBuyerQualityResponse {
    pub chain: String,
    pub tokens: Vec<BatchBuyerQualityEntry>,
    pub requested: i64,
    /// Entries that scored (the rest carry `error`).
    pub scored: i64,
    /// The server-side cap — **20**, deliberately lower than the Solana batch
    /// cap of 50 (per-token cohort computation, not one set-based query).
    pub max_addresses: i64,
    #[serde(default)]
    pub coverage: Option<BuyerQualityCoverage>,
}

// ─── Deployer-hunter: leaderboard ────────────────────────────────────────────

/// Query parameters for
/// [`DeployerHunter::leaderboard`](crate::api::deployer_hunter::DeployerHunter::leaderboard).
#[derive(Debug, Clone, Default, Serialize)]
pub struct DeployerLeaderboardParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<DeployerLeaderboardSort>,
    /// Filter to one reputation tier.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<DeployerTier>,
    /// Minimum tokens deployed (1..=100000, default 3). Note that `elite`/`good`
    /// themselves require ≥5 launches **and** 24h of deployer history.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
}

/// A single deployer on the reputation leaderboard.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcDeployerRow {
    /// Deployer wallet (lowercase 0x).
    pub deployer_address: String,
    pub tokens_deployed: i64,
    /// Tokens that reached a $40K+ peak MC (the graduation milestone).
    pub graduated: i64,
    /// `graduated ÷ tokens_deployed` — the $40K bar. Still returned, but it no
    /// longer sets `tier` (only `spammer` still keys off it).
    pub graduation_rate: f64,
    /// Tokens that peaked ≥ $100K MC.
    pub runners: i64,
    /// `runners ÷ tokens_deployed` — the $100K bar. This is what `tier` rides
    /// on (migrations 267 + 269).
    pub runner_rate: f64,
    #[serde(default)]
    pub best_peak_mc_usd: Option<f64>,
    #[serde(default)]
    pub launchpads: Vec<String>,
    #[serde(default)]
    pub first_deploy_at: Option<String>,
    #[serde(default)]
    pub last_deploy_at: Option<String>,
    pub tier: String,
    // Deployer Hunter v2 fields (absent in a v1 response):
    #[serde(default)]
    pub rule_version: Option<String>,
    /// Launches at least 24 h old whose outcome is resolved.
    #[serde(default)]
    pub resolved_launches: Option<i64>,
    /// Organic durable runners among the resolved launches.
    #[serde(default)]
    pub organic_runners: Option<i64>,
    #[serde(default)]
    pub recent_rate: Option<f64>,
    #[serde(default)]
    pub lifetime_rate: Option<f64>,
    #[serde(default)]
    pub recent_resolved: Option<i64>,
    #[serde(default)]
    pub recent_organic: Option<i64>,
    #[serde(default)]
    pub recent_results: Option<Vec<RhcDeployerRecentResult>>,
    #[serde(default)]
    pub survival_1h_rate: Option<f64>,
    #[serde(default)]
    pub survival_sample: Option<i64>,
    #[serde(default)]
    pub independent_traders_median: Option<f64>,
    /// `none` | `suspected` | `manipulated`.
    #[serde(default)]
    pub manipulation_status: Option<String>,
    /// 0–1.
    #[serde(default)]
    pub manipulation_confidence: Option<f64>,
    /// `high` | `medium` | `low`.
    #[serde(default)]
    pub confidence: Option<String>,
    #[serde(default)]
    pub unsafe_recent_share: Option<f64>,
    #[serde(default)]
    pub cohort_7777_share: Option<f64>,
    #[serde(default)]
    pub instant_bundled_share: Option<f64>,
    #[serde(default)]
    pub history_days: Option<f64>,
    /// Open-ended coverage summary.
    #[serde(default)]
    pub coverage: Option<serde_json::Value>,
    #[serde(default)]
    pub computed_at: Option<String>,
    #[serde(default)]
    pub tier_reasons: Option<Vec<String>>,
}

/// One recent launch on a v2 leaderboard row.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcDeployerRecentResult {
    #[serde(default)]
    pub token: Option<String>,
    #[serde(default)]
    pub organic: Option<bool>,
    #[serde(default)]
    pub peak_mc_usd: Option<f64>,
    #[serde(default)]
    pub survived_1h: Option<bool>,
}

/// Response of
/// [`DeployerHunter::leaderboard`](crate::api::deployer_hunter::DeployerHunter::leaderboard).
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerLeaderboardResponse {
    pub chain: String,
    pub deployers: Vec<RhcDeployerRow>,
    /// v2 only.
    #[serde(default)]
    pub rule_version: Option<String>,
    /// v2 only: the sort applied.
    #[serde(default)]
    pub sort: Option<String>,
    /// v2 only: present when a pre-v2 sort name was mapped.
    #[serde(default)]
    pub sort_requested: Option<String>,
    /// v2 only.
    #[serde(default)]
    pub sort_note: Option<String>,
    /// The filtered deployer count; page with limit/offset until `has_more` is false.
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
    pub has_more: bool,
}

// ─── Deployer-hunter: single profile ─────────────────────────────────────────

/// One deployer's full reputation row.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcDeployer {
    pub deployer_address: String,
    pub tokens_deployed: i64,
    pub curve_tokens: i64,
    pub graduated: i64,
    #[serde(default)]
    pub bonding_rate: Option<f64>,
    pub runners: i64,
    /// `runners ÷ tokens_deployed` — the $100K bar that `tier` rides on.
    pub runner_rate: f64,
    #[serde(default)]
    pub best_peak_mc_usd: Option<f64>,
    #[serde(default)]
    pub launchpads: Vec<String>,
    #[serde(default)]
    pub first_deploy_at: Option<String>,
    #[serde(default)]
    pub last_deploy_at: Option<String>,
    pub tier: String,
}

/// One recent token by a deployer.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcDeployerToken {
    pub address: String,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub launchpad: Option<String>,
    #[serde(default)]
    pub is_graduated: Option<bool>,
    #[serde(default)]
    pub graduated_at: Option<String>,
    #[serde(default)]
    pub graduated_pool: Option<String>,
    #[serde(default)]
    pub first_seen_at: Option<String>,
    /// Live market cap.
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    /// All-time-high MC observed since ingestion.
    #[serde(default)]
    pub peak_mc_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_at: Option<String>,
}

/// Response of
/// [`DeployerHunter::profile`](crate::api::deployer_hunter::DeployerHunter::profile).
///
/// Unknown wallets return 200 with `is_deployer: false` (not a 404).
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerProfileResponse {
    pub chain: String,
    /// False if this wallet has never deployed a tracked token (`deployer` is then null).
    pub is_deployer: bool,
    pub address: String,
    #[serde(default)]
    pub deployer: Option<RhcDeployer>,
    /// Up to 50 most recent tokens by this deployer.
    #[serde(default)]
    pub recent_tokens: Vec<RhcDeployerToken>,
    /// Rows returned (capped at 50) — the true total is `deployer.tokens_deployed`.
    #[serde(default)]
    pub recent_tokens_count: i64,
}

// ─── Deployer-hunter: trajectory ─────────────────────────────────────────────

/// The trailing run at the end of a deployer's (chronological) launch history.
#[derive(Debug, Clone, Deserialize)]
pub struct TrajectoryStreak {
    /// `bond` (a graduation) | `fail` | `none`. Field names keep the Solana
    /// `bond` wording so the two chains stay drop-in compatible.
    #[serde(rename = "type")]
    pub kind: String,
    pub count: i64,
}

/// One rolling 10-launch window.
#[derive(Debug, Clone, Deserialize)]
pub struct TrajectoryWindow {
    /// 1-based index of the launch that closes this window.
    pub window_end: i64,
    /// Share of the window's launches that graduated (0–1).
    pub bond_rate: f64,
}

/// The best or worst rolling 10-launch stretch.
#[derive(Debug, Clone, Deserialize)]
pub struct TrajectoryStretch {
    pub start_index: i64,
    pub end_index: i64,
    pub bond_rate: f64,
}

/// A deployer's launch quality over time.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerTrajectory {
    pub current_streak: TrajectoryStreak,
    pub longest_bond_streak: i64,
    pub longest_fail_streak: i64,
    /// Rolling 10-launch success rates, oldest window first.
    #[serde(default)]
    pub rolling_bond_rates: Vec<TrajectoryWindow>,
    /// Latest rolling rate vs the lifetime rate, ±0.05.
    pub trend: TrajectoryTrend,
    #[serde(default)]
    pub avg_days_between_deploys: Option<f64>,
    /// Average launches burned between a miss and the next hit.
    #[serde(default)]
    pub avg_recovery_tokens: Option<f64>,
    #[serde(default)]
    pub best_stretch: Option<TrajectoryStretch>,
    #[serde(default)]
    pub worst_stretch: Option<TrajectoryStretch>,
    pub total_tokens_analyzed: i64,
}

/// Response of
/// [`DeployerHunter::trajectory`](crate::api::deployer_hunter::DeployerHunter::trajectory).
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerTrajectoryResponse {
    pub chain: String,
    /// False if this wallet has never deployed a tracked token.
    pub is_deployer: bool,
    pub address: String,
    #[serde(default)]
    pub deployer: Option<RhcDeployerRow>,
    /// What was actually counted per token: the $40K peak-MC graduation
    /// milestone — NOT the $100K runner bar that TIERS ride on.
    #[serde(default)]
    pub success_metric: Option<String>,
    /// `None` for an unknown wallet.
    #[serde(default)]
    pub trajectory: Option<DeployerTrajectory>,
    /// True when the analysis hit the 500-launch cap, so the curve is not the
    /// whole history.
    #[serde(default)]
    pub truncated: bool,
}

// ─── Deployer-hunter: launch history (paginated) ─────────────────────────────

/// Query parameters for
/// [`DeployerHunter::tokens`](crate::api::deployer_hunter::DeployerHunter::tokens).
#[derive(Debug, Clone, Default, Serialize)]
pub struct DeployerTokensParams {
    /// Page size (1..=100, default 50).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Page offset (0..=10000, default 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<DeployerTokensSort>,
    /// Opt in to `launches_24h` (indexed launches in a rolling UTC 24 h window).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_launches_24h: Option<bool>,
}

/// `launches_24h` on a deployer token-history response. Indexed observations
/// only, not a chain-complete count; `count` is `None` (never 0) unless
/// `status == "observed"`.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcLaunches24h {
    #[serde(default)]
    pub window_start: Option<String>,
    #[serde(default)]
    pub window_end: Option<String>,
    #[serde(default)]
    pub count: Option<i64>,
    /// `observed` | `source_unavailable` | `over_budget` | `source_incomplete` |
    /// `untracked_deployer`.
    #[serde(default)]
    pub status: Option<String>,
    /// `indexed_observations_only`.
    #[serde(default)]
    pub completeness: Option<String>,
    #[serde(default)]
    pub provenance: Option<String>,
    #[serde(default)]
    pub row_cap_per_source: Option<i64>,
    #[serde(default)]
    pub source_rows: Option<serde_json::Value>,
}

/// One token in a deployer's paginated launch history.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerTokenRow {
    pub address: String,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub launchpad: Option<String>,
    /// How the deployer was attributed for this token.
    #[serde(default)]
    pub deployer_source: Option<String>,
    #[serde(default)]
    pub is_graduated: Option<bool>,
    #[serde(default)]
    pub graduated_at: Option<String>,
    #[serde(default)]
    pub first_seen_at: Option<String>,
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_at: Option<String>,
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
}

/// Response of
/// [`DeployerHunter::tokens`](crate::api::deployer_hunter::DeployerHunter::tokens).
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerTokensResponse {
    pub chain: String,
    pub is_deployer: bool,
    pub address: String,
    #[serde(default)]
    pub deployer: Option<RhcDeployerRow>,
    #[serde(default)]
    pub tokens: Vec<DeployerTokenRow>,
    /// The deployer's lifetime launch count — page until `has_more` is false.
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
    pub has_more: bool,
    #[serde(default)]
    pub sort: Option<String>,
    /// `"page"` when `sort = peak_mc_usd` — the ordering was applied to this page
    /// only, not the whole history.
    #[serde(default)]
    pub sort_scope: Option<String>,
    /// Only with `include_launches_24h=true`.
    #[serde(default)]
    pub launches_24h: Option<RhcLaunches24h>,
}

// ─── Deployer-hunter: best tokens ────────────────────────────────────────────

/// Query parameters for
/// [`DeployerHunter::best_tokens`](crate::api::deployer_hunter::DeployerHunter::best_tokens).
#[derive(Debug, Clone, Default, Serialize)]
pub struct BestTokensParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<BestTokensPeriod>,
    /// Max tokens (1..=50, default 10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// Reputation block on a best-tokens row.
#[derive(Debug, Clone, Deserialize)]
pub struct BestTokenDeployer {
    pub address: String,
    /// `elite` or `good` — earned on the $100K `runner_rate`.
    pub tier: String,
    /// The $40K bar. Returned, but it no longer sets the tier.
    #[serde(default)]
    pub graduation_rate: Option<f64>,
    #[serde(default)]
    pub runner_rate: Option<f64>,
    pub tokens_deployed: i64,
}

/// A token launched in the window by a currently-reputable deployer.
#[derive(Debug, Clone, Deserialize)]
pub struct BestToken {
    pub address: String,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub launchpad: Option<String>,
    #[serde(default)]
    pub first_seen_at: Option<String>,
    #[serde(default)]
    pub is_graduated: Option<bool>,
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_at: Option<String>,
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
    #[serde(default)]
    pub deployer: Option<BestTokenDeployer>,
}

/// Response of
/// [`DeployerHunter::best_tokens`](crate::api::deployer_hunter::DeployerHunter::best_tokens).
#[derive(Debug, Clone, Deserialize)]
pub struct BestTokensResponse {
    pub chain: String,
    /// Ranked by peak MC, descending.
    pub tokens: Vec<BestToken>,
    pub period: String,
    pub limit: i64,
    /// Size of the elite/good deployer population the window was drawn from.
    pub reputable_deployers: i64,
    /// Launches considered before ranking. Absent when the population was empty.
    #[serde(default)]
    pub candidates_scanned: Option<i64>,
    /// True when the top-N was drawn from the 1000 most RECENT launches in the
    /// period rather than the whole period.
    #[serde(default)]
    pub truncated: bool,
}

// ─── Deployer-hunter: chain-wide stats ───────────────────────────────────────

/// Population of one reputation tier.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerTierCount {
    pub deployers: i64,
    pub tokens: i64,
}

/// The ACTIVE tier thresholds, so you can see what `elite` currently means
/// instead of guessing from the label.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerTierRules {
    /// Earned on the $100K `runner_rate` (migrations 267 + 269).
    #[serde(default)]
    pub elite: Option<String>,
    #[serde(default)]
    pub good: Option<String>,
    /// The one tier still keyed off `graduation_rate` — detecting trash is a
    /// different question from detecting quality.
    #[serde(default)]
    pub spammer: Option<String>,
    #[serde(default)]
    pub neutral: Option<String>,
}

/// Response of
/// [`DeployerHunter::stats`](crate::api::deployer_hunter::DeployerHunter::stats).
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerStatsResponse {
    pub chain: String,
    pub total_deployers: i64,
    pub total_tokens: i64,
    /// `elite` + `good` deployers.
    pub reputable_deployers: i64,
    /// Tier name → population.
    #[serde(default)]
    pub by_tier: HashMap<String, DeployerTierCount>,
    /// Share of all indexed tokens deployed by `spammer`-tier wallets.
    #[serde(default)]
    pub spam_token_share: Option<f64>,
    pub alerts_24h: i64,
    pub alerts_7d: i64,
    pub tier_rules: DeployerTierRules,
    /// `"peak market cap >= $40,000"`.
    pub graduation_definition: String,
    /// `"peak market cap >= $100,000"`.
    pub runner_definition: String,
    /// Deployer Hunter v2 only.
    #[serde(default)]
    pub rule_version: Option<String>,
    /// Deployer Hunter v2 only: the success event the tiers are earned on.
    #[serde(default)]
    pub organic_runner_definition: Option<String>,
}

// ─── Deployer-hunter: alerts ─────────────────────────────────────────────────

/// Query parameters for
/// [`DeployerHunter::alerts`](crate::api::deployer_hunter::DeployerHunter::alerts).
#[derive(Debug, Clone, Default, Serialize)]
pub struct DeployerAlertsParams {
    /// Matched against the READ-TIME `tier`, not the snapshot, so the filter and
    /// the payload always agree.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployer_tier: Option<DeployerTier>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<DeployerAlertPriority>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert_type: Option<DeployerAlertType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub launchpad: Option<String>,
    /// Minimum market cap at alert time (USD).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc: Option<f64>,
    /// `true` disables the default $100 liquidity floor and returns the raw tape.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_untradeable: Option<bool>,
    /// ISO 8601 — only alerts with `event_at` strictly newer. The
    /// incremental-polling idiom: pass back `next_event_at`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// ISO 8601 cursor — only alerts strictly older. Takes precedence over
    /// `offset`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// Max alerts (1..=500, default 50). BASIC/PRO are capped at 50; only ULTRA
    /// gets the full requested limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Page offset (0..=10000, default 0). Ignored when `before` is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
}

/// A single deployer alert.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcDeployerAlert {
    pub id: String,
    pub deployer_address: String,
    #[serde(default)]
    pub token_address: Option<String>,
    #[serde(default)]
    pub token_symbol: Option<String>,
    #[serde(default)]
    pub token_name: Option<String>,
    pub alert_type: DeployerAlertType,
    #[serde(default)]
    pub title: Option<String>,
    /// Restated at read time in terms of the $100K runner rate for elite/good
    /// deployers, replacing snapshot copy that quoted the $40K graduation rate.
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub launchpad: Option<String>,
    /// The deployer's CURRENT tier, resolved at read time — not the snapshot.
    #[serde(default)]
    pub tier: Option<String>,
    /// The snapshot written when the alert fired.
    #[serde(default)]
    pub tier_at_alert: Option<String>,
    /// True when `tier` and `tier_at_alert` disagree.
    #[serde(default)]
    pub tier_is_stale: bool,
    #[serde(default)]
    pub mc_at_alert: Option<f64>,
    #[serde(default)]
    pub current_mc_usd: Option<f64>,
    /// Live liquidity — what the tradability filter gates on.
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
    pub priority: DeployerAlertPriority,
    pub is_active: bool,
    pub created_at: String,
    /// When the on-chain event actually happened. This is the ordering key.
    #[serde(default)]
    pub event_at: Option<String>,
    /// Deployer Hunter v2 only: reputation summary at read time.
    #[serde(default)]
    pub deployer_reputation: Option<RhcDeployerV2Reputation>,
    /// Deployer Hunter v2 only: per-launch outcome; `None` until scored (or v1).
    #[serde(default)]
    pub token_outcome: Option<RhcDeployerTokenOutcome>,
}

/// `deployer_reputation` on a v2 [`RhcDeployerAlert`].
#[derive(Debug, Clone, Deserialize)]
pub struct RhcDeployerV2Reputation {
    /// `elite` | `good` | `neutral` | `spammer`.
    #[serde(default)]
    pub tier: Option<String>,
    #[serde(default)]
    pub rule_version: Option<String>,
    #[serde(default)]
    pub resolved_launches: Option<i64>,
    #[serde(default)]
    pub organic_runners: Option<i64>,
    #[serde(default)]
    pub recent_rate: Option<f64>,
    #[serde(default)]
    pub survival_1h_rate: Option<f64>,
    #[serde(default)]
    pub survival_sample: Option<i64>,
    #[serde(default)]
    pub manipulation_status: Option<String>,
    #[serde(default)]
    pub confidence: Option<String>,
}

/// `token_outcome` on a v2 [`RhcDeployerAlert`].
#[derive(Debug, Clone, Deserialize)]
pub struct RhcDeployerTokenOutcome {
    #[serde(default)]
    pub rule_version: Option<String>,
    #[serde(default)]
    pub launched_at: Option<String>,
    #[serde(default)]
    pub detected_at: Option<String>,
    #[serde(default)]
    pub detected_mc_usd: Option<f64>,
    #[serde(default)]
    pub detection_delay_s: Option<i64>,
    #[serde(default)]
    pub resolved: Option<bool>,
    #[serde(default)]
    pub reached_100k: Option<bool>,
    #[serde(default)]
    pub durable_runner: Option<bool>,
    #[serde(default)]
    pub organic_runner: Option<bool>,
    #[serde(default)]
    pub independent_traders: Option<i64>,
    #[serde(default)]
    pub survived_1h: Option<bool>,
    /// `safe` | `unsafe` | `unknown`.
    #[serde(default)]
    pub risk_status: Option<String>,
    #[serde(default)]
    pub manipulation_flags: Option<Vec<String>>,
    #[serde(default)]
    pub manipulation_confidence: Option<f64>,
    #[serde(default)]
    pub confidence: Option<String>,
}

/// Response of
/// [`DeployerHunter::alerts`](crate::api::deployer_hunter::DeployerHunter::alerts).
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerAlertsResponse {
    pub chain: String,
    pub alerts: Vec<RhcDeployerAlert>,
    pub limit: i64,
    pub offset: i64,
    /// The active setting, echoed back — `"liquidity_usd >= $100"` or
    /// `"off (include_untradeable=true)"`.
    pub tradability_filter: String,
    /// Constant statement of the uniswap-v4 ceiling semantics (see per-row `liquidity_basis`).
    #[serde(default)]
    pub liquidity_note: Option<String>,
    /// Newest `event_at` on this page — pass as `since` to poll forward.
    #[serde(default)]
    pub next_event_at: Option<String>,
    /// Oldest `event_at` on this page — pass as `before` to page backwards.
    #[serde(default)]
    pub next_before: Option<String>,
    #[serde(default)]
    pub data_age_seconds: Option<i64>,
}

// ─── Deployer-hunter: deploy history (PRO+) ──────────────────────────────────

/// Query parameters for
/// [`DeployerHunter::history`](crate::api::deployer_hunter::DeployerHunter::history).
#[derive(Debug, Clone, Default, Serialize)]
pub struct DeployerHistoryParams {
    /// Page size (1..=1000, default 100).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Page offset (0..=100000, default 0).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
}

/// One token in a deployer's deploy history.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerHistoryToken {
    pub address: String,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub launchpad: Option<String>,
    #[serde(default)]
    pub is_graduated: Option<bool>,
    #[serde(default)]
    pub graduated_at: Option<String>,
    #[serde(default)]
    pub graduated_pool: Option<String>,
    #[serde(default)]
    pub first_seen_at: Option<String>,
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_at: Option<String>,
}

/// Response of
/// [`DeployerHunter::history`](crate::api::deployer_hunter::DeployerHunter::history).
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerHistoryResponse {
    pub chain: String,
    pub is_deployer: bool,
    pub address: String,
    #[serde(default)]
    pub deployer: Option<RhcDeployerRow>,
    /// Newest first, with a stable tiebreaker so pages never overlap or skip.
    #[serde(default)]
    pub tokens: Vec<DeployerHistoryToken>,
    /// Exact count.
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
    pub has_more: bool,
}

// ─── Deployer-hunter: recent graduations ─────────────────────────────────────

/// Query parameters for
/// [`DeployerHunter::recent_bonds`](crate::api::deployer_hunter::DeployerHunter::recent_bonds).
#[derive(Debug, Clone, Default, Serialize)]
pub struct RecentBondsParams {
    /// Filter by the deployer's tier. Tiers ride the $100K runner rate, not the
    /// $40K graduation bar this feed is keyed on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployer_tier: Option<DeployerTier>,
    /// Raise the peak-MC floor (USD). Never lowers it below $40K.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_peak: Option<f64>,
    /// Max tokens (1..=200, default 50).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// A token that crossed the $40K peak-MC graduation milestone.
#[derive(Debug, Clone, Deserialize)]
pub struct RecentBondToken {
    pub address: String,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub launchpad: Option<String>,
    #[serde(default)]
    pub is_graduated: Option<bool>,
    #[serde(default)]
    pub deployer_address: Option<String>,
    #[serde(default)]
    pub deployer_tier: Option<String>,
    #[serde(default)]
    pub first_seen_at: Option<String>,
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_usd: Option<f64>,
    #[serde(default)]
    pub peak_mc_at: Option<String>,
}

/// Response of
/// [`DeployerHunter::recent_bonds`](crate::api::deployer_hunter::DeployerHunter::recent_bonds).
#[derive(Debug, Clone, Deserialize)]
pub struct RecentBondsResponse {
    pub chain: String,
    /// The graduation milestone in USD — 40000.
    pub graduation_mc: i64,
    /// Newest peak first.
    pub tokens: Vec<RecentBondToken>,
    pub limit: i64,
    /// Newest peak timestamp on this page (informational).
    #[serde(default)]
    pub next_peak_mc_at: Option<String>,
}

// ─── Alpha wallets ───────────────────────────────────────────────────────────

/// Query parameters for
/// [`AlphaWallets::list`](crate::api::alpha_wallets::AlphaWallets::list).
#[derive(Debug, Clone, Default, Serialize)]
pub struct AlphaWalletsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub classification: Option<AlphaClassification>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity: Option<AlphaIdentity>,
    /// Minimum share of trades in launchpad memecoins (0–1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_memecoin_share: Option<f64>,
    /// Maximum average market cap traded — filter to low-cap degens.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_avg_mc_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_net_eth: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_win_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_win_rate: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_trades: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_tokens: Option<u32>,
    /// Minimum ETH deployed (whale/size filter).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_buy_eth: Option<f64>,
    /// Only wallets that traded within the last N hours (1..=720).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_hours: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<AlphaSort>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<SortOrder>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
}

/// A single smart-money wallet on Robinhood Chain.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcAlphaWallet {
    /// Trader EOA (lowercase 0x).
    pub wallet: String,
    /// `bot` | `smart_money` | `trader`.
    pub classification: String,
    pub is_known_kol: bool,
    pub trades: i64,
    pub tokens: i64,
    pub buy_eth: f64,
    pub sell_eth: f64,
    /// Realized net flow (sell − buy).
    pub net_eth: f64,
    #[serde(default)]
    pub win_rate: Option<f64>,
    /// Share of trades in launchpad memecoins (vs tokenized stocks/stables).
    #[serde(default)]
    pub memecoin_share: Option<f64>,
    #[serde(default)]
    pub avg_trade_mc_usd: Option<f64>,
    #[serde(default)]
    pub last_trade_at: Option<String>,
    /// Share of gross ETH extracted from tokens the wallet never bought
    /// (deployer/insider dumps). `None` = never sold. Wallets at ≥ 0.5 are
    /// excluded unless `include_zero_cost_dumps=true`.
    #[serde(default)]
    pub zero_cost_share: Option<f64>,
}

/// Interim attribution disclosure on wallet-level aggregates: figures come from
/// attributed trades only; `trader_eoa` was written reliably only from
/// 2026-07-18, so earlier history is not reflected.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcAttributionNote {
    pub attribution_complete_from: String,
    pub note: String,
}

/// Response of
/// [`AlphaWallets::list`](crate::api::alpha_wallets::AlphaWallets::list).
#[derive(Debug, Clone, Deserialize)]
pub struct AlphaWalletsResponse {
    pub chain: String,
    pub wallets: Vec<RhcAlphaWallet>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
    pub has_more: bool,
    /// Interim attribution disclosure (pre-2026-07-18 history not reflected).
    #[serde(default)]
    pub attribution: Option<RhcAttributionNote>,
}

// ─── Streaming ───────────────────────────────────────────────────────────────

/// Your WebSocket streaming token, as returned by
/// [`Stream::get_token`](crate::api::stream::Stream::get_token) and
/// [`Stream::rotate_token`](crate::api::stream::Stream::rotate_token).
///
/// **Stream tokens do not expire** (since 2026-08-27). `get_token` returns the
/// same value on every call; it only stops working when your subscription
/// lapses or you explicitly rotate it (`{"rotate": true}` — the previous value
/// then stays valid for 60 s so live sockets can reconnect). A WebSocket close
/// code `4001` means "mint a new token", never "the timer ran out".
///
/// Subscribe to the Robinhood Chain channels [`RHC_KOL_TRADES`](crate::api::stream::RHC_KOL_TRADES),
/// [`RHC_DEX_TRADES`](crate::api::stream::RHC_DEX_TRADES) (ULTRA+), or the four
/// rule-engine channels after connecting to `ws_url`.
#[derive(Debug, Clone, Deserialize)]
pub struct StreamToken {
    pub token: String,
    /// Always `None` since 2026-08-27 — stream tokens do not expire; kept for
    /// wire compatibility. Do not schedule refreshes on it.
    #[serde(default)]
    pub expires_at: Option<String>,
    /// Always `None` since 2026-08-27 — stream tokens do not expire; kept for
    /// wire compatibility.
    #[serde(default)]
    pub next_refresh_at: Option<String>,
    /// `Some(true)` when this call replaced an existing token (a
    /// `{"rotate": true}` request — see
    /// [`Stream::rotate_token`](crate::api::stream::Stream::rotate_token));
    /// `Some(false)` when the existing token was returned unchanged or was
    /// minted for the first time. `None` from servers older than 2026-08-27.
    #[serde(default)]
    pub rotated: Option<bool>,
    /// Human-readable lifetime statement from the server: the token does not
    /// expire, is identical on every call, and dies only on subscription lapse
    /// or an explicit rotation. `None` from servers older than 2026-08-27.
    #[serde(default)]
    pub lifetime: Option<String>,
    pub ws_url: String,
    /// Only present for ULTRA-tier subscribers.
    #[serde(default)]
    pub dex_ws_url: Option<String>,
    #[serde(default)]
    pub usage: Option<String>,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

/// A single live WebSocket session for your account.
#[derive(Debug, Clone, Deserialize)]
pub struct StreamSession {
    /// Numeric session id (serialized as a string). Pass to
    /// [`Stream::kill_session`](crate::api::stream::Stream::kill_session).
    pub id: String,
    /// Originating service: `"ws-streaming"` or `"dex-stream"`.
    pub service: String,
    pub tier: String,
    pub channels: Vec<String>,
    pub connected_at: String,
    #[serde(default)]
    pub remote_ip: Option<String>,
    /// Messages pushed to this socket so far.
    pub messages_sent: u64,
}

/// Response of [`Stream::sessions`](crate::api::stream::Stream::sessions).
#[derive(Debug, Clone, Deserialize)]
pub struct StreamSessionsResponse {
    pub sessions: Vec<StreamSession>,
    pub count: u32,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

/// Response of [`Stream::kill_session`](crate::api::stream::Stream::kill_session).
#[derive(Debug, Clone, Deserialize)]
pub struct StreamSessionEvicted {
    pub evicted: bool,
    pub id: String,
    #[serde(default, rename = "_rid")]
    pub _rid: Option<String>,
}

// ─── Rule engines: shared ────────────────────────────────────────────────────

/// Where a fired rule is delivered.
///
/// [`Websocket`](Self::Websocket) needs no `webhook_url`; anything else requires
/// one (HTTPS only, SSRF-checked server-side).
///
/// ⚠️ A `webhook_secret` is minted **once**, at creation, and keys off whether a
/// `webhook_url` was supplied — NOT off `delivery_mode`. Sending
/// `delivery_mode: Websocket` together with a `webhook_url` still mints one.
/// Webhook payloads are signed HMAC-SHA256 over `<timestamp>.<body>` in the
/// `X-MadeOnSol-Signature` header.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DeliveryMode {
    Webhook,
    Websocket,
    Both,
}

impl DeliveryMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Webhook => "webhook",
            Self::Websocket => "websocket",
            Self::Both => "both",
        }
    }
}

/// Response of every rule-engine `DELETE`.
///
/// `deleted` is always `true` — a delete that matched nothing returns a 404
/// [`Error::Api`](crate::Error) instead.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcDeletedResponse {
    /// Always `"robinhood"`.
    pub chain: String,
    pub deleted: bool,
}

// ─── Rule engine: copy-trade subscriptions ───────────────────────────────────

/// Which side of the tape a copy-trade rule reacts to.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CopyTradeOnlyAction {
    Buy,
    Sell,
    Both,
}

impl CopyTradeOnlyAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Buy => "buy",
            Self::Sell => "sell",
            Self::Both => "both",
        }
    }
}

/// How the suggested size is derived from the source trade.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CopyTradeSizingMode {
    /// `sizing_amount` is a flat ETH size.
    Fixed,
    /// `sizing_amount` multiplies the source trade's ETH size.
    Proportional,
    /// `sizing_amount` is a percentage of the source trade's ETH size.
    PercentSource,
}

impl CopyTradeSizingMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Fixed => "fixed",
            Self::Proportional => "proportional",
            Self::PercentSource => "percent_source",
        }
    }
}

/// One Robinhood Chain copy-trade rule.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcCopyTradeSubscription {
    /// Numeric identity primary key (bigint).
    pub id: i64,
    #[serde(default)]
    pub name: Option<String>,
    /// Lowercase `0x` wallets this rule follows — the API lowercases on write.
    /// Never empty.
    pub source_wallets: Vec<String>,
    /// Minimum source-trade size, in ETH, for the rule to fire.
    pub min_trade_eth: f64,
    pub only_action: CopyTradeOnlyAction,
    pub sizing_mode: CopyTradeSizingMode,
    /// ETH when `sizing_mode` is [`Fixed`](CopyTradeSizingMode::Fixed), else the
    /// multiplier / percentage applied to the source trade.
    pub sizing_amount: f64,
    pub delivery_mode: DeliveryMode,
    #[serde(default)]
    pub webhook_url: Option<String>,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
    /// Deprecated 2026-10-04 (kept, still filled): source wallets that are
    /// tracked RHC KOL wallets (`kol_evm_wallets`). KOL enrichment only under
    /// `source_admission` `"any_wallet"`; under the legacy `"kol_only"` engine only
    /// these fire. `None` when the tracking read failed, or on servers before
    /// 2026-09-25.
    #[serde(default)]
    pub source_wallets_tracked: Option<Vec<String>>,
    /// Deprecated 2026-10-04 (kept, still filled): source wallets that are not
    /// tracked KOL wallets. They fire like any other wallet under `"any_wallet"`;
    /// under the legacy `"kol_only"` engine they never produce a signal.
    #[serde(default)]
    pub source_wallets_untracked: Option<Vec<String>>,
    /// Present only when something needs attention (legacy `"kol_only"`:
    /// `untracked_source_wallets`); omitted under `"any_wallet"`.
    #[serde(default)]
    pub warnings: Option<Vec<CopyTradeRuleWarning>>,
    /// Server 2026-10-02 — whether the rule can fire right now, separate from
    /// `is_active` (your switch). Under `"any_wallet"` (2026-10-04):
    /// `"eligible"`, or an infrastructure state — `"monitoring_pending"` (rule
    /// changed after the engine's last load, live within seconds),
    /// `"monitoring_unavailable"` (engine / trade stream not reporting, see
    /// `monitoring_reasons`), `"source_capacity_unavailable"`. Legacy
    /// `"kol_only"`: `"no_tracked_sources"` | `"unknown"` (never assumed
    /// eligible). `None` on older servers.
    #[serde(default)]
    pub operational_state: Option<String>,
    /// Server 2026-10-04 — which trades the RUNNING engine admits: `"any_wallet"`
    /// (any valid 0x wallet, KOL or not; the ERC-4337 userOp sender on bundled
    /// transactions) or legacy `"kol_only"`. `None` = unknown (legacy semantics).
    #[serde(default)]
    pub source_admission: Option<String>,
    /// Server 2026-10-04 — present only with `operational_state`
    /// `"monitoring_unavailable"`: e.g. `dex_stream_stale`, `trade_stream_stale`,
    /// `source_producer_stale`, `bus_disconnected`, `engine_state_stale`.
    #[serde(default)]
    pub monitoring_reasons: Option<Vec<String>>,
    /// Server 2026-12-06 — live delivery of this rule's signals over the last
    /// 7 days. `None` = absent or `null` (the summary could not be read:
    /// unknown, not zero).
    #[serde(default)]
    pub delivery_7d: Option<RhcCopyTradeDelivery7d>,
}

/// Live delivery of a copy-trade rule's signals over the last 7 days (server
/// 2026-12-06). A signal is created when the source wallet trades and then
/// pushed (WebSocket and/or webhook); `not_delivered_*` count signals created
/// but not pushed live, by reason. A rule with no signals in the window has
/// `signals = Some(0)`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RhcCopyTradeDelivery7d {
    #[serde(default)]
    pub window_days: Option<u32>,
    /// Signals created in the window.
    #[serde(default)]
    pub signals: Option<u64>,
    /// Signals written to a live socket or accepted by the webhook.
    #[serde(default)]
    pub delivered: Option<u64>,
    /// Created while no WebSocket connection was open.
    #[serde(default)]
    pub not_delivered_ws_not_connected: Option<u64>,
    /// Created while a connection was open but not subscribed to the copy-trade
    /// channel.
    #[serde(default)]
    pub not_delivered_ws_not_subscribed: Option<u64>,
    /// Not delivered for another reason (webhook failure, replay dropped, ...).
    #[serde(default)]
    pub not_delivered_other: Option<u64>,
    #[serde(default)]
    pub last_signal_at: Option<String>,
    #[serde(default)]
    pub last_delivered_at: Option<String>,
}

/// A non-fatal note on a copy-trade rule; the rule is saved unchanged.
/// `code`: `"untracked_source_wallets"` | `"source_wallet_tracking_unavailable"`.
#[derive(Debug, Clone, Deserialize)]
pub struct CopyTradeRuleWarning {
    pub code: String,
    pub message: String,
}

/// Response of [`CopyTrade::list`](crate::api::copytrade::CopyTrade::list).
#[derive(Debug, Clone, Deserialize)]
pub struct CopyTradeListResponse {
    /// Always `"robinhood"`.
    pub chain: String,
    pub subscriptions: Vec<RhcCopyTradeSubscription>,
}

/// Body for [`CopyTrade::create`](crate::api::copytrade::CopyTrade::create).
///
/// `source_wallets` and `sizing_amount` are required; every other field takes a
/// server-side default. Unknown keys are **rejected with a 400**, not ignored.
///
/// There is **no market-cap band** here, unlike the Solana copy-trade rule: the
/// RHC notify payload carries no market cap, so a band could only be a per-event
/// DB lookup in the hot path of a ~3.3M-trades/day chain.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CopyTradeCreateParams {
    /// 1..=64 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Required. 1..=250 EVM addresses (`0x`, 40 hex), lowercased on write. The
    /// per-tier wallet cap is enforced server-side (PRO 5 / ULTRA 50 /
    /// BUSINESS 250) and a breach is a 400.
    pub source_wallets: Vec<String>,
    /// Minimum source-trade size in ETH, `>= 0`. Default 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_trade_eth: Option<f64>,
    /// Default [`Buy`](CopyTradeOnlyAction::Buy).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_action: Option<CopyTradeOnlyAction>,
    /// Default [`Fixed`](CopyTradeSizingMode::Fixed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sizing_mode: Option<CopyTradeSizingMode>,
    /// Required, strictly `> 0` — ETH size, or the multiplier / percentage, per
    /// `sizing_mode`.
    pub sizing_amount: f64,
    /// Default [`Webhook`](DeliveryMode::Webhook).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_mode: Option<DeliveryMode>,
    /// HTTPS only. Required unless `delivery_mode` is
    /// [`Websocket`](DeliveryMode::Websocket).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Response of [`CopyTrade::create`](crate::api::copytrade::CopyTrade::create).
#[derive(Debug, Clone, Deserialize)]
pub struct CopyTradeCreateResponse {
    pub chain: String,
    pub subscription: RhcCopyTradeSubscription,
    /// Shown **once** — store it now, it is never returned again. `None` when no
    /// `webhook_url` was supplied.
    #[serde(default)]
    pub webhook_secret: Option<String>,
    /// Either the "save the secret" note, or the name of the WebSocket channel
    /// to subscribe to (`rhc:copytrade:signals`).
    pub note: String,
    /// Mirror of `subscription.warnings` — present when any source wallet is
    /// untracked or the tracking lookup was unavailable.
    #[serde(default)]
    pub warnings: Option<Vec<CopyTradeRuleWarning>>,
}

/// Response of [`CopyTrade::get`](crate::api::copytrade::CopyTrade::get) and
/// [`CopyTrade::update`](crate::api::copytrade::CopyTrade::update).
#[derive(Debug, Clone, Deserialize)]
pub struct CopyTradeGetResponse {
    pub chain: String,
    pub subscription: RhcCopyTradeSubscription,
}

/// Body for [`CopyTrade::update`](crate::api::copytrade::CopyTrade::update).
///
/// Omitted fields are left untouched; an all-empty body is a 400.
///
/// `name` and `webhook_url` are nullable on the wire, so they are
/// `Option<Option<String>>`: `None` omits the key entirely, `Some(None)` sends
/// an explicit `null` (clears the value), `Some(Some(v))` sets it. Clearing
/// `webhook_url` while `delivery_mode` still requires one is rejected by the
/// database, so clear both together.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CopyTradeUpdateParams {
    /// `Some(None)` clears the label. 1..=64 characters otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Option<String>>,
    /// The per-tier wallet cap is re-checked, so a PRO rule cannot be PATCHed
    /// past its limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_wallets: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_trade_eth: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_action: Option<CopyTradeOnlyAction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sizing_mode: Option<CopyTradeSizingMode>,
    /// Strictly `> 0`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sizing_amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_mode: Option<DeliveryMode>,
    /// `Some(None)` clears the webhook URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

// ─── Rule engine: copy-trade signals ─────────────────────────────────────────

/// Query parameters for
/// [`CopyTrade::signals`](crate::api::copytrade::CopyTrade::signals).
#[derive(Debug, Clone, Default, Serialize)]
pub struct CopyTradeSignalsParams {
    /// Scope to one of your rules — 404 if you do not own it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_id: Option<i64>,
    /// ISO 8601 lower bound on `fired_at`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// 1..=500, default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// One fired copy-trade signal.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcCopyTradeSignal {
    pub id: i64,
    pub subscription_id: i64,
    pub fired_at: String,
    /// The followed wallet whose trade triggered the fire.
    pub source_wallet: String,
    pub action: TradeAction,
    pub token_address: String,
    #[serde(default)]
    pub token_symbol: Option<String>,
    #[serde(default)]
    pub token_name: Option<String>,
    /// Size of the source trade, in ETH.
    #[serde(default)]
    pub source_eth_amount: Option<f64>,
    /// Size your rule's `sizing_mode` implies, in ETH.
    #[serde(default)]
    pub suggested_eth_amount: Option<f64>,
    #[serde(default)]
    pub price_usd: Option<f64>,
    #[serde(default)]
    pub dex: Option<String>,
    pub tx_hash: String,
    pub delivered: bool,
    #[serde(default)]
    pub delivered_at: Option<String>,
}

/// Response of [`CopyTrade::signals`](crate::api::copytrade::CopyTrade::signals).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct CopyTradeSignalsResponse {
    pub chain: String,
    pub signals: Vec<RhcCopyTradeSignal>,
    /// ⚠️ The API **omits** this key when you own no copy-trade rules at all, so
    /// it defaults to 0 rather than failing to parse.
    #[serde(default)]
    pub count: u32,
}

// ─── Rule engine: price alerts ───────────────────────────────────────────────

/// Lifecycle of a price alert. `Recovered` and `Expired` are terminal.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PriceAlertStatus {
    Watching,
    Dipped,
    Recovered,
    Expired,
}

impl PriceAlertStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Watching => "watching",
            Self::Dipped => "dipped",
            Self::Recovered => "recovered",
            Self::Expired => "expired",
        }
    }
}

/// One Robinhood Chain price alert.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcPriceAlert {
    pub id: i64,
    #[serde(default)]
    pub name: Option<String>,
    pub token_address: String,
    #[serde(default)]
    pub token_symbol: Option<String>,
    /// Market cap captured at creation — the alert is a delta from the moment
    /// you set it, not from the token's all-time anything.
    pub baseline_mc_usd: f64,
    pub drop_pct: f64,
    /// `None` for a dip-only, terminal alert.
    #[serde(default)]
    pub recovery_pct: Option<f64>,
    pub status: PriceAlertStatus,
    /// Lowest market cap seen since the dip fired.
    #[serde(default)]
    pub dip_low_mc_usd: Option<f64>,
    #[serde(default)]
    pub dip_fired_at: Option<String>,
    pub delivery_mode: DeliveryMode,
    #[serde(default)]
    pub webhook_url: Option<String>,
    pub is_active: bool,
    /// Alerts self-expire 30 days after creation.
    pub expires_at: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Response of [`PriceAlerts::list`](crate::api::price_alerts::PriceAlerts::list).
#[derive(Debug, Clone, Deserialize)]
pub struct PriceAlertListResponse {
    pub chain: String,
    pub alerts: Vec<RhcPriceAlert>,
}

/// Body for
/// [`PriceAlerts::create`](crate::api::price_alerts::PriceAlerts::create).
///
/// Unknown keys are **rejected with a 400**, not ignored.
#[derive(Debug, Clone, Default, Serialize)]
pub struct PriceAlertCreateParams {
    /// 1..=64 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Required, EVM address (`0x`, 40 hex). The token must already be tracked
    /// on Robinhood Chain **with a market cap** to baseline against, else 400.
    pub token_address: String,
    /// Required. 0.01..=99.99.
    pub drop_pct: f64,
    /// 0.01..=1000. Omit for a dip-only, terminal alert.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery_pct: Option<f64>,
    /// Default [`Webhook`](DeliveryMode::Webhook).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_mode: Option<DeliveryMode>,
    /// HTTPS only. Required unless `delivery_mode` is
    /// [`Websocket`](DeliveryMode::Websocket).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// How Robinhood Chain price alerts are evaluated.
///
/// ⚠️ **Not parity with Solana.** RHC alerts are POLLED off `rhc_token_prices`
/// (`interval_seconds` ≈ 15) rather than reacting to a live sub-second price
/// loop, because the RHC price writer emits no `pg_notify`. Effective latency is
/// that interval plus the token's own price-update cadence.
#[derive(Debug, Clone, Deserialize)]
pub struct PriceAlertEvaluation {
    /// Always `"polled"`.
    pub mode: String,
    /// Poll interval in seconds (~15).
    pub interval_seconds: i64,
    pub note: String,
}

/// Response of
/// [`PriceAlerts::create`](crate::api::price_alerts::PriceAlerts::create).
#[derive(Debug, Clone, Deserialize)]
pub struct PriceAlertCreateResponse {
    pub chain: String,
    pub alert: RhcPriceAlert,
    /// Shown **once** — `None` when no `webhook_url` was supplied.
    #[serde(default)]
    pub webhook_secret: Option<String>,
    pub evaluation: PriceAlertEvaluation,
    /// Either the "save the secret" note, or the name of the WebSocket channel
    /// to subscribe to (`rhc:price_alert:events`).
    pub note: String,
}

/// Response of [`PriceAlerts::get`](crate::api::price_alerts::PriceAlerts::get)
/// and [`PriceAlerts::update`](crate::api::price_alerts::PriceAlerts::update).
#[derive(Debug, Clone, Deserialize)]
pub struct PriceAlertGetResponse {
    pub chain: String,
    pub alert: RhcPriceAlert,
}

/// Body for
/// [`PriceAlerts::update`](crate::api::price_alerts::PriceAlerts::update).
///
/// `token_address`, `drop_pct` and `recovery_pct` are **immutable** — retuning a
/// threshold mid-flight would make the alert's already-recorded events
/// uninterpretable. Delete and recreate instead; sending them is a 400.
///
/// `name` and `webhook_url` are nullable on the wire: `None` omits the key,
/// `Some(None)` sends an explicit `null`, `Some(Some(v))` sets it.
#[derive(Debug, Clone, Default, Serialize)]
pub struct PriceAlertUpdateParams {
    /// `Some(None)` clears the label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_mode: Option<DeliveryMode>,
    /// `Some(None)` clears the webhook URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

// ─── Rule engine: price-alert events ─────────────────────────────────────────

/// Which leg of a price alert fired.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PriceAlertEventType {
    Dip,
    Recovery,
}

impl PriceAlertEventType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Dip => "dip",
            Self::Recovery => "recovery",
        }
    }
}

/// Query parameters for
/// [`PriceAlerts::events`](crate::api::price_alerts::PriceAlerts::events).
#[derive(Debug, Clone, Default, Serialize)]
pub struct PriceAlertEventsParams {
    /// Scope to one of your alerts — 404 if you do not own it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<PriceAlertEventType>,
    /// ISO 8601 lower bound on `fired_at`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// 1..=500, default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// One fired dip or recovery event.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcPriceAlertEvent {
    pub id: i64,
    pub alert_id: i64,
    pub event_type: PriceAlertEventType,
    pub fired_at: String,
    pub token_address: String,
    pub baseline_mc_usd: f64,
    pub current_mc_usd: f64,
    /// Measured drop at fire time, in percent.
    #[serde(default)]
    pub drop_pct_actual: Option<f64>,
    #[serde(default)]
    pub dip_low_mc_usd: Option<f64>,
    /// Measured bounce off the dip low, in percent — recovery events only.
    #[serde(default)]
    pub recovery_pct_actual: Option<f64>,
    pub delivered: bool,
    #[serde(default)]
    pub delivered_at: Option<String>,
}

/// Response of
/// [`PriceAlerts::events`](crate::api::price_alerts::PriceAlerts::events).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct PriceAlertEventsResponse {
    pub chain: String,
    pub events: Vec<RhcPriceAlertEvent>,
    /// ⚠️ The API **omits** this key when you own no price alerts at all, so it
    /// defaults to 0 rather than failing to parse.
    #[serde(default)]
    pub count: u32,
}

// ─── Rule engine: KOL coordination alerts ────────────────────────────────────

/// One Robinhood Chain coordination rule.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcCoordinationAlertRule {
    /// UUID.
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    /// Distinct tracked-KOL buyers needed to fire (2..=50).
    pub min_kols: i64,
    /// Rolling window those buys must land inside, in minutes (1..=60).
    pub window_minutes: i64,
    /// Minimum coordination score to fire (0..=100).
    pub min_score: i64,
    /// Minutes before the same token can fire again (1..=1440).
    pub cooldown_min: i64,
    /// Score jump that breaks the cooldown early (0..=100).
    pub score_jump_break: i64,
    #[serde(default)]
    pub min_mc_usd: Option<f64>,
    #[serde(default)]
    pub max_mc_usd: Option<f64>,
    pub delivery_mode: DeliveryMode,
    #[serde(default)]
    pub webhook_url: Option<String>,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// Response of
/// [`Kol::coordination_alerts_list`](crate::api::kol::Kol::coordination_alerts_list).
#[derive(Debug, Clone, Deserialize)]
pub struct CoordinationAlertListResponse {
    pub chain: String,
    pub rules: Vec<RhcCoordinationAlertRule>,
}

/// Body for
/// [`Kol::coordination_alerts_create`](crate::api::kol::Kol::coordination_alerts_create).
///
/// Every field is optional — the server default is noted per field. The five
/// counters must be whole numbers, and `min_mc_usd` must be `<= max_mc_usd` when
/// both are set. Unknown keys are **rejected with a 400**, not ignored.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CoordinationAlertCreateParams {
    /// 1..=64 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// 2..=50, default 3.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_kols: Option<u32>,
    /// 1..=60, default 15.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_minutes: Option<u32>,
    /// 0..=100, default 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_score: Option<u32>,
    /// 1..=1440, default 30.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cooldown_min: Option<u32>,
    /// 0..=100, default 20.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_jump_break: Option<u32>,
    /// 0..=1e12. `Some(None)` sends an explicit `null` (no lower band).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<Option<f64>>,
    /// 0..=1e12. `Some(None)` sends an explicit `null` (no upper band).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mc_usd: Option<Option<f64>>,
    /// Default [`Websocket`](DeliveryMode::Websocket).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_mode: Option<DeliveryMode>,
    /// HTTPS only. Required unless `delivery_mode` is
    /// [`Websocket`](DeliveryMode::Websocket).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Which scorer components are real on Robinhood Chain.
///
/// Scores are comparable to the Solana coordination scorer, but `earliness` is
/// defaulted (RHC has no early-entry equivalent) while `quality` is a real KOL
/// win-rate. Every fired signal records the same breakdown in its `score_inputs`.
#[derive(Debug, Clone, Deserialize)]
pub struct CoordinationAlertScoring {
    pub score_version: String,
    pub quality: String,
    pub earliness: String,
    pub note: String,
}

/// Response of
/// [`Kol::coordination_alerts_create`](crate::api::kol::Kol::coordination_alerts_create).
#[derive(Debug, Clone, Deserialize)]
pub struct CoordinationAlertCreateResponse {
    pub chain: String,
    pub rule: RhcCoordinationAlertRule,
    /// Shown **once** — `None` when no `webhook_url` was supplied.
    #[serde(default)]
    pub webhook_secret: Option<String>,
    pub scoring: CoordinationAlertScoring,
    /// Either the "save the secret" note, or the name of the WebSocket channel
    /// to subscribe to (`rhc:kol:coordination`).
    pub note: String,
}

/// Response of
/// [`Kol::coordination_alerts_get`](crate::api::kol::Kol::coordination_alerts_get)
/// and
/// [`Kol::coordination_alerts_update`](crate::api::kol::Kol::coordination_alerts_update).
#[derive(Debug, Clone, Deserialize)]
pub struct CoordinationAlertGetResponse {
    pub chain: String,
    pub rule: RhcCoordinationAlertRule,
}

/// Body for
/// [`Kol::coordination_alerts_update`](crate::api::kol::Kol::coordination_alerts_update).
///
/// Omitted fields are left untouched. `name`, `min_mc_usd`, `max_mc_usd` and
/// `webhook_url` are nullable on the wire: `None` omits the key, `Some(None)`
/// sends an explicit `null`, `Some(Some(v))` sets it.
///
/// ⚠️ The `min_mc_usd <= max_mc_usd` check only runs when **both** bounds are in
/// the same PATCH body; a one-sided PATCH that inverts the band is refused by
/// the database instead. Send both together.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CoordinationAlertUpdateParams {
    /// `Some(None)` clears the label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Option<String>>,
    /// 2..=50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_kols: Option<u32>,
    /// 1..=60.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_minutes: Option<u32>,
    /// 0..=100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_score: Option<u32>,
    /// 1..=1440.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cooldown_min: Option<u32>,
    /// 0..=100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_jump_break: Option<u32>,
    /// `Some(None)` clears the lower market-cap band.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<Option<f64>>,
    /// `Some(None)` clears the upper market-cap band.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_mc_usd: Option<Option<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_mode: Option<DeliveryMode>,
    /// `Some(None)` clears the webhook URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

// ─── Rule engine: KOL first-touch subscriptions ──────────────────────────────

/// Auto-classified trading style of the first-touching KOL.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FirstTouchStrategy {
    Scalper,
    DayTrader,
    Swing,
    Inactive,
    Unscored,
}

impl FirstTouchStrategy {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Scalper => "scalper",
            Self::DayTrader => "day_trader",
            Self::Swing => "swing",
            Self::Inactive => "inactive",
            Self::Unscored => "unscored",
        }
    }
}

/// Push filters on a first-touch subscription.
///
/// ⚠️ Deliberately **not** the Solana filter set: Robinhood Chain has no scout
/// score, so `min_scout_tier` / `min_n_touches` are absent rather than silently
/// matching nothing — [`min_kol_winrate`](Self::min_kol_winrate) and
/// [`strategy`](Self::strategy) are the quality gates. Unknown filter keys are
/// **rejected with a 400**, not ignored, and `min_mc_usd` must be
/// `<= max_mc_usd` when both are set.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FirstTouchFilters {
    /// Only this KOL's first touches (`0x`, 40 hex) — lowercased on write.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kol: Option<String>,
    /// Minimum first-buy size in ETH (0..=100000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_first_buy_eth: Option<f64>,
    /// 0..=1. Win-rate on CLOSED positions — a KOL who has never sold is
    /// dropped, not counted as a loser.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_kol_winrate: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strategy: Option<FirstTouchStrategy>,
    /// 0..=1e12.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_mc_usd: Option<f64>,
    /// 0..=1e12.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_mc_usd: Option<f64>,
}

/// One Robinhood Chain first-touch subscription.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcFirstTouchSubscription {
    /// UUID.
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    /// Never null — an unfiltered subscription carries an empty filter set.
    #[serde(default)]
    pub filters: FirstTouchFilters,
    pub delivery_mode: DeliveryMode,
    #[serde(default)]
    pub webhook_url: Option<String>,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// Response of
/// [`Kol::first_touch_subscriptions_list`](crate::api::kol::Kol::first_touch_subscriptions_list).
#[derive(Debug, Clone, Deserialize)]
pub struct FirstTouchSubscriptionListResponse {
    pub chain: String,
    pub subscriptions: Vec<RhcFirstTouchSubscription>,
}

/// Body for
/// [`Kol::first_touch_subscriptions_create`](crate::api::kol::Kol::first_touch_subscriptions_create).
#[derive(Debug, Clone, Default, Serialize)]
pub struct FirstTouchSubscriptionCreateParams {
    /// 1..=64 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Default `{}` — every first touch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<FirstTouchFilters>,
    /// Default [`Websocket`](DeliveryMode::Websocket).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_mode: Option<DeliveryMode>,
    /// HTTPS only. Required unless `delivery_mode` is
    /// [`Websocket`](DeliveryMode::Websocket).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
}

/// Response of
/// [`Kol::first_touch_subscriptions_create`](crate::api::kol::Kol::first_touch_subscriptions_create).
#[derive(Debug, Clone, Deserialize)]
pub struct FirstTouchSubscriptionCreateResponse {
    pub chain: String,
    pub subscription: RhcFirstTouchSubscription,
    /// Shown **once** — `None` when no `webhook_url` was supplied.
    #[serde(default)]
    pub webhook_secret: Option<String>,
    /// Either the "save the secret" note, or the name of the WebSocket channel
    /// to subscribe to (`rhc:kol:first_touches`).
    pub note: String,
}

/// Response of
/// [`Kol::first_touch_subscriptions_get`](crate::api::kol::Kol::first_touch_subscriptions_get)
/// and
/// [`Kol::first_touch_subscriptions_update`](crate::api::kol::Kol::first_touch_subscriptions_update).
#[derive(Debug, Clone, Deserialize)]
pub struct FirstTouchSubscriptionGetResponse {
    pub chain: String,
    pub subscription: RhcFirstTouchSubscription,
}

/// Body for
/// [`Kol::first_touch_subscriptions_update`](crate::api::kol::Kol::first_touch_subscriptions_update).
///
/// `filters` is a whole-object **replace**, not a merge — merging would make
/// "remove this filter" inexpressible. It cannot be set to `null`; send
/// `Some(FirstTouchFilters::default())` to clear every filter.
///
/// `name` and `webhook_url` are nullable on the wire: `None` omits the key,
/// `Some(None)` sends an explicit `null`, `Some(Some(v))` sets it.
#[derive(Debug, Clone, Default, Serialize)]
pub struct FirstTouchSubscriptionUpdateParams {
    /// `Some(None)` clears the label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Option<String>>,
    /// Whole-object replace.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<FirstTouchFilters>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery_mode: Option<DeliveryMode>,
    /// `Some(None)` clears the webhook URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

// ── Wallet intelligence ──────────────────────────────────────────────────────
//
// Every figure here is denominated in **ETH**. Cost basis is FIFO over a rolling
// 90-day window, so "open" means FIFO-unmatched buys INSIDE that window — a
// position opened before it reads as a sell with no matching buy. That is what
// `cost_basis_observable_from` and `partial` disclose.

/// 90-day trade statistics for one wallet.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletStats {
    pub first_seen: Option<String>,
    pub last_seen: Option<String>,
    pub total_trades: u64,
    /// Denominator for every PnL figure below.
    pub analyzed_trades: u64,
    /// Pre-2026-07-18 rows with a NULL `trader_eoa` — unattributable by design.
    pub unattributed_trades: u64,
    pub unsized_trades: u64,
    pub buys: u64,
    pub sells: u64,
    pub bought_eth: f64,
    pub sold_eth: f64,
    pub realized_pnl_eth: f64,
    pub unrealized_pnl_eth: f64,
    pub total_pnl_eth: f64,
    pub held_value_eth: f64,
    pub unique_tokens: u64,
    pub open_positions: u64,
    pub window_days: u32,
    /// Hit the per-wallet trade cap — figures cover part of the window only.
    pub partial: bool,
}

/// Reputation flags, resolved independently of the PnL snapshot.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletFlags {
    pub is_kol: bool,
    pub kol_name: Option<String>,
    pub is_deployer: bool,
    pub deployer_tier: Option<String>,
    pub deployer_tokens: Option<u64>,
    pub deployer_runner_rate: Option<f64>,
    pub is_alpha_tracked: bool,
    pub alpha_win_rate: Option<f64>,
    pub alpha_net_eth: Option<f64>,
    pub alpha_tokens_traded: Option<u64>,
    pub likely_bot: Option<bool>,
    pub is_dumper: bool,
    #[serde(default)]
    pub dump_cluster: serde_json::Value,
    pub early_buyer_tokens: u64,
}

/// Convenience aggregates computed from [`WalletStats`].
#[derive(Debug, Clone, Deserialize)]
pub struct WalletDerived {
    pub win_rate: Option<f64>,
    pub wins: u64,
    pub losses: u64,
    pub avg_trade_size_eth: Option<f64>,
    pub is_active: bool,
}

/// Response for [`Wallet::profile`](crate::api::wallet::Wallet::profile).
#[derive(Debug, Clone, Deserialize)]
pub struct WalletProfileResponse {
    pub chain: String,
    pub address: String,
    pub stats: WalletStats,
    pub flags: WalletFlags,
    #[serde(default)]
    pub top_tokens: Vec<serde_json::Value>,
    #[serde(default)]
    pub recent_trades: Vec<serde_json::Value>,
    pub derived: WalletDerived,
    /// Server 2026-10-02 — on-chain verification of every FIFO-open position
    /// (`balanceOf` from our own node). `top_tokens[].holding_status` carries
    /// the per-token status (`null` when the token is FIFO-closed);
    /// `top_tokens[].still_holding` keeps its FIFO meaning. `None` when the
    /// snapshot was unavailable or on older servers.
    #[serde(default)]
    pub holdings: Option<HoldingsSummary>,
    /// Snapshot timed out — `flags` still resolve.
    #[serde(default)]
    pub stats_unavailable: bool,
    /// The profile/pnl/positions trio shares one snapshot cache.
    #[serde(default)]
    pub cache_hit: bool,
}

/// Proven-holdings view over every FIFO-open position (server 2026-10-02):
/// `balanceOf` + `decimals` from our own Robinhood Chain node. FIFO-open is a
/// trading position, not a balance — only `verified_value_eth` counts proven
/// balances.
#[derive(Debug, Clone, Deserialize)]
pub struct HoldingsSummary {
    /// `"rhc_node_multicall3"`.
    pub balance_source: String,
    pub checked_at: String,
    /// `false` when at least one position is `BALANCE_UNVERIFIED` (it adds no value).
    pub complete: bool,
    pub fifo_open_positions: u64,
    pub held: u64,
    pub partially_reduced: u64,
    pub transferred_or_disposed: u64,
    pub external_inflow: u64,
    pub unverified: u64,
    /// Proven balances x current price; unverified and unpriced add nothing.
    pub verified_value_eth: f64,
    /// Verified positions with a non-zero balance but no current price.
    pub unpriced_held: u64,
    /// Cost basis of the FIFO-known portion still in the wallet.
    pub cost_basis_held_eth: f64,
    /// Unrealized PnL on the known-cost, still-held portion only.
    pub unrealized_known_eth: f64,
    /// Cost basis of FIFO lots no longer in the wallet — outcome unknown.
    pub cost_basis_not_held_eth: f64,
}

/// One FIFO-unmatched buy position, marked to the current price.
///
/// On the positions endpoint (server 2026-10-02) each row also carries its on-chain
/// check — the `holding_*` / balance fields below, all `None` on older
/// servers and on the PnL endpoint open book.
#[derive(Debug, Clone, Deserialize)]
pub struct OpenPosition {
    pub token_address: String,
    pub token_symbol: Option<String>,
    pub token_name: Option<String>,
    pub launchpad: Option<String>,
    pub is_graduated: Option<bool>,
    pub token_amount: f64,
    pub cost_basis_eth: f64,
    pub avg_entry_price_eth: f64,
    pub current_price_eth: Option<f64>,
    pub current_value_eth: Option<f64>,
    pub unrealized_eth: Option<f64>,
    pub unrealized_pct: Option<f64>,
    pub current_mc_usd: Option<f64>,
    pub liquidity_usd: Option<f64>,
    /// `v4_virtual_ceiling` = bonding-curve ceiling, NOT withdrawable TVL —
    /// never size an exit against it. `measured` = real pool reserves.
    pub liquidity_basis: String,
    pub buys_in_position: u64,
    pub realized_so_far_eth: f64,
    pub first_buy_at: Option<String>,
    pub last_buy_at: Option<String>,
    /// Same as `token_amount`: DEX buys not matched by a DEX sell.
    #[serde(default)]
    pub fifo_unmatched_amount: Option<f64>,
    /// `balanceOf(wallet) / 10^decimals` from our node. `None` = not proven.
    #[serde(default)]
    pub current_onchain_balance: Option<f64>,
    /// `"HELD"` (within 0.5 % of FIFO) | `"PARTIALLY_REDUCED"` |
    /// `"TRANSFERRED_OR_DISPOSED"` (balance 0) | `"EXTERNAL_INFLOW"` (balance >
    /// FIFO; the excess has no cost basis) | `"BALANCE_UNVERIFIED"` (read
    /// failed — no value, never assumed held).
    #[serde(default)]
    pub holding_status: Option<String>,
    /// `"rpc_unavailable"` | `"call_failed"` | `"decimals_failed"` |
    /// `"over_cap"` | `"decimals_mismatch"` | `"decimals_unknown"`.
    #[serde(default)]
    pub holding_unverified_reason: Option<String>,
    /// min(balance, FIFO): the held part whose cost basis is known.
    #[serde(default)]
    pub held_known_amount: Option<f64>,
    #[serde(default)]
    pub external_inflow_amount: Option<f64>,
    /// `current_onchain_balance` x current price; 0 when transferred out.
    #[serde(default)]
    pub current_holding_value_eth: Option<f64>,
    #[serde(default)]
    pub cost_basis_held_eth: Option<f64>,
    #[serde(default)]
    pub unrealized_known_eth: Option<f64>,
    /// Cost basis of the FIFO portion no longer in the wallet — outcome unknown.
    #[serde(default)]
    pub cost_basis_not_held_eth: Option<f64>,
}

/// One fully-closed FIFO position.
#[derive(Debug, Clone, Deserialize)]
pub struct ClosedPosition {
    pub token_address: String,
    pub token_symbol: Option<String>,
    pub buy_count: u64,
    pub sell_count: u64,
    pub bought_eth: f64,
    pub sold_eth: f64,
    pub pnl_eth: f64,
    pub roi_pct: Option<f64>,
    pub hold_minutes: Option<i64>,
    /// `win` | `loss` | `breakeven`.
    pub result: String,
    pub first_trade: Option<String>,
    pub last_trade: Option<String>,
}

/// One day on the realized-PnL curve.
#[derive(Debug, Clone, Deserialize)]
pub struct PnlCurvePoint {
    pub date: String,
    pub day_pnl: f64,
    pub cumulative_pnl: f64,
    pub trades: u64,
}

/// Headline PnL aggregates.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletPnlSummary {
    pub realized_eth: f64,
    pub unrealized_eth: f64,
    pub total_pnl_eth: f64,
    pub total_bought_eth: f64,
    pub total_sold_eth: f64,
    pub wins: u64,
    pub losses: u64,
    pub win_rate: Option<f64>,
    pub profit_factor: Option<f64>,
    pub avg_hold_minutes: Option<i64>,
    pub median_hold_minutes: Option<i64>,
    pub max_drawdown_eth: f64,
    pub open_positions_count: u64,
    pub closed_positions_count: u64,
    pub total_tokens_traded: u64,
    #[serde(default)]
    pub best_realized: serde_json::Value,
    #[serde(default)]
    pub worst_realized: serde_json::Value,
}

/// Disclosure block — read this before quoting any PnL total.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletPnlNotes {
    /// Always `ETH`.
    pub denomination: String,
    /// Buys before this date are invisible to cost basis.
    pub cost_basis_observable_from: String,
    pub data_through: Option<String>,
    pub trades_seen: u64,
    pub trades_analyzed: u64,
    pub trades_unattributed: u64,
    pub trades_unsized: u64,
    pub partial: bool,
    #[serde(default)]
    pub partial_reason: String,
}

/// Response for [`Wallet::pnl`](crate::api::wallet::Wallet::pnl).
#[derive(Debug, Clone, Deserialize)]
pub struct WalletPnlResponse {
    pub chain: String,
    pub address: String,
    pub window_days: u32,
    pub summary: WalletPnlSummary,
    #[serde(default)]
    pub pnl_curve: Vec<PnlCurvePoint>,
    #[serde(default)]
    pub closed_positions: Vec<ClosedPosition>,
    #[serde(default)]
    pub open_positions: Vec<OpenPosition>,
    pub notes: WalletPnlNotes,
    #[serde(default)]
    pub cache_hit: bool,
    /// `complete` | `incomplete`.
    #[serde(default)]
    pub completeness: Option<String>,
    /// Empty when complete: `proceeds_unattributed` | `unknown_consideration` |
    /// `missing_cost_basis` | `time_budget` | `scope_recent`. `None` = older server.
    #[serde(default)]
    pub incomplete_reasons: Option<Vec<String>>,
    /// `recent_trades` with `scope=recent` only.
    #[serde(default)]
    pub scope: Option<String>,
    /// `scope=recent` only: trades this PnL was computed from (at most `trade_cap`).
    #[serde(default)]
    pub trades_used: Option<i64>,
    /// `scope=recent` only.
    #[serde(default)]
    pub trade_cap: Option<i64>,
    /// `scope=recent` only: span of the trades read.
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
    /// `scope=recent` only: `true` when no older trade exists in the window.
    #[serde(default)]
    pub covers_full_window: Option<bool>,
    /// `scope=recent` only: `trade_cap` | `time_budget`; `None` when not truncated.
    #[serde(default)]
    pub truncated_by: Option<String>,
    /// Data contract (`rhc-wallet-pnl.v1`). Absent on older servers.
    #[serde(default)]
    pub data_contract: Option<RhcDataContract>,
}

/// `scope` for [`Wallet::pnl_with`](crate::api::wallet::Wallet::pnl_with).
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WalletPnlScope {
    /// The full 90-day window (server default).
    Full,
    /// Only the most recent trades (server 2026-11-22; see `trade_cap`).
    Recent,
}

/// Query parameters for [`Wallet::pnl_with`](crate::api::wallet::Wallet::pnl_with).
#[derive(Debug, Clone, Default, Serialize)]
pub struct WalletPnlParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<WalletPnlScope>,
}

/// Totals across the open book.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletPositionsSummary {
    pub open_positions: u64,
    pub total_cost_basis_eth: f64,
    pub total_current_value_eth: f64,
    pub total_unrealized_eth: f64,
    /// Excluded from the value and unrealized totals.
    pub unpriced_positions: u64,
    /// Server 2026-10-02 — on-chain verification of the positions. The FIFO
    /// totals above are trading figures; the proven value is
    /// `holdings.verified_value_eth`. `None` on older servers.
    #[serde(default)]
    pub holdings: Option<HoldingsSummary>,
}

/// Response for [`Wallet::positions`](crate::api::wallet::Wallet::positions).
#[derive(Debug, Clone, Deserialize)]
pub struct WalletPositionsResponse {
    pub chain: String,
    pub address: String,
    pub window_days: u32,
    pub summary: WalletPositionsSummary,
    #[serde(default)]
    pub positions: Vec<OpenPosition>,
    #[serde(default)]
    pub notes: serde_json::Value,
}

/// Query parameters for [`Wallet::trades`](crate::api::wallet::Wallet::trades).
#[derive(Debug, Clone, Default, Serialize)]
pub struct WalletTradesParams {
    /// 1..=200, default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Opaque keyset cursor — the previous response's `next_before`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// ISO-8601 with offset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<TradeAction>,
    /// Restrict to one token address (0x, 40 hex).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

/// One swap on a wallet's tape.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletTrade {
    pub token_address: Option<String>,
    pub token_symbol: Option<String>,
    pub token_name: Option<String>,
    pub launchpad: Option<String>,
    pub action: Option<TradeAction>,
    pub eth_amount: Option<f64>,
    pub token_amount: Option<f64>,
    pub price_native: Option<f64>,
    pub price_usd: Option<f64>,
    pub mc_usd_at_trade: Option<f64>,
    pub dex: Option<String>,
    pub pool: Option<String>,
    pub router: Option<String>,
    pub method_selector: Option<String>,
    pub tx_hash: String,
    pub log_index: i64,
    pub block_number: u64,
    pub block_time: String,
}

/// Response for [`Wallet::trades`](crate::api::wallet::Wallet::trades).
#[derive(Debug, Clone, Deserialize)]
pub struct WalletTradesResponse {
    pub chain: String,
    pub address: String,
    #[serde(default)]
    pub trades: Vec<WalletTrade>,
    pub count: u64,
    pub has_more: bool,
    /// Opaque cursor for the next page — `None` when the tape is exhausted.
    pub next_before: Option<String>,
}

// ── Wallet tracker (watchlist) ───────────────────────────────────────────────
//
// Quotas are PER CHAIN: PRO 50 / ULTRA 100 / BUSINESS 500 RHC wallets,
// independent of the Solana watchlist. Addresses are lowercased on write so they
// match `rhc_trades.trader_eoa`.

/// One wallet on your watchlist.
#[derive(Debug, Clone, Deserialize)]
pub struct TrackedWallet {
    pub wallet_address: String,
    pub label: Option<String>,
    pub added_at: String,
}

/// Response for [`Wallet::watchlist`](crate::api::wallet::Wallet::watchlist).
#[derive(Debug, Clone, Deserialize)]
pub struct WalletTrackerListResponse {
    pub chain: String,
    #[serde(default)]
    pub wallets: Vec<TrackedWallet>,
    pub count: u64,
    /// Per-tier cap for this chain.
    pub limit: u64,
    pub remaining: u64,
}

/// Body for [`Wallet::track`](crate::api::wallet::Wallet::track).
#[derive(Debug, Clone, Serialize)]
pub struct WalletTrackerAddParams {
    pub wallet_address: String,
    /// 1–64 chars. Omit to leave unlabelled — `null` is rejected on add.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// Response carrying a single tracked wallet.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletTrackerWalletResponse {
    pub chain: String,
    pub wallet: TrackedWallet,
}

/// Response for [`Wallet::untrack`](crate::api::wallet::Wallet::untrack).
#[derive(Debug, Clone, Deserialize)]
pub struct WalletTrackerRemovedResponse {
    pub chain: String,
    /// The lowercased address that was removed.
    pub removed: String,
}

/// Query parameters for the merged tracked-wallet tape.
#[derive(Debug, Clone, Default, Serialize)]
pub struct WalletTrackerTradesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// Must already be on the watchlist.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<TradeAction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

/// One swap on the merged tracked-wallet tape, tagged with its watchlist label.
#[derive(Debug, Clone, Deserialize)]
pub struct TrackedWalletTrade {
    #[serde(flatten)]
    pub trade: WalletTrade,
    /// Which tracked wallet made the trade.
    pub trader_eoa: Option<String>,
    /// Your watchlist label for that wallet.
    pub label: Option<String>,
}

/// Response for [`Wallet::tracked_trades`](crate::api::wallet::Wallet::tracked_trades).
#[derive(Debug, Clone, Deserialize)]
pub struct WalletTrackerTradesResponse {
    pub chain: String,
    #[serde(default)]
    pub trades: Vec<TrackedWalletTrade>,
    pub count: u64,
    pub has_more: bool,
    pub next_before: Option<String>,
}

/// Query parameters for the tracked-wallet rollup.
#[derive(Debug, Clone, Default, Serialize)]
pub struct WalletTrackerSummaryParams {
    /// Lookback window, default `7d`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wallet: Option<String>,
}

/// Per-wallet activity over the chosen period.
#[derive(Debug, Clone, Deserialize)]
pub struct TrackedWalletStats {
    pub trades: u64,
    pub buys: u64,
    pub sells: u64,
    pub buy_eth: f64,
    pub sell_eth: f64,
    pub net_eth: f64,
    pub tokens_traded: u64,
    pub last_trade_at: Option<String>,
}

/// One row of the tracked-wallet rollup.
#[derive(Debug, Clone, Deserialize)]
pub struct TrackedWalletSummary {
    pub wallet_address: String,
    pub label: Option<String>,
    pub added_at: String,
    pub stats: TrackedWalletStats,
}

/// Response for [`Wallet::tracked_summary`](crate::api::wallet::Wallet::tracked_summary).
#[derive(Debug, Clone, Deserialize)]
pub struct WalletTrackerSummaryResponse {
    pub chain: String,
    pub period: String,
    pub interval: String,
    /// Rollup timed out — per-wallet stats are zeroed, not absent.
    #[serde(default)]
    pub stats_unavailable: bool,
    #[serde(default)]
    pub wallets: Vec<TrackedWalletSummary>,
}

// ─── Tokens: locks & vesting ─────────────────────────────────────────────────
//
// `GET /rhc/tokens/locks`, `GET /rhc/tokens/{address}/locks`,
// `GET /rhc/tokens/unlocks` (all PRO+). Amounts are raw base units as decimal
// STRINGS (`*_raw`); the `ui` / `usd` / `pct` companions are `None` when
// decimals or price are unknown. Withdrawals are NOT tracked on Robinhood Chain
// (create-only tape), so `withdrawn_*` is always `None`. Family / kind / status
// strings are kept as `String` so a newly catalogued locker family never breaks
// deserialization.

/// Query parameters for [`Tokens::locks_feed`](crate::api::tokens::Tokens::locks_feed).
#[derive(Debug, Clone, Default, Serialize)]
pub struct TokenLocksParams {
    /// 1..=100, default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// ISO instant — only locks created after it (poll with `pagination.next_since`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// LEGACY strict bound — only locks created before it. Prefer `cursor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// Opaque strict (created_at, id) cursor — `pagination.next_cursor`. Not combinable with `before`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Token address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// Depositor / creator wallet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender: Option<String>,
    /// Beneficiary wallet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipient: Option<String>,
    /// Locker contract address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locker: Option<String>,
    /// Locker family filter. Catalogued families (OpenAPI enum, 2026-12-04):
    /// `pinklock`, `teamfinance`, `teamfinance-nft`, `uncx-v2-lp`, `uncx-v3-lp`, `uncx-vesting`, `vesting-fork`, `goplus`, `titan`, `titan-position`, `titan-vesting`, `hoodlock`, `hoodlock-vesting`, `sablier`, `stonkbrokers-vesting`
    /// (StonkBrokers Safety Deposit Box vesting). Kept a `String` so a newly
    /// catalogued family needs no crate release.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// `lock` | `vesting`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// `token` (default, excludes LP locks) | `lp` | `all`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// `active` | `completed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Post-filter on the deposited amount in USD.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_usd: Option<f64>,
    /// Post-filter on the deposited amount as % of supply.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_pct_of_supply: Option<f64>,
}

/// Query parameters for [`Tokens::locks`](crate::api::tokens::Tokens::locks).
#[derive(Debug, Clone, Default, Serialize)]
pub struct TokenLockSummaryParams {
    /// `active` | `completed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// `token` | `lp` | `all` (default `all`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// 1..=500, default 200 (the summary always covers every row).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// Query parameters for [`Tokens::unlocks`](crate::api::tokens::Tokens::unlocks).
#[derive(Debug, Clone, Default, Serialize)]
pub struct TokenUnlocksParams {
    /// `1h` | `6h` | `24h` | `3d` | `7d` (default) | `14d` | `30d` | `90d`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub within: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// `lock` | `vesting`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// On the next-event amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_usd: Option<f64>,
    /// On the next-event amount.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_pct_of_supply: Option<f64>,
    /// `soonest` (default) | `largest_usd` | `largest_pct`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<String>,
    /// 1..=200, default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// The next unlock event of a lock.
#[derive(Debug, Clone, Deserialize)]
pub struct LockNextUnlock {
    pub at: String,
    /// `cliff` | `final` | `tranche`.
    pub kind: String,
    pub amount_raw: String,
    #[serde(default)]
    pub amount: Option<f64>,
    #[serde(default)]
    pub amount_usd: Option<f64>,
    /// Only on the per-token summary's `next_unlock`.
    #[serde(default)]
    pub lock_id: Option<String>,
}

/// Who runs the lock contract. Identity is decided by the locker CONTRACT
/// ADDRESS, never by the family: `verified` = a known provider deployment,
/// `compatible` = matching ABI but operator not identified (`id` / URLs are
/// `None`), `unverified` = unknown shape.
#[derive(Debug, Clone, Deserialize)]
pub struct LockProvider {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    /// `verified` | `compatible` | `unverified`.
    pub identity: String,
    #[serde(default)]
    pub compatible_with: Option<String>,
    #[serde(default)]
    pub website_url: Option<String>,
    #[serde(default)]
    pub lock_url: Option<String>,
}

/// Blockscout links for the locker contract and the creation tx.
#[derive(Debug, Clone, Deserialize)]
pub struct LockExplorer {
    #[serde(default)]
    pub locker_url: Option<String>,
    #[serde(default)]
    pub creation_tx_url: Option<String>,
}

/// LP position details — only on `subject = "lp"` rows.
#[derive(Debug, Clone, Deserialize)]
pub struct LockLp {
    /// `v2_pair` | `v3_position` | `v4_position`.
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub pool: Option<String>,
    #[serde(default)]
    pub token0: Option<String>,
    #[serde(default)]
    pub token1: Option<String>,
    #[serde(default)]
    pub token_id: Option<String>,
}

/// One scheduled release of a tranche-based lock.
#[derive(Debug, Clone, Deserialize)]
pub struct LockScheduleEntry {
    pub release_at: String,
    pub amount_raw: String,
    #[serde(default)]
    pub amount: Option<f64>,
}

/// Token facts embedded on a lock-feed row.
#[derive(Debug, Clone, Deserialize)]
pub struct LockTokenFacts {
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub decimals: Option<u32>,
    #[serde(default)]
    pub price_usd: Option<f64>,
    #[serde(default)]
    pub market_cap_usd: Option<f64>,
    #[serde(default)]
    pub liquidity_usd: Option<f64>,
    /// Per-token summary only.
    #[serde(default)]
    pub supply: Option<f64>,
    /// Per-token summary only.
    #[serde(default)]
    pub facts_resolved: Option<bool>,
}

/// One lock / vesting contract.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenLock {
    /// `<tx_hash>:<log_index>` — the row identity.
    pub lock_id: String,
    pub locker: String,
    #[serde(default)]
    pub locker_name: Option<String>,
    #[serde(default)]
    pub provider: Option<LockProvider>,
    #[serde(default)]
    pub explorer: Option<LockExplorer>,
    /// Locker family id, e.g. `pinklock`, `sablier`, `stonkbrokers-vesting`
    /// (see [`TokenLocksParams::family`] for the catalogued list).
    pub family: String,
    #[serde(default)]
    pub family_name: Option<String>,
    #[serde(default)]
    pub locker_lock_id: Option<String>,
    /// `lock` | `vesting`.
    pub kind: String,
    /// `token` | `lp`.
    pub subject: String,
    /// `active` | `completed`.
    pub status: String,
    pub token_address: String,
    #[serde(default)]
    pub lp: Option<LockLp>,
    /// Depositor / creator — the dev-lock comparison key.
    pub sender: String,
    #[serde(default)]
    pub recipient: Option<String>,
    #[serde(default)]
    pub tx_sender: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub amount_raw: Option<String>,
    #[serde(default)]
    pub amount: Option<f64>,
    #[serde(default)]
    pub amount_usd: Option<f64>,
    #[serde(default)]
    pub price_usd: Option<f64>,
    /// % of CURRENT supply; `None` when unknown, above 100.5, or on LP rows.
    #[serde(default)]
    pub amount_pct_of_supply: Option<f64>,
    /// `token` | `lp_token` | `liquidity` | `None` (NFT position).
    #[serde(default)]
    pub amount_unit: Option<String>,
    #[serde(default)]
    pub locked_raw: Option<String>,
    #[serde(default)]
    pub locked: Option<f64>,
    #[serde(default)]
    pub locked_usd: Option<f64>,
    #[serde(default)]
    pub locked_pct_of_supply: Option<f64>,
    #[serde(default)]
    pub unlocked_raw: Option<String>,
    #[serde(default)]
    pub unlocked: Option<f64>,
    /// Always `None` — withdrawals are not tracked on Robinhood Chain.
    #[serde(default)]
    pub withdrawn_raw: Option<String>,
    /// Always `None` — withdrawals are not tracked on Robinhood Chain.
    #[serde(default)]
    pub withdrawn: Option<f64>,
    #[serde(default)]
    pub start_at: Option<String>,
    #[serde(default)]
    pub cliff_at: Option<String>,
    #[serde(default)]
    pub end_at: Option<String>,
    #[serde(default)]
    pub seconds_until_end: Option<i64>,
    #[serde(default)]
    pub seconds_until_next_unlock: Option<i64>,
    #[serde(default)]
    pub cliff_amount_raw: Option<String>,
    #[serde(default)]
    pub cliff_amount: Option<f64>,
    #[serde(default)]
    pub continuous: bool,
    #[serde(default)]
    pub perpetual: bool,
    #[serde(default)]
    pub schedule: Option<Vec<LockScheduleEntry>>,
    #[serde(default)]
    pub next_unlock: Option<LockNextUnlock>,
    #[serde(default)]
    pub cancelable: Option<bool>,
    #[serde(default)]
    pub cancelable_by_sender: Option<bool>,
    #[serde(default)]
    pub transferable: Option<bool>,
    pub created_at: String,
    #[serde(default)]
    pub created_at_estimated: bool,
    pub block_number: u64,
    #[serde(default)]
    pub block_time: Option<String>,
    pub tx_hash: String,
    pub log_index: u64,
    #[serde(default)]
    pub layout_verified: bool,
    #[serde(default)]
    pub token: Option<LockTokenFacts>,
}

/// Coverage disclosure carried by every lock response.
#[derive(Debug, Clone, Deserialize)]
pub struct LockCoverage {
    #[serde(default)]
    pub families: Vec<String>,
    /// Always `false` on Robinhood Chain.
    #[serde(default)]
    pub withdrawals_tracked: bool,
    /// Always `false` on Robinhood Chain.
    #[serde(default)]
    pub cancels_tracked: bool,
    #[serde(default)]
    pub lp_locks: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// Post-filter scan disclosure — `scan_truncated` means more matches MAY exist past `next_cursor`.
#[derive(Debug, Clone, Deserialize)]
pub struct FeedScan {
    pub post_filtered: bool,
    pub scanned: u64,
    pub scan_truncated: bool,
    pub scan_budget: u64,
}

/// Pagination block of [`TokenLocksResponse`].
#[derive(Debug, Clone, Deserialize)]
pub struct TokenLocksPagination {
    pub limit: u32,
    pub count: u32,
    pub has_more: bool,
    #[serde(default)]
    pub next_cursor: Option<String>,
    #[serde(default)]
    pub next_since: Option<String>,
    #[serde(default)]
    pub next_before: Option<String>,
    #[serde(default)]
    pub scan: Option<FeedScan>,
}

/// Response of [`Tokens::locks_feed`](crate::api::tokens::Tokens::locks_feed).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenLocksResponse {
    pub chain: String,
    #[serde(default)]
    pub locks: Vec<TokenLock>,
    pub pagination: TokenLocksPagination,
    /// Pointer to the `rhc:token_locks` WS channel.
    #[serde(default)]
    pub stream: Option<serde_json::Value>,
    #[serde(default)]
    pub coverage: Option<LockCoverage>,
    #[serde(default)]
    pub meta: Option<serde_json::Value>,
}

/// Per-token aggregate of [`TokenLockSummaryResponse`].
#[derive(Debug, Clone, Deserialize)]
pub struct TokenLockSummary {
    pub lock_count: u64,
    pub complete: bool,
    pub rows_considered: u64,
    pub token_lock_count: u64,
    pub lp_lock_count: u64,
    pub lp_lock_active_count: u64,
    pub active_count: u64,
    #[serde(default)]
    pub by_family: HashMap<String, u64>,
    #[serde(default)]
    pub by_kind: HashMap<String, u64>,
    pub distinct_lockers: u64,
    pub distinct_locker_contracts: u64,
    pub locked_raw: String,
    #[serde(default)]
    pub locked: Option<f64>,
    #[serde(default)]
    pub locked_usd: Option<f64>,
    #[serde(default)]
    pub locked_pct_of_supply: Option<f64>,
    pub deposited_raw: String,
    #[serde(default)]
    pub deposited: Option<f64>,
    #[serde(default)]
    pub deposited_usd: Option<f64>,
    pub unlocking_7d_raw: String,
    #[serde(default)]
    pub unlocking_7d: Option<f64>,
    #[serde(default)]
    pub unlocking_7d_usd: Option<f64>,
    #[serde(default)]
    pub unlocking_7d_pct_of_supply: Option<f64>,
    pub unlocking_30d_raw: String,
    #[serde(default)]
    pub unlocking_30d: Option<f64>,
    #[serde(default)]
    pub unlocking_30d_usd: Option<f64>,
    #[serde(default)]
    pub unlocking_30d_pct_of_supply: Option<f64>,
    #[serde(default)]
    pub next_unlock: Option<LockNextUnlock>,
    pub active_cancelable_by_sender: u64,
}

/// Response of [`Tokens::locks`](crate::api::tokens::Tokens::locks).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenLockSummaryResponse {
    pub chain: String,
    pub token_address: String,
    pub token: LockTokenFacts,
    pub summary: TokenLockSummary,
    #[serde(default)]
    pub locks: Vec<TokenLock>,
    #[serde(default)]
    pub coverage: Option<LockCoverage>,
    #[serde(default)]
    pub meta: Option<serde_json::Value>,
}

/// The lock behind an unlock event.
#[derive(Debug, Clone, Deserialize)]
pub struct UnlockLock {
    pub lock_id: String,
    pub locker: String,
    #[serde(default)]
    pub locker_name: Option<String>,
    pub family: String,
    pub kind: String,
    #[serde(default)]
    pub name: Option<String>,
    pub sender: String,
    #[serde(default)]
    pub recipient: Option<String>,
    pub amount_raw: String,
    #[serde(default)]
    pub amount: Option<f64>,
    #[serde(default)]
    pub amount_usd: Option<f64>,
    pub locked_raw: String,
    #[serde(default)]
    pub locked: Option<f64>,
    #[serde(default)]
    pub locked_usd: Option<f64>,
    #[serde(default)]
    pub cliff_at: Option<String>,
    #[serde(default)]
    pub end_at: Option<String>,
    #[serde(default)]
    pub cancelable_by_sender: Option<bool>,
    pub tx_hash: String,
}

/// One upcoming unlock event.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenUnlock {
    pub unlock_at: String,
    pub in_seconds: i64,
    /// `cliff` | `final` | `tranche`.
    pub event: String,
    pub amount_raw: String,
    #[serde(default)]
    pub amount: Option<f64>,
    #[serde(default)]
    pub amount_usd: Option<f64>,
    #[serde(default)]
    pub amount_pct_of_supply: Option<f64>,
    pub window_amount_raw: String,
    #[serde(default)]
    pub window_amount: Option<f64>,
    #[serde(default)]
    pub window_amount_usd: Option<f64>,
    #[serde(default)]
    pub window_amount_pct_of_supply: Option<f64>,
    pub token_address: String,
    #[serde(default)]
    pub token: Option<LockTokenFacts>,
    pub lock: UnlockLock,
}

/// The `[from, to]` window of [`TokenUnlocksResponse`].
#[derive(Debug, Clone, Deserialize)]
pub struct UnlocksWindow {
    pub within: String,
    pub from: String,
    pub to: String,
}

/// Pagination block of [`TokenUnlocksResponse`].
#[derive(Debug, Clone, Deserialize)]
pub struct TokenUnlocksPagination {
    pub limit: u32,
    pub count: u32,
    pub total_in_window: u64,
    pub has_more: bool,
    pub candidates_capped: bool,
}

/// Response of [`Tokens::unlocks`](crate::api::tokens::Tokens::unlocks).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenUnlocksResponse {
    pub chain: String,
    pub window: UnlocksWindow,
    #[serde(default)]
    pub unlocks: Vec<TokenUnlock>,
    pub pagination: TokenUnlocksPagination,
    #[serde(default)]
    pub coverage: Option<LockCoverage>,
    #[serde(default)]
    pub meta: Option<serde_json::Value>,
}

// ─── Tokens: early buyers ────────────────────────────────────────────────────

/// Query parameters for [`Tokens::early_buyers`](crate::api::tokens::Tokens::early_buyers).
#[derive(Debug, Clone, Default, Serialize)]
pub struct EarlyBuyersParams {
    /// 1..=20, default 20.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// ULTRA+: verify every buyer's balance at one pinned block on our node
    /// (all verified or 503, never a partial panel).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verify_current_balances: Option<bool>,
    /// PRO+: add `is_kol` and `scout_score` (as of each buyer's own first buy).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_scout_scores: Option<bool>,
}

/// One ranked early buyer.
#[derive(Debug, Clone, Deserialize)]
pub struct EarlyBuyer {
    pub rank: u32,
    pub wallet: String,
    #[serde(default)]
    pub first_buy_at: Option<String>,
    #[serde(default)]
    pub first_buy_block: Option<u64>,
    /// `None` when there is no holding data for the wallet.
    #[serde(default)]
    pub still_holding: Option<bool>,
    /// Raw token balance (decimal string) from the Transfer-log fold.
    #[serde(default)]
    pub balance: Option<String>,
    /// `verified_nonzero` | `verified_zero` | `unverified`.
    #[serde(default)]
    pub holding_status: Option<String>,
    /// Why `holding_status` is what it is (e.g. `indexed_nonzero_balance`,
    /// `pinned_chain_zero_balance`, `holder_read_failed`).
    #[serde(default)]
    pub holding_reason: Option<String>,
    /// `open` | `closed` | `unknown`.
    pub position: String,
    #[serde(default)]
    pub bought_eth: Option<f64>,
    #[serde(default)]
    pub sold_eth: Option<f64>,
    /// `sold_eth − bought_eth`; a profit only when `position == "closed"`.
    #[serde(default)]
    pub realized_eth: Option<f64>,
    #[serde(default)]
    pub trades: Option<u64>,
    #[serde(default)]
    pub avg_entry_mc_usd: Option<f64>,
    /// Only with `include_scout_scores=true`: `false` = not a known KOL
    /// address; `None` = unknown (scout read failed).
    #[serde(default)]
    pub is_kol: Option<bool>,
    /// Only with `include_scout_scores=true`: this KOL's scout score as of its
    /// own `first_buy_at` (no hindsight). `None` for non-KOLs or when unknown.
    #[serde(default)]
    pub scout_score: Option<RhcScoutScore>,
}

/// A KOL's scout score at one moment (`as_of`).
#[derive(Debug, Clone, Deserialize)]
pub struct RhcScoutScore {
    #[serde(default)]
    pub as_of: Option<String>,
    /// First touches in `[as_of − 30 d, as_of − 4 h]`.
    #[serde(default)]
    pub first_touches_30d: Option<i64>,
    #[serde(default)]
    pub avg_followers_4h: Option<f64>,
    /// % of first touches that drew ≥ 3 other KOLs within 4 h.
    #[serde(default)]
    pub swarm_3plus_pct: Option<f64>,
    /// % of first touches that drew ≥ 5 other KOLs within 4 h.
    #[serde(default)]
    pub swarm_5plus_pct: Option<f64>,
    /// `S` | `A` | `B` | `C`; `None` below 30 first touches.
    #[serde(default)]
    pub scout_tier: Option<String>,
}

/// `onchain_balance_verification` on an early-buyers response: present only
/// after ALL `verify_current_balances` checks passed at one pinned block.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcOnchainBalanceVerification {
    /// `rhc_node_pinned_balanceOf`.
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub block_number: Option<u64>,
    #[serde(default)]
    pub block_hash: Option<String>,
    #[serde(default)]
    pub checked_at: Option<String>,
    #[serde(default)]
    pub verified_wallets: Option<u32>,
    #[serde(default)]
    pub complete: Option<bool>,
}

/// Aggregate over the ranked cohort.
#[derive(Debug, Clone, Deserialize)]
pub struct EarlyBuyersSummary {
    pub ranked: u32,
    pub with_holding_data: u32,
    pub still_holding: u32,
    pub exited: u32,
    pub closed_positions: u32,
    #[serde(default)]
    pub realized_eth_closed_only: Option<f64>,
}

/// Response of [`Tokens::early_buyers`](crate::api::tokens::Tokens::early_buyers).
/// An unranked token returns an empty list with `summary: None` and a `note`
/// (ranks come from a daily sweep — not an assertion that there were no buyers).
#[derive(Debug, Clone, Deserialize)]
pub struct EarlyBuyersResponse {
    pub chain: String,
    pub token_address: String,
    #[serde(default)]
    pub early_buyers: Vec<EarlyBuyer>,
    pub count: u32,
    #[serde(default)]
    pub computed_at: Option<String>,
    /// `still_holding` is exact only when this is `Some(true)`.
    #[serde(default)]
    pub holdings_verified: Option<bool>,
    /// Block of the latest supply reconciliation (no atomic snapshot guarantee
    /// for holder rows).
    #[serde(default)]
    pub holder_recon_block: Option<u64>,
    #[serde(default)]
    pub holder_recon_checked_at: Option<String>,
    /// Only with `verify_current_balances=true`, after every check passed.
    #[serde(default)]
    pub onchain_balance_verification: Option<RhcOnchainBalanceVerification>,
    /// Only with `include_scout_scores=true`: `ok` | `unavailable` | `timeout` | `error`.
    #[serde(default)]
    pub scout_scores_status: Option<String>,
    /// Only with `include_scout_scores=true`: the scout score method.
    #[serde(default)]
    pub scout_scores_note: Option<String>,
    #[serde(default)]
    pub summary: Option<EarlyBuyersSummary>,
    #[serde(default)]
    pub source: Option<serde_json::Value>,
    #[serde(default)]
    pub note: Option<String>,
}

// ─── Typed bodies for the token endpoints that return `serde_json::Value` ───
//
// `Tokens::top_traders`, `flow`, `risk` and `holders` return the raw JSON
// (changing the return type would break callers). Deserialize into these
// structs with `serde_json::from_value::<T>(value)` for typed access.

/// One row of `GET /rhc/tokens/{address}/top-traders`.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTopTrader {
    /// Trader address (lowercase 0x).
    pub trader_eoa: String,
    #[serde(default)]
    pub buy_eth: Option<f64>,
    #[serde(default)]
    pub sell_eth: Option<f64>,
    /// sell_eth − buy_eth. Realized only.
    #[serde(default)]
    pub net_eth: Option<f64>,
    #[serde(default)]
    pub trades: Option<i64>,
    #[serde(default)]
    pub last_trade_at: Option<String>,
    /// Mean market cap at time of trade (USD).
    #[serde(default)]
    pub avg_trade_mc: Option<f64>,
    /// Wallet-level historical win-rate [0,1].
    #[serde(default)]
    pub win_rate: Option<f64>,
    #[serde(default)]
    pub likely_bot: Option<bool>,
    #[serde(default)]
    pub is_known_kol: Option<bool>,
    #[serde(default)]
    pub kol_name: Option<String>,
    /// Trader's net across ALL tokens, for context.
    #[serde(default)]
    pub wallet_net_eth: Option<f64>,
    #[serde(default)]
    pub wallet_tokens: Option<i64>,
    /// Dump-cluster cohort count; > 0 means recycled dumper.
    #[serde(default)]
    pub dump_cohorts: Option<i64>,
    /// 1–20 when this trader was an early buyer.
    #[serde(default)]
    pub early_buyer_rank: Option<i64>,
    /// FIFO realized PnL on this token (same method as `/rhc/wallet/{address}/pnl`).
    /// `None` when the response's `fifo_status` is not `ok`.
    #[serde(default)]
    pub fifo: Option<RhcTopTraderFifo>,
    /// Applies only to `fifo.realized_pnl_eth`: `complete` | `partial` |
    /// `unavailable` (no FIFO row). Not a grade of the cashflow ranking.
    #[serde(default)]
    pub pnl_coverage: Option<String>,
    /// Evidence class of the FIFO cost basis: `verified` | `inferred` | `unknown`.
    #[serde(default)]
    pub cost_basis_evidence: Option<String>,
    /// Always `unknown` here: this route never reads balances.
    #[serde(default)]
    pub holding_evidence: Option<String>,
}

/// Per-trader `fifo` block on `GET /rhc/tokens/{address}/top-traders`.
/// Open lots are not valued: `fifo_open_tokens` is NOT a verified balance.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTopTraderFifo {
    pub realized_pnl_eth: f64,
    /// realized / matched cost basis; `None` when nothing was matched.
    #[serde(default)]
    pub roi: Option<f64>,
    #[serde(default)]
    pub cost_basis_matched_eth: Option<f64>,
    #[serde(default)]
    pub bought_eth: Option<f64>,
    #[serde(default)]
    pub sold_eth: Option<f64>,
    /// Tokens sold without an earlier observed buy; excluded from realized PnL.
    #[serde(default)]
    pub unmatched_sell_tokens: Option<f64>,
    /// True when `unmatched_sell_tokens` is 0.
    #[serde(default)]
    pub cost_basis_complete: Option<bool>,
    #[serde(default)]
    pub fifo_open_tokens: Option<f64>,
    #[serde(default)]
    pub open_cost_basis_eth: Option<f64>,
    #[serde(default)]
    pub sized_trades: Option<i64>,
    #[serde(default)]
    pub unpriced_trades: Option<i64>,
    #[serde(default)]
    pub unsized_trades: Option<i64>,
}

/// Body of `GET /rhc/tokens/{address}/top-traders`.
#[derive(Debug, Clone, Deserialize)]
pub struct TopTradersResponse {
    pub chain: String,
    pub token_address: String,
    pub traders: Vec<RhcTopTrader>,
    pub count: i64,
    pub limit: i64,
    pub offset: i64,
    pub has_more: bool,
    /// States the net_eth semantics explicitly.
    #[serde(default)]
    pub metric: Option<String>,
    /// Method of the per-trader `fifo` block (`fifo`).
    #[serde(default)]
    pub cost_method: Option<String>,
    /// Ordering basis: `net_eth_flow` (observed cashflow, not FIFO PnL).
    #[serde(default)]
    pub ranking_metric: Option<String>,
    /// `ok` | `unavailable` | `timeout` | `error`, plus with the async outcome
    /// `pending` (queued, see `fifo_job`) and `failed`. `pending` / `failed`
    /// never carry FIFO rows (`None`, never zero). The ranking never depends on it.
    #[serde(default)]
    pub fifo_status: Option<String>,
    /// Async outcome only: `live` | `async_job` (a stored result computed at `fifo_as_of`).
    #[serde(default)]
    pub fifo_source: Option<String>,
    /// Async outcome only: when the FIFO numbers were computed (at most 10 minutes old for `async_job`).
    #[serde(default)]
    pub fifo_as_of: Option<String>,
    /// Async outcome only: the queued computation for this token + wallet page.
    #[serde(default)]
    pub fifo_job: Option<RhcTopTradersFifoJob>,
    /// Only on an opted-in request: `applied` | `capacity_refused` | `not_applied`.
    #[serde(default)]
    pub async_status: Option<String>,
    /// Only with `async_status: "capacity_refused"`: `queue_busy` | `queue_slow` |
    /// `worker_stale` | `queue_unobservable` | `queue_full`.
    #[serde(default)]
    pub async_capacity_reason: Option<String>,
    #[serde(default)]
    pub fifo_note: Option<String>,
    /// Interim attribution disclosure (pre-2026-07-18 history not reflected).
    #[serde(default)]
    pub attribution: Option<RhcAttributionNote>,
    /// Data-contract evidence for this answer (`rhc-top-traders.v1`).
    #[serde(default)]
    pub data_contract: Option<RhcTopTradersDataContract>,
}

/// `data_contract.ranking` on top traders.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTopTradersRankingContract {
    /// `net_eth_flow`.
    #[serde(default)]
    pub method: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub source_cursor: Option<String>,
    #[serde(default)]
    pub source_cursor_evidence: Option<String>,
    #[serde(default)]
    pub evidence: Option<String>,
}

/// `data_contract.fifo` on top traders.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTopTradersFifoContract {
    #[serde(default)]
    pub method: Option<String>,
    /// Changes only when the FIFO semantics change.
    #[serde(default)]
    pub method_version: Option<i64>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub window: Option<String>,
    /// Same value as the top-level `fifo_status`.
    #[serde(default)]
    pub status: Option<String>,
}

/// `data_contract.coverage` on top traders.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTopTradersCoverageContract {
    #[serde(default)]
    pub attributed_only: Option<bool>,
    #[serde(default)]
    pub attribution_complete_from: Option<String>,
}

/// `data_contract.holdings` on top traders.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTopTradersHoldingsContract {
    /// `unknown`.
    #[serde(default)]
    pub evidence: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// `data_contract` on [`TopTradersResponse`]: assembly time (not source
/// freshness), ranking-source freshness, FIFO method and holdings evidence.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTopTradersDataContract {
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub assembled_at: Option<String>,
    #[serde(default)]
    pub source_as_of: Option<String>,
    #[serde(default)]
    pub source_as_of_evidence: Option<String>,
    #[serde(default)]
    pub ranking: Option<RhcTopTradersRankingContract>,
    #[serde(default)]
    pub fifo: Option<RhcTopTradersFifoContract>,
    #[serde(default)]
    pub coverage: Option<RhcTopTradersCoverageContract>,
    #[serde(default)]
    pub holdings: Option<RhcTopTradersHoldingsContract>,
}

/// `fifo_job` on a top-traders answer.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTopTradersFifoJob {
    /// Pass to [`Tokens::fifo_job`](crate::api::tokens::Tokens::fifo_job). Format `rfj1_` + 32 hex.
    pub job_key: String,
    /// `pending` | `ready` | `failed`.
    pub status: String,
    #[serde(default)]
    pub requested_at: Option<String>,
    #[serde(default)]
    pub completed_at: Option<String>,
    /// A ready or failed result is discarded after this.
    #[serde(default)]
    pub expires_at: Option<String>,
    /// Set while pending.
    #[serde(default)]
    pub retry_after_seconds: Option<u64>,
}

/// One row of a ready [`FifoJobResponse`].
#[derive(Debug, Clone, Deserialize)]
pub struct FifoJobTrader {
    pub trader_eoa: String,
    pub fifo: RhcTopTraderFifo,
}

/// Body of `GET /rhc/fifo-jobs/{job_key}`
/// ([`Tokens::fifo_job`](crate::api::tokens::Tokens::fifo_job)). Only `status`
/// `ready` (`complete: true`) carries rows; `pending` (HTTP 202), `failed`,
/// `expired` and `unknown` have `traders` empty and `count` 0, never zeros.
#[derive(Debug, Clone, Deserialize)]
pub struct FifoJobResponse {
    pub chain: String,
    pub job_key: String,
    /// `pending` | `ready` | `failed` | `expired` | `unknown`.
    pub status: String,
    /// True only for `ready`.
    pub complete: bool,
    #[serde(default)]
    pub requested_at: Option<String>,
    #[serde(default)]
    pub completed_at: Option<String>,
    #[serde(default)]
    pub expires_at: Option<String>,
    /// Set only while `pending`.
    #[serde(default)]
    pub retry_after_seconds: Option<u64>,
    /// When the FIFO numbers were computed (`ready` only).
    #[serde(default)]
    pub fifo_as_of: Option<String>,
    #[serde(default)]
    pub fifo_method_version: Option<i64>,
    #[serde(default)]
    pub traders: Vec<FifoJobTrader>,
    #[serde(default)]
    pub count: i64,
    #[serde(default)]
    pub fifo_note: Option<String>,
}

/// One cohort of `GET /rhc/tokens/{address}/flow`.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcFlowCohort {
    /// kol | bot | dump_cluster | early_buyer | unprofiled | smart_money | retail.
    pub cohort: String,
    pub traders: i64,
    pub trades: i64,
    pub buy_eth: f64,
    pub sell_eth: f64,
    /// sell − buy. POSITIVE = the cohort DISTRIBUTED.
    pub net_eth: f64,
}

/// Sum across cohorts; always equals the parts.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcFlowTotals {
    pub traders: i64,
    pub trades: i64,
    pub buy_eth: f64,
    pub sell_eth: f64,
    pub net_eth: f64,
}

/// Body of `GET /rhc/tokens/{address}/flow`.
#[derive(Debug, Clone, Deserialize)]
pub struct FlowResponse {
    pub chain: String,
    pub token_address: String,
    pub window: String,
    /// Empty when the token had no trades in the window.
    pub cohorts: Vec<RhcFlowCohort>,
    #[serde(default)]
    pub totals: Option<RhcFlowTotals>,
    #[serde(default)]
    pub sign_convention: Option<String>,
    /// Interim attribution disclosure (pre-2026-07-18 history not reflected).
    #[serde(default)]
    pub attribution: Option<RhcAttributionNote>,
}

/// `capabilities` block of `GET /rhc/tokens/{address}/risk`.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenRiskCapabilities {
    #[serde(default)]
    pub can_mint: bool,
    #[serde(default)]
    pub can_pause: bool,
    #[serde(default)]
    pub has_access_control: bool,
    #[serde(default)]
    pub selectors_found: Vec<String>,
}

/// Whether every risk input was actually read. A failed read is an UNKNOWN
/// input, never a silent all-clear.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenRiskAssessment {
    /// `complete` | `incomplete`.
    pub status: String,
    #[serde(default)]
    pub unknown_inputs: Vec<String>,
}

/// Body of `GET /rhc/tokens/{address}/risk`. Absent capability flags are the
/// norm on this chain and are not a safety guarantee.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenRiskResponse {
    pub chain: String,
    pub token_address: String,
    #[serde(default)]
    pub checked_at: Option<String>,
    /// Runtime bytecode length in bytes.
    #[serde(default)]
    pub code_size: Option<i64>,
    #[serde(default)]
    pub is_contract: Option<bool>,
    /// `{ kind, implementation, admin, upgradeable }`.
    #[serde(default)]
    pub proxy: Option<serde_json::Value>,
    /// `{ model: none|renounced|eoa|contract, address }`.
    #[serde(default)]
    pub owner: Option<serde_json::Value>,
    #[serde(default)]
    pub capabilities: Option<TokenRiskCapabilities>,
    /// `{ primary_pool, dex, lp_custody, lp_burned_pct, last_removed_at }`.
    #[serde(default)]
    pub liquidity: Option<serde_json::Value>,
    /// `{ sellable: yes|no|unknown, reason }`.
    #[serde(default)]
    pub sellability: Option<serde_json::Value>,
    #[serde(default)]
    pub flags: Vec<String>,
    /// 0–100, conservative. Absence of evidence is not evidence of safety.
    #[serde(default)]
    pub score: Option<i64>,
    #[serde(default)]
    pub assessment: Option<TokenRiskAssessment>,
    #[serde(default)]
    pub coverage: Option<serde_json::Value>,
    /// Present only when the server flag RHC_TAX_SIM is on (not enabled yet).
    /// Same as `taxes.buy_tax_bps`; `None` = absent or not measured, never 0 by default.
    #[serde(default)]
    pub buy_tax_bps: Option<i64>,
    /// Present only when RHC_TAX_SIM is on. 10000 = a sell delivers nothing to the pair.
    #[serde(default)]
    pub sell_tax_bps: Option<i64>,
    /// Present only when RHC_TAX_SIM is on: buy and sell tax measured on the
    /// token's own venue at one pinned block.
    #[serde(default)]
    pub taxes: Option<RhcTokenTaxes>,
}

/// `declared` on [`RhcTaxSide`]: the on-chain declared rate (today only Flap tokens).
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTaxDeclared {
    pub tax_bps: i64,
    pub contract: String,
    #[serde(default)]
    pub helper: Option<String>,
    pub block: i64,
}

/// `conflict` on [`RhcTaxSide`]: simulation and declaration disagree by more than 50 bps.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTaxConflict {
    pub simulated_tax_bps: i64,
    pub declared_tax_bps: i64,
}

/// `route_fee_source` on [`RhcTaxSide`].
#[derive(Debug, Clone, Deserialize)]
pub struct RhcRouteFeeSource {
    /// `uniswap_v4_hook` | `launchpad_fee`.
    pub kind: String,
    pub address: String,
}

/// One side (buy or sell) of [`RhcTokenTaxes`]. Every key is always present.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTaxSide {
    /// `measured` | `declared` | `unknown` | `not_assessed`.
    pub status: String,
    #[serde(default)]
    pub tax_bps: Option<i64>,
    /// `simulated` | `declared_onchain`.
    #[serde(default)]
    pub basis: Option<String>,
    #[serde(default)]
    pub declared: Option<RhcTaxDeclared>,
    #[serde(default)]
    pub conflict: Option<RhcTaxConflict>,
    /// Raw uint256 strings.
    #[serde(default)]
    pub amount_in_raw: Option<String>,
    #[serde(default)]
    pub amount_received_raw: Option<String>,
    #[serde(default)]
    pub estimated_weth_raw: Option<String>,
    /// Fee the ROUTE took (a uniswap-v4 hook or a launchpad curve), outside the token's own tax.
    #[serde(default)]
    pub route_fee_bps: Option<i64>,
    #[serde(default)]
    pub route_fee_source: Option<RhcRouteFeeSource>,
    #[serde(default)]
    pub reason: Option<String>,
    /// `synthetic_fresh_wallet` when measured from a swap by a fresh synthetic wallet (server 2026-11-26).
    #[serde(default)]
    pub wallet_scope: Option<String>,
}

/// `taxes` on [`TokenRiskResponse`].
#[derive(Debug, Clone, Deserialize)]
pub struct RhcTokenTaxes {
    /// `measured` | `declared` | `unknown` | `not_assessed`.
    pub status: String,
    #[serde(default)]
    pub buy_tax_bps: Option<i64>,
    #[serde(default)]
    pub sell_tax_bps: Option<i64>,
    #[serde(default)]
    pub venue: Option<String>,
    #[serde(default)]
    pub pool: Option<String>,
    #[serde(default)]
    pub block: Option<i64>,
    /// `eth_simulateV1_router_swap` | `onchain_declaration`.
    pub method: String,
    pub buy: RhcTaxSide,
    pub sell: RhcTaxSide,
    #[serde(default)]
    pub reason: Option<String>,
}

/// One holder of `GET /rhc/tokens/{address}/holders`.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcHolder {
    pub holder: String,
    /// Raw uint256 as a decimal STRING — never parse into a float.
    pub balance: String,
    /// balance / non-burned supply (liquidity pools INCLUDED), [0,1]; `None` on
    /// burn rows. Not the concentration basis: use `share_of_circulating`.
    #[serde(default)]
    pub share: Option<f64>,
    /// balance / total folded supply (pools and burns included), [0,1].
    #[serde(default)]
    pub share_of_supply: Option<f64>,
    /// balance / circulating supply (pools and burns excluded), [0,1]: the
    /// concentration basis. `None` on pool and burn rows, or when unknown.
    #[serde(default)]
    pub share_of_circulating: Option<f64>,
    #[serde(default)]
    pub last_block: Option<i64>,
    #[serde(default)]
    pub is_pool: bool,
    #[serde(default)]
    pub is_burn: bool,
    #[serde(default)]
    pub is_deployer: bool,
    /// Only with `include_wallet_flags=true`; `None` for pools/burns, invalid
    /// addresses or unavailable sources.
    #[serde(default)]
    pub wallet_flags: Option<RhcWalletFlags>,
}

/// Per-holder `wallet_flags`. A `false`/`None` whose `label_coverage` entry says
/// `evaluated: false` means insufficient evidence, NOT a verified negative.
/// RHC has no sniper or wallet-level bundler classifier: those are always `None`.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcWalletFlags {
    #[serde(default)]
    pub is_sniper: Option<bool>,
    #[serde(default)]
    pub is_bundler: Option<bool>,
    #[serde(default)]
    pub is_kol: Option<bool>,
    #[serde(default)]
    pub is_alpha_tracked: Option<bool>,
    #[serde(default)]
    pub likely_bot: Option<bool>,
    #[serde(default)]
    pub is_dumper: Option<bool>,
    #[serde(default)]
    pub dump_cluster_as_of: Option<String>,
    /// Per label: `{evaluated, reason}`.
    #[serde(default)]
    pub label_coverage: Option<serde_json::Value>,
}

/// Top-level `wallet_flags_meta` on a holders response.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcWalletFlagsMeta {
    /// `available` | `partial` | `unavailable`.
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub rule_version: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// Body of `GET /rhc/tokens/{address}/holders`. Check `verified` before relying on the numbers.
#[derive(Debug, Clone, Deserialize)]
pub struct HoldersResponse {
    pub history_coverage: Option<RhcHolderHistoryCoverage>,
    pub chain: String,
    pub token_address: String,
    /// True only when reconstructed supply matches on-chain totalSupply().
    pub verified: bool,
    #[serde(default)]
    pub unverified_reason: Option<String>,
    /// Plain-language denominator of each per-holder ratio and the burn addresses.
    #[serde(default)]
    pub share_basis: Option<serde_json::Value>,
    pub holders: Vec<RhcHolder>,
    /// Only with `include_wallet_flags=true`.
    #[serde(default)]
    pub wallet_flags_meta: Option<RhcWalletFlagsMeta>,
    pub count: i64,
    pub has_more: bool,
    /// Keyset cursor for the next page (`after=`); `None` on the last page.
    #[serde(default)]
    pub next_after: Option<String>,
    /// Concentration stats; `circulating` is a uint256 string.
    #[serde(default)]
    pub concentration: Option<serde_json::Value>,
    /// Entered / exited holders per window.
    #[serde(default)]
    pub holder_growth: Option<HolderGrowth>,
    /// recon_supply vs chain_supply (uint256 strings) at recon_block.
    #[serde(default)]
    pub reconciliation: Option<serde_json::Value>,
    #[serde(default)]
    pub source: Option<serde_json::Value>,
    /// Data contract (`rhc-holders.v1`). Absent on older servers.
    #[serde(default)]
    pub data_contract: Option<RhcDataContract>,
}

// ─── Wallet funding evidence (GET /rhc/wallet/{address}/funding) ─────────────

/// Query parameters for [`Wallet::funding`](crate::api::wallet::Wallet::funding).
#[derive(Debug, Clone, Default, Serialize)]
pub struct WalletFundingParams {
    /// Shared funders per page, 1..=20, default 10.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// 0..=100, default 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u32>,
}

/// Aggregated transfers of one asset from a funder. Raw amounts are exact
/// integer strings (uint256-safe).
#[derive(Debug, Clone, Deserialize)]
pub struct RhcFundingTransfer {
    /// `native` (ETH) or the ERC-20 contract address.
    pub asset: String,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub decimals: Option<i64>,
    /// Exact integer in raw units — a string, never a float.
    pub amount_raw: String,
    /// Exact decimal string when decimals are known.
    #[serde(default)]
    pub amount: Option<String>,
    pub transfer_count: i64,
    /// Chain block time when resolved, otherwise the collector's observation time.
    pub first_seen: String,
    pub last_seen: String,
    #[serde(default)]
    pub transactions: Vec<RhcFundingTx>,
}

/// One supporting transaction of a funding transfer.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcFundingTx {
    pub tx: String,
    pub explorer_url: String,
}

/// Known label for a funder address.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcFunderLabel {
    pub label: String,
    pub category: String,
    pub verified: bool,
}

/// Another tracked wallet that received money from the same funder.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcFundingConnectedWallet {
    pub address: String,
    pub explorer_url: String,
    /// Tracked-set membership (KOL EVM wallet, elite/good deployer, …).
    #[serde(default)]
    pub tracked_as: Vec<String>,
    #[serde(default)]
    pub transfers: Vec<RhcFundingTransfer>,
}

/// A funder shared between this wallet and other tracked wallets.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcSharedFunder {
    pub funder: String,
    pub funder_explorer_url: String,
    #[serde(default)]
    pub funder_label: Option<RhcFunderLabel>,
    /// Known exchange/service: a common funding source, not a connection signal.
    pub service_funder: bool,
    #[serde(default)]
    pub to_this_wallet: Vec<RhcFundingTransfer>,
    #[serde(default)]
    pub connected_wallets: Vec<RhcFundingConnectedWallet>,
}

/// Pagination over `shared_funders`.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcFundingPagination {
    pub limit: i64,
    pub offset: i64,
    pub total: i64,
    pub has_more: bool,
}

/// Response of [`Wallet::funding`](crate::api::wallet::Wallet::funding).
///
/// `status`: ok | partial_coverage | not_tracked | collection_disabled |
/// collection_stale | not_started. An empty `shared_funders` with `ok` means
/// no shared funder was OBSERVED within coverage — never that the wallets are
/// independent.
#[derive(Debug, Clone, Deserialize)]
pub struct WalletFundingResponse {
    pub wallet_coverage: Option<RhcWalletFundingCoverage>,
    pub chain: String,
    /// CAIP-2 id, e.g. `eip155:4663`.
    pub chain_id: String,
    /// `ETH`.
    pub native_asset: String,
    pub address: String,
    pub status: String,
    pub summary: String,
    #[serde(default)]
    pub shared_funders: Vec<RhcSharedFunder>,
    pub pagination: RhcFundingPagination,
    /// Collector state (collection_enabled, mode, heartbeat_at,
    /// collector_current, monitoring_started_at, last_committed_position as a
    /// string, tracked_intervals, known_gaps, …). Raw JSON: the server
    /// documents it as an open object.
    #[serde(default)]
    pub coverage: serde_json::Value,
    pub disclaimer: String,
    /// Additive "where was this wallet funded from?" block; absent when it
    /// could not be computed. `relationships` counts inside it are ULTRA+
    /// only and absent for PRO. Raw JSON: coverage-dependent keys appear only
    /// when the server may claim them.
    #[serde(default)]
    pub direct_funding: Option<serde_json::Value>,
}

/// Holder reconciliation alone does not establish history continuity.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcHolderHistoryCoverage {
    pub state: String,
    pub history: String,
    pub reason: Option<String>,
    pub fold_from_block: Option<u64>,
    pub compared_at_block: Option<u64>,
    pub verified_at_block: Option<u64>,
}

/// Per-address visibility; not_tracked is not evidence of no funding.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcWalletFundingCoverage {
    pub state: String,
    pub currently_tracked: bool,
    pub ever_tracked: bool,
    pub address_kind: Option<String>,
    pub limitations: Vec<String>,
}

// ─── Current balances (shared by the include_balances opt-ins) ──────────────

/// One wallet's current `balanceOf(token)`, read from our own Robinhood Chain
/// node. `status == "unverified"` (with a `reason`) never means zero, and the
/// balance is never reconstructed from trades.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcBalanceNow {
    /// `verified` | `unverified`.
    pub status: String,
    /// uint256 as a decimal string.
    #[serde(default)]
    pub balance_raw: Option<String>,
    #[serde(default)]
    pub decimals: Option<u32>,
    /// `balance_raw / 10^decimals`, exact decimal string.
    #[serde(default)]
    pub balance: Option<String>,
    #[serde(default)]
    pub holding: Option<bool>,
    /// `rpc_unavailable` | `call_failed` | `decimals_failed` | `over_cap` | `not_read`.
    #[serde(default)]
    pub reason: Option<String>,
}

/// `{wallet, balance_now}` row of a balance-read cohort.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcWalletBalanceNow {
    pub wallet: String,
    #[serde(default)]
    pub balance_now: Option<RhcBalanceNow>,
}

/// `held_now`: a cohort's CURRENT holdings from `balanceOf` (one Multicall3
/// batch on our node). Totals are `None` unless `complete` (every wallet read);
/// never a partial sum.
#[derive(Debug, Clone, Deserialize)]
pub struct RhcHeldNow {
    /// `rhc_node_balanceOf_latest`.
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub checked_at: Option<String>,
    #[serde(default)]
    pub wallets: Option<i64>,
    #[serde(default)]
    pub verified_wallets: Option<i64>,
    #[serde(default)]
    pub holding_wallets: Option<i64>,
    /// True only when every cohort wallet was read.
    #[serde(default)]
    pub complete: Option<bool>,
    /// Why the totals are `None`, e.g. `clusters_truncated` (bundle-share: the
    /// cluster list hit `clusters_limit`; balances are not read) or
    /// `cluster_wallets_truncated`.
    #[serde(default)]
    pub incomplete_reason: Option<String>,
    /// Exact uint256 sum (decimal string); `None` unless complete.
    #[serde(default)]
    pub tokens_held_raw: Option<String>,
    /// `tokens_held_raw / 10^decimals`, exact decimal string; `None` unless complete.
    #[serde(default)]
    pub tokens_held: Option<String>,
    /// RATIO in [0, 1] of `total_supply_raw`; `None` unless complete and supply known.
    #[serde(default)]
    pub held_pct_of_supply: Option<f64>,
    /// `total_supply_raw` or `None`.
    #[serde(default)]
    pub supply_basis: Option<String>,
}

// ─── Tokens: bundle-share / bundle clusters ──────────────────────────────────

/// Window for the bundle-cluster endpoints.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum BundleWindow {
    #[serde(rename = "1h")]
    H1,
    #[serde(rename = "6h")]
    H6,
    #[serde(rename = "24h")]
    H24,
}

/// Query parameters for [`Tokens::bundle_share`](crate::api::tokens::Tokens::bundle_share).
#[derive(Debug, Clone, Default, Serialize)]
pub struct BundleShareParams {
    /// Which later clusters to include (the launch bundle is always included). Default `24h`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<BundleWindow>,
    /// 3..=20, default 3.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_wallets: Option<u32>,
}

/// Wallet accounting on a bundle-share response.
#[derive(Debug, Clone, Deserialize)]
pub struct BundleShareWallets {
    #[serde(default)]
    pub total: Option<i64>,
    #[serde(default)]
    pub launch_cohort_wallets: Option<i64>,
    #[serde(default)]
    pub cluster_wallets: Option<i64>,
    #[serde(default)]
    pub overlap: Option<i64>,
    #[serde(default)]
    pub clusters_counted: Option<i64>,
    #[serde(default)]
    pub verified: Option<i64>,
    #[serde(default)]
    pub holding: Option<i64>,
    #[serde(default)]
    pub max: Option<i64>,
}

/// Response of [`Tokens::bundle_share`](crate::api::tokens::Tokens::bundle_share).
#[derive(Debug, Clone, Deserialize)]
pub struct BundleShareResponse {
    pub chain: String,
    pub token_address: String,
    #[serde(default)]
    pub window: Option<String>,
    #[serde(default)]
    pub min_wallets: Option<u32>,
    /// RATIO in [0, 1]: share of supply held now by every bundle wallet. `None`
    /// unless every wallet was read (see `held_now.incomplete_reason`).
    #[serde(default)]
    pub bundled_pct_of_supply_now: Option<f64>,
    /// `launch_and_clusters` | `launch_cohort_only`.
    #[serde(default)]
    pub scope: Option<String>,
    /// `ok` | `unavailable` | `timeout` | `error`.
    #[serde(default)]
    pub clusters_status: Option<String>,
    /// True only when every coordinated buy cluster in the window was read:
    /// `clusters_status` ok AND fewer than `clusters_limit` clusters came back.
    /// When false (`held_now.incomplete_reason` `clusters_truncated`, or `scope`
    /// `launch_cohort_only`), `bundled_pct_of_supply_now` is `None` (server 2026-10-15).
    #[serde(default)]
    pub clusters_complete: Option<bool>,
    /// Most clusters read per request (200). A response with this many clusters
    /// is treated as possibly truncated.
    #[serde(default)]
    pub clusters_limit: Option<u32>,
    /// What `bundled_pct_of_supply_now` measures: `same_block_heuristic` on
    /// Robinhood Chain (server 2026-11-11).
    #[serde(default)]
    pub bundled_pct_basis: Option<String>,
    /// The strict (proven lower bound) measure. Always `None` on Robinhood
    /// Chain (`strict_bundle.status` `not_supported`); never 0 for unknown.
    #[serde(default)]
    pub strict_bundle_pct_of_supply_now: Option<f64>,
    /// How the strict measure was computed (`definition`, `basis`, `status`,
    /// `incomplete_reason`, ...). Raw JSON: on Robinhood Chain it reports
    /// `not_supported`.
    #[serde(default)]
    pub strict_bundle: Option<serde_json::Value>,
    #[serde(default)]
    pub wallets: Option<BundleShareWallets>,
    #[serde(default)]
    pub held_now: Option<RhcHeldNow>,
    #[serde(default)]
    pub as_of: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// Query parameters for [`Tokens::bundles`](crate::api::tokens::Tokens::bundles).
#[derive(Debug, Clone, Default, Serialize)]
pub struct BundleClustersParams {
    /// Default `24h`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<BundleWindow>,
    /// Minimum distinct buyers in one block to count as a cluster (3..=20, default 3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_wallets: Option<u32>,
    /// 1..=100, default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Add `held_now` (current balances) to the 3 most recent clusters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_balances: Option<bool>,
}

/// Summary block of a bundle-clusters response.
#[derive(Debug, Clone, Deserialize)]
pub struct BundleClustersSummary {
    #[serde(default)]
    pub cluster_count: Option<i64>,
    #[serde(default)]
    pub launch_clusters: Option<i64>,
    #[serde(default)]
    pub later_clusters: Option<i64>,
    #[serde(default)]
    pub latest_cluster_at: Option<String>,
    #[serde(default)]
    pub largest_cluster_wallets: Option<i64>,
    /// Window baseline; `None` when no cluster was found.
    #[serde(default)]
    pub baseline: Option<serde_json::Value>,
}

/// What a cluster's wallets have SOLD since the cluster (bundle-watch sell ledger).
#[derive(Debug, Clone, Deserialize)]
pub struct RhcBundleClusterExit {
    #[serde(default)]
    pub cluster_id: Option<i64>,
    #[serde(default)]
    pub followed_until: Option<String>,
    #[serde(default)]
    pub wallets_tracked: Option<i64>,
    #[serde(default)]
    pub wallets_sold: Option<i64>,
    /// Sold ≥ 99 % of their cluster buy.
    #[serde(default)]
    pub wallets_exited: Option<i64>,
    /// uint256 decimal string.
    #[serde(default)]
    pub bought_tokens_raw: Option<String>,
    /// uint256 decimal string.
    #[serde(default)]
    pub sold_tokens_raw: Option<String>,
    /// 0..1.
    #[serde(default)]
    pub sold_pct: Option<f64>,
    #[serde(default)]
    pub realized_eth: Option<f64>,
    #[serde(default)]
    pub last_sell_at: Option<String>,
}

/// One coordinated buy cluster (a block with ≥ `min_wallets` distinct buyers).
#[derive(Debug, Clone, Deserialize)]
pub struct RhcBundleCluster {
    pub block_number: u64,
    /// Transactions carrying 3+ of the cluster's buyers.
    #[serde(default)]
    pub same_tx_groups: Option<i64>,
    #[serde(default)]
    pub eth_volume: Option<f64>,
    /// uint256 decimal string.
    #[serde(default)]
    pub token_volume_raw: Option<String>,
    pub at: String,
    #[serde(default)]
    pub minutes_after_launch: Option<f64>,
    /// `launch` (within 5 minutes of `launch_at`) | `later` | `unknown`.
    #[serde(default)]
    pub phase: Option<String>,
    pub wallet_count: i64,
    /// Buyers with no earlier buy of this token.
    #[serde(default)]
    pub new_wallets: Option<i64>,
    /// At most 50.
    #[serde(default)]
    pub wallets: Vec<String>,
    /// Only with `include_balances=true`, on the 3 most recent clusters.
    #[serde(default)]
    pub held_now: Option<RhcHeldNow>,
    /// `None` = not followed by bundle-watch.
    #[serde(default)]
    pub exit: Option<RhcBundleClusterExit>,
}

/// Response of [`Tokens::bundles`](crate::api::tokens::Tokens::bundles). An
/// empty `clusters` means no block in the window had `min_wallets` distinct buyers.
#[derive(Debug, Clone, Deserialize)]
pub struct BundleClustersResponse {
    pub chain: String,
    pub token_address: String,
    #[serde(default)]
    pub window: Option<String>,
    #[serde(default)]
    pub min_wallets: Option<u32>,
    #[serde(default)]
    pub launch_at: Option<String>,
    #[serde(default)]
    pub summary: Option<BundleClustersSummary>,
    #[serde(default)]
    pub clusters: Vec<RhcBundleCluster>,
    /// Only with `include_balances=true`.
    #[serde(default)]
    pub held_now_clusters: Option<i64>,
    /// `ok` | `unavailable` | `error` (clusters are served either way).
    #[serde(default)]
    pub exit_tracking: Option<String>,
    #[serde(default)]
    pub exit_note: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

// ─── Tokens: per-token KOL trades ────────────────────────────────────────────

/// Query parameters for [`Tokens::kol_trades`](crate::api::tokens::Tokens::kol_trades).
#[derive(Debug, Clone, Default, Serialize)]
pub struct TokenKolTradesParams {
    /// 1..=200, default 100 (BASIC is clamped to 20).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<TradeAction>,
    /// Only trades strictly after this ISO-8601 time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// `next_cursor` from the previous page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Only this KOL address (0x, 40 hex).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kol: Option<String>,
    /// PRO+: current `balanceOf(token)` per KOL address on the page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_balances: Option<bool>,
}

/// One KOL trade on a token.
#[derive(Debug, Clone, Deserialize)]
pub struct TokenKolTrade {
    pub id: String,
    #[serde(default)]
    pub kol_name: Option<String>,
    #[serde(default)]
    pub kol_twitter: Option<String>,
    pub evm_address: String,
    pub action: TradeAction,
    #[serde(default)]
    pub eth_amount: Option<f64>,
    #[serde(default)]
    pub token_amount: Option<f64>,
    #[serde(default)]
    pub price_usd_at_trade: Option<f64>,
    #[serde(default)]
    pub market_cap_usd_at_trade: Option<f64>,
    #[serde(default)]
    pub dex: Option<String>,
    pub tx_hash: String,
    #[serde(default)]
    pub log_index: Option<i64>,
    #[serde(default)]
    pub block_number: Option<u64>,
    pub traded_at: String,
}

/// Counts over the `by_wallet` balance reads.
#[derive(Debug, Clone, Deserialize)]
pub struct KolTradesBalanceSummary {
    #[serde(default)]
    pub wallets: Option<i64>,
    #[serde(default)]
    pub verified: Option<i64>,
    #[serde(default)]
    pub holding: Option<i64>,
    #[serde(default)]
    pub zero: Option<i64>,
    #[serde(default)]
    pub unverified: Option<i64>,
}

/// `balances` on a per-token KOL-trades response (`include_balances=true`).
#[derive(Debug, Clone, Deserialize)]
pub struct KolTradesBalances {
    /// `rhc_node_balanceOf_latest`.
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub checked_at: Option<String>,
    /// KOL address → its current balance read.
    #[serde(default)]
    pub by_wallet: HashMap<String, RhcBalanceNow>,
    #[serde(default)]
    pub summary: Option<KolTradesBalanceSummary>,
}

/// Response of [`Tokens::kol_trades`](crate::api::tokens::Tokens::kol_trades).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenKolTradesResponse {
    pub chain: String,
    pub token_address: String,
    #[serde(default)]
    pub trades: Vec<TokenKolTrade>,
    pub count: u32,
    /// Distinct KOL addresses on this page.
    #[serde(default)]
    pub kols_on_page: Option<u32>,
    #[serde(default)]
    pub next_cursor: Option<String>,
    /// Exact (limit + 1 probe).
    pub has_more: bool,
    #[serde(default)]
    pub note: Option<String>,
    /// Only with `include_balances=true`.
    #[serde(default)]
    pub balances: Option<KolTradesBalances>,
}

// ─── Deployer-hunter: developer activity timeline ────────────────────────────

/// Query parameters for
/// [`DeployerHunter::activity`](crate::api::deployer_hunter::DeployerHunter::activity).
#[derive(Debug, Clone, Default, Serialize)]
pub struct DeployerActivityParams {
    /// 1..=200, default 100.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Window start (ISO-8601); default 30 days ago, clamped to 90 days.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    /// Comma list of `launch`, `dev_buy`, `dev_sell` (default all).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub types: Option<String>,
    /// `next_cursor` from the previous page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

/// One event of a developer's timeline.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerActivityEvent {
    /// Stable timeline key: `t:<trade row id>` or `l:<token>`.
    pub id: String,
    /// `launch` | `dev_buy` | `dev_sell`.
    #[serde(rename = "type")]
    pub event_type: String,
    /// Chain time (launch: first seen).
    pub at: String,
    #[serde(default)]
    pub block_number: Option<u64>,
    pub token_address: String,
    #[serde(default)]
    pub token_symbol: Option<String>,
    /// `creator` | `pool_creator` (weaker: only the first pool's creator is known).
    #[serde(default)]
    pub attribution: Option<String>,
    /// Launch only.
    #[serde(default)]
    pub token_name: Option<String>,
    /// Launch only.
    #[serde(default)]
    pub launchpad: Option<String>,
    /// Dev trades only: equals the `rhc:dev_activity` WS event id.
    #[serde(default)]
    pub event_id: Option<String>,
    #[serde(default)]
    pub tx_hash: Option<String>,
    #[serde(default)]
    pub log_index: Option<i64>,
    #[serde(default)]
    pub dex: Option<String>,
    #[serde(default)]
    pub eth_amount: Option<f64>,
    /// Raw uint256 of the token leg (decimal string).
    #[serde(default)]
    pub token_amount_raw: Option<String>,
    #[serde(default)]
    pub price_usd: Option<f64>,
}

/// Event counts on a developer-activity response.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerActivitySummary {
    #[serde(default)]
    pub launches: Option<i64>,
    #[serde(default)]
    pub dev_buys: Option<i64>,
    #[serde(default)]
    pub dev_sells: Option<i64>,
}

/// Window block on a developer-activity response.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerActivityWindow {
    #[serde(default)]
    pub since: Option<String>,
    #[serde(default)]
    pub max_days: Option<i64>,
}

/// Coverage block on a developer-activity response. An empty timeline is not
/// proof that nothing happened outside these bounds.
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerActivityCoverage {
    #[serde(default)]
    pub tokens_attributed: Option<i64>,
    #[serde(default)]
    pub tokens_truncated: Option<bool>,
    /// `None` when the archive floor is unknown.
    #[serde(default)]
    pub dev_trades_complete_from: Option<String>,
    #[serde(default)]
    pub archive_required_before: Option<String>,
    #[serde(default)]
    pub trades_scanned: Option<i64>,
    /// The trade scan stopped early; continue with `next_cursor`.
    #[serde(default)]
    pub scan_truncated: Option<bool>,
    /// Always `false` in v1.
    #[serde(default)]
    pub transfers_included: Option<bool>,
    /// Always `false` in v1.
    #[serde(default)]
    pub linked_wallets_included: Option<bool>,
}

/// Response of
/// [`DeployerHunter::activity`](crate::api::deployer_hunter::DeployerHunter::activity).
#[derive(Debug, Clone, Deserialize)]
pub struct DeployerActivityResponse {
    pub chain: String,
    pub address: String,
    #[serde(default)]
    pub events: Vec<DeployerActivityEvent>,
    pub count: u32,
    #[serde(default)]
    pub summary: Option<DeployerActivitySummary>,
    #[serde(default)]
    pub next_cursor: Option<String>,
    pub has_more: bool,
    #[serde(default)]
    pub window: Option<DeployerActivityWindow>,
    #[serde(default)]
    pub coverage: Option<DeployerActivityCoverage>,
    #[serde(default)]
    pub note: Option<String>,
}

// ─── KOL: scout leaderboard ──────────────────────────────────────────────────

/// Scout tier (on `swarm_3plus_pct`: S ≥ 40, A ≥ 25, B ≥ 15, C below).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ScoutTier {
    S,
    A,
    B,
    C,
}

/// Sort key for the scout leaderboard (`scout_score` is an alias for `swarm_3plus_pct`).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ScoutSort {
    ScoutScore,
    #[serde(rename = "n_first_touches_30d")]
    NFirstTouches30d,
    #[serde(rename = "swarm_3plus_pct")]
    Swarm3plusPct,
    #[serde(rename = "swarm_5plus_pct")]
    Swarm5plusPct,
    #[serde(rename = "avg_followers_4h")]
    AvgFollowers4h,
}

/// Query parameters for
/// [`Kol::scouts_leaderboard`](crate::api::kol::Kol::scouts_leaderboard).
#[derive(Debug, Clone, Default, Serialize)]
pub struct ScoutLeaderboardParams {
    /// 1..=100, default 50.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scout_tier: Option<ScoutTier>,
    /// Default `swarm_3plus_pct`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ScoutSort>,
    /// Leave out KOLs with fewer first touches (default 30; below 30 the tier stays null).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_first_touches: Option<u32>,
}

/// One scout (a KOL; several EVM addresses are one scout).
#[derive(Debug, Clone, Deserialize)]
pub struct RhcScout {
    pub kol_id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub twitter_url: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub evm_addresses: Vec<String>,
    #[serde(default)]
    pub as_of: Option<String>,
    pub first_touches_30d: i64,
    #[serde(default)]
    pub avg_followers_4h: Option<f64>,
    #[serde(default)]
    pub swarm_3plus_pct: Option<f64>,
    #[serde(default)]
    pub swarm_5plus_pct: Option<f64>,
    /// `S` | `A` | `B` | `C`; `None` below 30 first touches.
    #[serde(default)]
    pub scout_tier: Option<String>,
}

/// Response of [`Kol::scouts_leaderboard`](crate::api::kol::Kol::scouts_leaderboard).
#[derive(Debug, Clone, Deserialize)]
pub struct ScoutLeaderboardResponse {
    pub chain: String,
    #[serde(default)]
    pub as_of: Option<String>,
    #[serde(default)]
    pub scouts: Vec<RhcScout>,
    pub count: u32,
    #[serde(default)]
    pub min_first_touches: Option<u32>,
    /// `{tier_min_first_touches, note}`.
    #[serde(default)]
    pub method: Option<serde_json::Value>,
}

// ─── KOL: win-rate leaderboard (sort=winrate_7d|winrate_30d, PRO+) ───────────

/// Win-rate sort for [`Kol::winrate_leaderboard`](crate::api::kol::Kol::winrate_leaderboard).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum KolWinrateSort {
    #[default]
    #[serde(rename = "winrate_7d")]
    Winrate7d,
    #[serde(rename = "winrate_30d")]
    Winrate30d,
}

/// Query parameters for [`Kol::winrate_leaderboard`](crate::api::kol::Kol::winrate_leaderboard).
#[derive(Debug, Clone, Default, Serialize)]
pub struct KolWinrateLeaderboardParams {
    /// Always sent (default `winrate_7d`).
    pub sort: KolWinrateSort,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Minimum fully closed positions in the window to be ranked (1..=100, default 3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_closed: Option<u32>,
}

/// One row of the KOL win-rate leaderboard (FIFO, precomputed scores).
#[derive(Debug, Clone, Deserialize)]
pub struct KolWinrateLeaderboardEntry {
    pub evm_address: String,
    #[serde(default)]
    pub kol_name: Option<String>,
    #[serde(default)]
    pub kol_twitter: Option<String>,
    /// `available` | `partial` (wallet over the 50,000-trade analysis cap).
    #[serde(default)]
    pub status: Option<String>,
    /// Percent (0-100).
    #[serde(default)]
    pub winrate_7d: Option<f64>,
    #[serde(default)]
    pub winrate_30d: Option<f64>,
    #[serde(default)]
    pub closed_positions_7d: Option<i64>,
    #[serde(default)]
    pub closed_positions_30d: Option<i64>,
    #[serde(default)]
    pub pnl_7d_eth: Option<f64>,
    #[serde(default)]
    pub pnl_30d_eth: Option<f64>,
    #[serde(default)]
    pub median_hold_minutes_30d: Option<f64>,
    /// `scalper` | `day_trader` | `swing_trader` | `hodler`.
    #[serde(default)]
    pub auto_strategy_tag: Option<String>,
    /// Same fingerprint as `/rhc/wallet/{address}/pnl` for the same snapshot.
    #[serde(default)]
    pub data_fingerprint: Option<String>,
    #[serde(default)]
    pub computed_at: Option<String>,
}

/// `scores_meta` on the win-rate leaderboard.
#[derive(Debug, Clone, Deserialize)]
pub struct KolScoresMeta {
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub fresh_within_minutes: Option<i64>,
    #[serde(default)]
    pub definition: Option<String>,
}

/// Response of [`Kol::winrate_leaderboard`](crate::api::kol::Kol::winrate_leaderboard).
#[derive(Debug, Clone, Deserialize)]
pub struct KolWinrateLeaderboardResponse {
    pub chain: String,
    /// `winrate_7d` | `winrate_30d`.
    #[serde(default)]
    pub sort: Option<String>,
    #[serde(default)]
    pub min_closed: Option<u32>,
    #[serde(default)]
    pub leaderboard: Vec<KolWinrateLeaderboardEntry>,
    pub count: u32,
    #[serde(default)]
    pub scores_meta: Option<KolScoresMeta>,
}

// ─── Position watch: WS `position:warnings` (PRO+, both chains, live since 2026-12-09) ───

/// WebSocket channel name of the position watch: put it in the `channels` of a
/// subscribe frame together with [`PositionWarningsFilters`] as `filters`.
pub const POSITION_WARNINGS_CHANNEL: &str = "position:warnings";
/// Event name of a warning frame on [`POSITION_WARNINGS_CHANNEL`]; its `data`
/// deserializes into [`PositionWarningEvent`].
pub const POSITION_WARNING_EVENT: &str = "position:warning";
/// Event name of the status frame sent after each subscribe on
/// [`POSITION_WARNINGS_CHANNEL`]; its `data` deserializes into
/// [`PositionStatusEvent`].
pub const POSITION_STATUS_EVENT: &str = "position:status";

/// Warning kinds on `position:warnings`.
///
/// Emitted today: `bundle_exit`, `kol_sell`, `unlock_available`.
/// `liquidity_removed` and `dev_sell` are typed ahead of activation and are
/// NOT YET EMITTED (built, server flags off; ULTRA+ when they ship). More kinds
/// can be added: an unknown kind deserializes as [`PositionWarningType::Other`]
/// instead of failing.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PositionWarningType {
    BundleExit,
    KolSell,
    UnlockAvailable,
    /// NOT YET EMITTED (server flag off). ULTRA+ when activated.
    LiquidityRemoved,
    /// NOT YET EMITTED (server flag off). ULTRA+ when activated.
    DevSell,
    /// A kind this crate version does not know yet.
    #[serde(other)]
    Other,
}

/// Severity of a [`PositionWarningEvent`].
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PositionWarningSeverity {
    High,
    Medium,
    Low,
    #[serde(other)]
    Other,
}

/// Chain of a warning or status source: `solana` or `robinhood`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PositionWarningChain {
    Solana,
    Robinhood,
    #[serde(other)]
    Other,
}

/// Subscribe filters for `position:warnings`: at least one list is REQUIRED.
/// Both count toward ONE union per connection (PRO 25 / ULTRA 100 / BUSINESS
/// 250 tokens). Unset fields are omitted.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PositionWarningsFilters {
    /// Solana mints.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mints: Option<Vec<String>>,
    /// Robinhood Chain token addresses (lowercased by the server).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<String>>,
}

/// Where a warning came from: the source channel, event and frame id.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PositionWarningSource {
    pub channel: String,
    pub event: String,
    pub id: String,
}

/// `bundle_exit`: the token's bundle cluster sold 25 / 50 / 90 / 100 % of its
/// cluster buy. Severity high at 90 % or more, medium at 50 %, else low.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PositionWarningBundleExitDetail {
    #[serde(default)]
    pub cluster_id: Option<i64>,
    #[serde(default)]
    pub threshold_pct: Option<f64>,
    /// A FRACTION 0..1 (not a percentage).
    #[serde(default)]
    pub sold_fraction: Option<f64>,
    #[serde(default)]
    pub wallet_count: Option<i64>,
}

/// `kol_sell` (Solana): a tracked KOL sold the token. Severity medium.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PositionWarningKolSellSolanaDetail {
    #[serde(default)]
    pub wallet: Option<String>,
    #[serde(default)]
    pub kol_name: Option<String>,
    #[serde(default)]
    pub sol_amount: Option<f64>,
    #[serde(default)]
    pub tx_signature: Option<String>,
}

/// `kol_sell` (Robinhood Chain): a tracked KOL sold the token. Severity medium.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PositionWarningKolSellRhcDetail {
    #[serde(default)]
    pub wallet: Option<String>,
    #[serde(default)]
    pub eth_amount: Option<f64>,
    #[serde(default)]
    pub tx_hash: Option<String>,
    #[serde(default)]
    pub log_index: Option<i64>,
}

/// `unlock_available` (Solana): a lock / vesting tranche became claimable per
/// its schedule (NOT claimed). Severity medium.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PositionWarningUnlockSolanaDetail {
    #[serde(default)]
    pub lock_account: Option<String>,
    #[serde(default)]
    pub program: Option<String>,
    #[serde(default)]
    pub unlock_at: Option<String>,
    /// Base units, decimal string.
    #[serde(default)]
    pub amount_raw: Option<String>,
    #[serde(default)]
    pub locked_amount_raw: Option<String>,
    #[serde(default)]
    pub decimals: Option<i64>,
}

/// `unlock_available` (Robinhood Chain): claimable per the schedule, NOT
/// claimed. Severity medium.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PositionWarningUnlockRhcDetail {
    #[serde(default)]
    pub lock_id: Option<String>,
    #[serde(default)]
    pub family: Option<String>,
    #[serde(default)]
    pub unlock_at: Option<String>,
    /// Base units, decimal string.
    #[serde(default)]
    pub amount_raw: Option<String>,
    #[serde(default)]
    pub subject: Option<String>,
}

/// Basis of [`PositionWarningLiquidityRemovedDetail::share_removed`].
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum LiquidityShareBasis {
    Reserves,
    ActiveLiquidity,
    #[serde(other)]
    Other,
}

/// Where a Solana concentrated-pool active-liquidity share was read.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum LiquidityShareSource {
    PoolEvent,
    PostTxPoolState,
    #[serde(other)]
    Other,
}

/// `liquidity_removed`: NOT YET EMITTED (server flag off). A material removal
/// (at least 25 % of the pool's reserves or ACTIVE liquidity) from a proven
/// pool. Severity high at 75 % or more, medium at 50 %, else low. The field
/// set differs per chain; every field may be absent or null.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PositionWarningLiquidityRemovedDetail {
    #[serde(default)]
    pub dex: Option<String>,
    #[serde(default)]
    pub pool: Option<String>,
    #[serde(default)]
    pub provider: Option<String>,
    /// Share of the pool removed, 0..1.
    #[serde(default)]
    pub share_removed: Option<f64>,
    #[serde(default)]
    pub share_basis: Option<LiquidityShareBasis>,
    // Robinhood Chain
    #[serde(default)]
    pub liquidity_delta: Option<String>,
    #[serde(default)]
    pub block_number: Option<i64>,
    #[serde(default)]
    pub tx_hash: Option<String>,
    #[serde(default)]
    pub log_index: Option<i64>,
    // Solana
    #[serde(default)]
    pub token_amount_raw: Option<String>,
    #[serde(default)]
    pub token_share_removed: Option<f64>,
    #[serde(default)]
    pub quote_mint: Option<String>,
    #[serde(default)]
    pub quote_amount_raw: Option<String>,
    #[serde(default)]
    pub instruction: Option<String>,
    #[serde(default)]
    pub signature: Option<String>,
    #[serde(default)]
    pub slot: Option<i64>,
    // Solana concentrated pools (share_basis "active_liquidity")
    #[serde(default)]
    pub share_source: Option<LiquidityShareSource>,
    #[serde(default)]
    pub tick_current: Option<i64>,
    #[serde(default)]
    pub active_liquidity_removed_raw: Option<String>,
    #[serde(default)]
    pub active_liquidity_before_raw: Option<String>,
}

/// `dev_sell`: NOT YET EMITTED (server flag off). The token's proven developer
/// wallet sold it. Severity high at 5 % of supply or more, medium at 1 %, else
/// low; medium when the supply share is unknown. Robinhood Chain: decimals, ui
/// amount and supply share are null.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PositionWarningDevSellDetail {
    #[serde(default)]
    pub deployer_wallet: Option<String>,
    #[serde(default)]
    pub signature: Option<String>,
    #[serde(default)]
    pub slot: Option<i64>,
    /// Base units, decimal string.
    #[serde(default)]
    pub token_amount_raw: Option<String>,
    #[serde(default)]
    pub token_decimals: Option<i64>,
    #[serde(default)]
    pub token_amount: Option<f64>,
    #[serde(default)]
    pub quote_amount: Option<f64>,
    #[serde(default)]
    pub quote_mint: Option<String>,
    #[serde(default)]
    pub venue: Option<String>,
    /// Percent units (5 = 5 %); `None` = unknown.
    #[serde(default)]
    pub supply_pct: Option<f64>,
}

/// The `detail` of a [`PositionWarningEvent`], typed by its `type` and `chain`
/// (see [`PositionWarningEvent::typed_detail`]). An unknown kind, chain or a
/// detail that does not match its kind is kept as raw JSON in
/// [`PositionWarningDetail::Unknown`], never an error.
#[derive(Debug, Clone, PartialEq)]
pub enum PositionWarningDetail {
    BundleExit(PositionWarningBundleExitDetail),
    KolSellSolana(PositionWarningKolSellSolanaDetail),
    KolSellRhc(PositionWarningKolSellRhcDetail),
    UnlockSolana(PositionWarningUnlockSolanaDetail),
    UnlockRhc(PositionWarningUnlockRhcDetail),
    /// NOT YET EMITTED (server flag off).
    LiquidityRemoved(PositionWarningLiquidityRemovedDetail),
    /// NOT YET EMITTED (server flag off).
    DevSell(PositionWarningDevSellDetail),
    Unknown(serde_json::Value),
}

/// `data` of a `position:warning` frame on `position:warnings` (PRO+, both
/// chains). Live only: warnings missed during a disconnect are not replayed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PositionWarningEvent {
    /// Stable `pw1:<source event type>:<source frame id>`, the same on a
    /// recovered source event. Dedupe on it.
    pub id: String,
    #[serde(rename = "type")]
    pub r#type: PositionWarningType,
    pub chain: PositionWarningChain,
    /// Solana mint, or lowercased Robinhood Chain address.
    pub token: String,
    pub severity: PositionWarningSeverity,
    #[serde(default)]
    pub observed_at: Option<String>,
    pub source: PositionWarningSource,
    /// Per-kind detail as raw JSON; [`typed_detail`](Self::typed_detail)
    /// returns it typed.
    #[serde(default)]
    pub detail: serde_json::Value,
}

impl PositionWarningEvent {
    /// The `detail` typed by `type` and `chain`. Falls back to
    /// [`PositionWarningDetail::Unknown`] for an unknown kind or chain, or a
    /// detail that does not deserialize, so new server kinds never fail here.
    pub fn typed_detail(&self) -> PositionWarningDetail {
        fn parse<T: serde::de::DeserializeOwned>(
            v: &serde_json::Value,
            wrap: fn(T) -> PositionWarningDetail,
        ) -> PositionWarningDetail {
            match serde_json::from_value::<T>(v.clone()) {
                Ok(d) => wrap(d),
                Err(_) => PositionWarningDetail::Unknown(v.clone()),
            }
        }
        let d = &self.detail;
        match (self.r#type, self.chain) {
            (PositionWarningType::BundleExit, _) => parse(d, PositionWarningDetail::BundleExit),
            (PositionWarningType::KolSell, PositionWarningChain::Solana) => {
                parse(d, PositionWarningDetail::KolSellSolana)
            }
            (PositionWarningType::KolSell, PositionWarningChain::Robinhood) => {
                parse(d, PositionWarningDetail::KolSellRhc)
            }
            (PositionWarningType::UnlockAvailable, PositionWarningChain::Solana) => {
                parse(d, PositionWarningDetail::UnlockSolana)
            }
            (PositionWarningType::UnlockAvailable, PositionWarningChain::Robinhood) => {
                parse(d, PositionWarningDetail::UnlockRhc)
            }
            (PositionWarningType::LiquidityRemoved, _) => {
                parse(d, PositionWarningDetail::LiquidityRemoved)
            }
            (PositionWarningType::DevSell, _) => parse(d, PositionWarningDetail::DevSell),
            _ => PositionWarningDetail::Unknown(d.clone()),
        }
    }
}

/// How many tokens a `position:warnings` connection watches, per chain.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PositionWatching {
    #[serde(default)]
    pub mints: i64,
    #[serde(default)]
    pub addresses: i64,
}

/// One warning source in a [`PositionStatusEvent`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PositionStatusSource {
    pub event: String,
    #[serde(rename = "type")]
    pub r#type: PositionWarningType,
    pub chain: PositionWarningChain,
    pub source_channel: String,
    /// `false` = your tier does not receive this source.
    pub delivered: bool,
    #[serde(default)]
    pub last_source_event_at: Option<String>,
    /// `"not_in_v1"` today (no warning replay).
    pub replay: String,
    #[serde(default)]
    pub durable_history: Option<String>,
}

/// `data` of the `position:status` frame sent after each subscribe on
/// `position:warnings`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PositionStatusEvent {
    pub version: i64,
    #[serde(default)]
    pub watching: PositionWatching,
    pub cap_per_connection: i64,
    #[serde(default)]
    pub sources: Vec<PositionStatusSource>,
    #[serde(default)]
    pub gap_note: Option<String>,
}

// ── Sell quote (NOT RELEASED: server flag SELL_QUOTE_API off -> HTTP 404 sell_quote_not_released) ──

/// Query for [`Token::sell_quote`](crate::api::token::Token::sell_quote).
#[derive(Debug, Clone, Default, Serialize)]
pub struct RhcSellQuoteParams {
    /// Token amount to sell in RAW units (positive integer string, at most uint256).
    /// No decimals, sign or exponent.
    pub amount: String,
}

/// One venue's exact answer or closed refusal. Every amount is `None` when
/// refused (never 0 for unknown).
#[derive(Debug, Clone, Deserialize)]
pub struct RhcSellQuoteVenue {
    pub venue_model: String,
    pub pool: String,
    /// `"ok"` or `"refused"`.
    pub status: String,
    /// `None` when ok; one closed reason when refused (OpenAPI enum).
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub reason_detail: Option<String>,
    pub retryable: bool,
    /// Token the seller receives; `0x0000000000000000000000000000000000000000` = native ETH.
    #[serde(default)]
    pub quote_address: Option<String>,
    #[serde(default)]
    pub quote_decimals: Option<u32>,
    /// What the seller receives, exact integer
    /// string, raw quote units.
    #[serde(default)]
    pub amount_out_raw: Option<String>,
    #[serde(default)]
    pub gross_out_raw: Option<String>,
    /// Per-component fees in raw units of the side they are charged on.
    #[serde(default)]
    pub fees: Option<HashMap<String, String>>,
    /// ESTIMATE from a price; never feeds `amount_out_raw`.
    #[serde(default)]
    pub amount_out_eth_estimate: Option<f64>,
    /// ESTIMATE from a price; never feeds `amount_out_raw`.
    #[serde(default)]
    pub amount_out_usd_estimate: Option<f64>,
    /// `ok` | `native_price_unavailable` | `usd_price_unavailable` | `not_applicable`.
    #[serde(default)]
    pub estimate_status: Option<String>,
    /// Block the sell was simulated on (state of that block).
    #[serde(default)]
    pub as_of_block: Option<u64>,
    #[serde(default)]
    pub head_block: Option<u64>,
    #[serde(default)]
    pub blocks_behind_head: Option<u64>,
    #[serde(default)]
    pub age_ms: Option<u64>,
    /// Always `"snapshot_not_guaranteed"`.
    pub price_semantics: String,
}

/// `GET /rhc/tokens/{address}/sell-quote` response (contract `sell-quote.v1`).
#[derive(Debug, Clone, Deserialize)]
pub struct RhcSellQuoteResponse {
    /// `"sell-quote.v1"`.
    pub contract: String,
    /// `"robinhood"`.
    pub chain: String,
    pub address: String,
    /// `"ok"` when at least one venue returned a quote, else `"refused"`.
    pub status: String,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub reason_detail: Option<String>,
    pub retryable: bool,
    pub amount_in_raw: String,
    #[serde(default)]
    pub token_decimals: Option<u32>,
    /// Always `"snapshot_not_guaranteed"`.
    pub price_semantics: String,
    /// Quote address -> pool with the highest `amount_out_raw` among ok venues.
    /// Different quote tokens are never ranked against each other.
    #[serde(default)]
    pub best_pool_by_quote: HashMap<String, String>,
    #[serde(default)]
    pub quotes: Vec<RhcSellQuoteVenue>,
}
