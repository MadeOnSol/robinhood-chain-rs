use std::sync::Arc;

use crate::client::HttpCore;
use crate::error::Result;
use crate::types::*;

/// Token intelligence on Robinhood Chain — discovery, per-token snapshot,
/// OHLC candles, KOL consensus, buyer-quality scoring, and launch-bundle detection.
#[derive(Debug, Clone)]
pub struct Tokens {
    pub(crate) core: Arc<HttpCore>,
}

impl Tokens {
    /// Token discovery (`GET /rhc/tokens`, PRO+).
    ///
    /// Live-priced Robinhood Chain tokens with market cap, liquidity, peak MC +
    /// drawdown, launchpad, and deployer reputation tier. Sortable and filterable.
    pub async fn list(&self, params: &TokensListParams) -> Result<TokensListResponse> {
        self.core.get("/rhc/tokens", params).await
    }

    /// Tokenized stocks & ETFs (`GET /rhc/equities`, BASIC+).
    ///
    /// Every official Robinhood tokenized equity (NVDA, SPY, AAPL, …) with live
    /// price / MC / liquidity and 24h trades, ETH volume, buys/sells and distinct
    /// buyers/sellers. **Identity is the issuer beacon, never the name**: a token
    /// is listed only if its contract is an EIP-1967 beacon proxy on Robinhood's
    /// issuer beacon `0xe10b6f6b275de231345c20d14ab812db62151b00`, read from our
    /// own node (re-classified every 10 min) — look-alike "GameStop • Robinhood
    /// Token" contracts are excluded by construction and `issuer_beacon` is
    /// echoed per row. Sort with [`EquitiesSort`] (default `volume`); `symbol`
    /// is an exact case-insensitive ticker, `q` a substring of symbol/name.
    /// 24h stats are cached 60 s (`stats_as_of`).
    pub async fn equities(&self, params: &EquitiesParams) -> Result<EquitiesResponse> {
        self.core.get("/rhc/equities", params).await
    }

    /// Single-token bundle snapshot (`GET /rhc/tokens/{address}`, BASIC+).
    ///
    /// Full snapshot for one token: metadata, live price/MC/FDV, peak MC +
    /// drawdown, graduation status, deployer reputation block (+ other tokens by
    /// the same deployer), KOL activity summary, and pool inventory. `address`
    /// is an EVM token address (0x, 40 hex). Returns 404 when the token is not
    /// found on Robinhood Chain.
    pub async fn get(&self, address: &str) -> Result<TokenDetailResponse> {
        self.core
            .get(&format!("/rhc/tokens/{}", address), &())
            .await
    }

    /// 1-minute OHLC candles (`GET /rhc/tokens/{address}/candles`, PRO+).
    ///
    /// Price + market-cap OHLC, close liquidity, volume with buy/sell split, and
    /// trade/buy/sell counts, ordered oldest→newest. Use [`CandlesParams`] to
    /// pick `limit` (1..=1000) and an optional `from`/`to` window.
    pub async fn candles(
        &self,
        address: &str,
        params: &CandlesParams,
    ) -> Result<CandlesResponse> {
        self.core
            .get(&format!("/rhc/tokens/{}/candles", address), params)
            .await
    }

    /// KOL consensus on a token (`GET /rhc/tokens/{address}/kol-consensus`, PRO+).
    ///
    /// Distinct KOL buyers vs sellers, exit rate, `net_flow_eth`, median entry
    /// MC, and first-touch wallet/time. `consensus` is `None` when no tracked
    /// KOL has traded the token. ULTRA additionally returns the `buyers` and
    /// `exited` wallet lists.
    pub async fn kol_consensus(&self, address: &str) -> Result<KolConsensusResponse> {
        self.core
            .get(&format!("/rhc/tokens/{}/kol-consensus", address), &())
            .await
    }

    /// Early-buyer quality (`GET /rhc/tokens/{address}/buyer-quality`, BASIC+).
    ///
    /// A 0–100 quality read on a token's earliest distinct buyer cohort (first
    /// 20): win-rate, KOL-presence, bot-domination, bundle-buyer legs, plus the
    /// informational dump-cluster ensemble. Neutral score (50) with a `note`
    /// when the token has no buyer history yet.
    pub async fn buyer_quality(&self, address: &str) -> Result<BuyerQualityResponse> {
        self.core
            .get(&format!("/rhc/tokens/{}/buyer-quality", address), &())
            .await
    }

    /// [`buyer_quality`](Self::buyer_quality) with query options
    /// (`GET /rhc/tokens/{address}/buyer-quality`, BASIC+; `include_balances` PRO+).
    ///
    /// `include_balances: Some(true)` adds `dump_cluster_held_now`: the early
    /// buyers counted in `dump_cluster_count` and their CURRENT balances. The
    /// base response is unchanged.
    pub async fn buyer_quality_with(
        &self,
        address: &str,
        params: &BuyerQualityParams,
    ) -> Result<BuyerQualityResponse> {
        self.core
            .get(&format!("/rhc/tokens/{}/buyer-quality", address), params)
            .await
    }

    /// Launch-bundle detection (`GET /rhc/tokens/{address}/bundle`, BASIC+).
    ///
    /// Ranks the first 20 distinct buyers by on-chain order, flags a bundle when
    /// 3+ of them make their first buy in the same block (`bundle_kind =
    /// same_block`, else `none` — there is no `atomic_tx` on this L2), and
    /// reports how much of what the cohort bought it still holds. Field-gated by
    /// tier: BASIC gets the scalar `bundle`; PRO adds the top-10 wallets; ULTRA
    /// returns the full cohort with alpha-wallet identity.
    pub async fn bundle(&self, address: &str) -> Result<RhcBundleResponse> {
        self.core
            .get(&format!("/rhc/tokens/{}/bundle", address), &())
            .await
    }

    /// [`bundle`](Self::bundle) with query options
    /// (`GET /rhc/tokens/{address}/bundle`, BASIC+; `include_balances` PRO+).
    ///
    /// `include_balances: Some(true)` adds `held_now` (the cohort's CURRENT
    /// `balanceOf(token)` from one Multicall3 batch on our node) and
    /// `balance_now` per disclosed wallet. Totals only when every cohort wallet
    /// was read; an `unverified` read never means zero.
    pub async fn bundle_with(
        &self,
        address: &str,
        params: &BundleParams,
    ) -> Result<RhcBundleResponse> {
        self.core
            .get(&format!("/rhc/tokens/{}/bundle", address), params)
            .await
    }

    /// Share of supply held NOW by every bundle wallet
    /// (`GET /rhc/tokens/{address}/bundle-share`, PRO+).
    ///
    /// ONE figure, `bundled_pct_of_supply_now` (a ratio in [0, 1]): the launch
    /// bundle plus every wallet of a coordinated buy cluster in the window (see
    /// [`bundles`](Self::bundles)), each wallet counted once, read with
    /// `balanceOf` from our node. `None` unless every wallet could be read.
    /// Cached 30 s per token (`as_of`). `scope: launch_cohort_only` means only
    /// the launch bundle could be counted.
    pub async fn bundle_share(
        &self,
        address: &str,
        params: &BundleShareParams,
    ) -> Result<BundleShareResponse> {
        self.core
            .get(&format!("/rhc/tokens/{}/bundle-share", address), params)
            .await
    }

    /// Every coordinated buy cluster in a window, launch AND later
    /// (`GET /rhc/tokens/{address}/bundles`, PRO+).
    ///
    /// Every block where ≥ `min_wallets` distinct effective trading accounts
    /// (ERC-4337 senders resolved) bought the token. Per cluster: block, time,
    /// `phase` (`launch` = within 5 minutes of `launch_at`), wallets,
    /// `new_wallets`, ETH volume, `token_volume_raw` (uint256 string), and the
    /// `exit` sell ledger when bundle-watch followed it. [`bundle`](Self::bundle)
    /// remains the launch-cohort view. `include_balances` adds `held_now` to the
    /// 3 most recent clusters.
    pub async fn bundles(
        &self,
        address: &str,
        params: &BundleClustersParams,
    ) -> Result<BundleClustersResponse> {
        self.core
            .get(&format!("/rhc/tokens/{}/bundles", address), params)
            .await
    }

    /// Every stored KOL trade on one token, newest first
    /// (`GET /rhc/tokens/{address}/kol-trades`, BASIC+; `include_balances` PRO+).
    ///
    /// Keyset paged with `next_cursor` / exact `has_more`. Same tier depth as
    /// the KOL feed (BASIC: 5-minute delay, 20 rows). `include_balances` adds
    /// `balances.by_wallet`: `balanceOf(token)` per KOL address on the page from
    /// our node; a failed read is `unverified` with a `reason`, never a zero.
    pub async fn kol_trades(
        &self,
        address: &str,
        params: &TokenKolTradesParams,
    ) -> Result<TokenKolTradesResponse> {
        self.core
            .get(&format!("/rhc/tokens/{}/kol-trades", address), params)
            .await
    }

    /// Top traders of one token (`GET /rhc/tokens/{address}/top-traders`, PRO+).
    ///
    /// Lifetime per-trader performance, ranked, enriched with wallet reputation
    /// (win-rate, bot heuristic, KOL identity), dump-cluster membership and
    /// early-buyer rank.
    ///
    /// **`net_eth` is REALIZED flow (`sell − buy`), not PnL.** It does not value a
    /// trader's remaining bag, so a wallet that bought and still holds ranks
    /// **last**, not first. Use the wallet PnL endpoint for FIFO cost-basis PnL.
    ///
    /// 50 rows on PRO; ULTRA/BUSINESS raises the cap to 200.
    ///
    /// Returns raw JSON; for typed access deserialize it with
    /// `serde_json::from_value::<crate::types::TopTradersResponse>(value)`.
    pub async fn top_traders(
        &self,
        address: &str,
        params: &TopTradersParams,
    ) -> Result<serde_json::Value> {
        self.core
            .get(&format!("/rhc/tokens/{}/top-traders", address), params)
            .await
    }

    /// Poll a queued top-traders FIFO computation
    /// (`GET /rhc/fifo-jobs/{job_key}`, PRO+, key mode only).
    ///
    /// `job_key` is `fifo_job.job_key` from a [`top_traders`](Self::top_traders)
    /// answer with `fifo_status: "pending"` (opt in with
    /// `TopTradersParams { respond_async: Some(true), .. }`). One read, never
    /// queues work. Only `status == "ready"` (`complete`) carries rows;
    /// `pending` (HTTP 202, poll again after `retry_after_seconds`), `failed`,
    /// `expired` and `unknown` return `Ok` with empty `traders`. Accounts
    /// without the async FIFO outcome get an API error 404
    /// `fifo_async_not_enabled`.
    pub async fn fifo_job(&self, job_key: &str) -> Result<FifoJobResponse> {
        self.core
            .get(&format!("/rhc/fifo-jobs/{}", job_key), &())
            .await
    }

    /// Net buy/sell flow by trader cohort (`GET /rhc/tokens/{address}/flow`, PRO+).
    ///
    /// **Sign convention: `net_eth = sell − buy`.** A POSITIVE value means the
    /// cohort **distributed** (took ETH out); negative means it accumulated.
    ///
    /// Cohorts are mutually exclusive and assigned by a priority ladder:
    /// `kol` → `bot` → `dump_cluster` → `early_buyer` → `unprofiled` →
    /// `smart_money` → `retail`. `smart_money` is derived (win-rate ≥ 0.5 and net
    /// positive), and `unprofiled` is a real answer — that trader has not met the
    /// reputation thresholds. There is no `fresh_wallet` cohort: Robinhood Chain
    /// stores no wallet-level first-seen.
    ///
    /// Returns raw JSON; for typed access deserialize it with
    /// `serde_json::from_value::<crate::types::FlowResponse>(value)`.
    pub async fn flow(&self, address: &str, params: &FlowParams) -> Result<serde_json::Value> {
        self.core
            .get(&format!("/rhc/tokens/{}/flow", address), params)
            .await
    }

    /// Peak MC, drawdown and high-water curve
    /// (`GET /rhc/tokens/{address}/peak-history`, PRO+).
    ///
    /// Returns **two peaks, because they disagree**. `peak_mc_usd_recorded` is the
    /// stored high-water mark every other Robinhood Chain surface keys off
    /// (deployer runner-rate, the $40K graduation bar); it is sampled from write
    /// batches, so it can undercount an intra-batch spike.
    /// `peak_mc_usd_observed` is the max of 1-minute candle highs — trade-level
    /// truth, and always ≥ recorded.
    ///
    /// Candle history begins 2026-07-15, so check
    /// `observed_covers_full_history` before treating the observed figure as a
    /// lifetime maximum.
    pub async fn peak_history(
        &self,
        address: &str,
        params: &PeakHistoryParams,
    ) -> Result<serde_json::Value> {
        self.core
            .get(&format!("/rhc/tokens/{}/peak-history", address), params)
            .await
    }

    /// EVM-native risk, computed LIVE (`GET /rhc/tokens/{address}/risk`, PRO+).
    ///
    /// **Not a port of the Solana risk model.** EVM has no mint or freeze
    /// authority: across 300 random Robinhood Chain tokens only 2.3% even expose
    /// an owner function and 0% expose `mint` in their own bytecode, so an absent
    /// capability flag is the **norm**, not a safety signal.
    ///
    /// The discriminating signals are proxy upgradeability, LP custody and above
    /// all **sellability**, which is simulated at the chain head through the
    /// router and is never cached — whether a token can be sold changes the moment
    /// an owner flips a setting. Note `owner.model = "none"` (no owner function at
    /// all) is a different answer from `"renounced"`, and `lp_custody` is read only
    /// for uniswap-v2 pools (v3/v4 LP sits in an NFT and reports `"unknown"`).
    ///
    /// Returns raw JSON; for typed access deserialize it with
    /// `serde_json::from_value::<crate::types::TokenRiskResponse>(value)`.
    pub async fn risk(&self, address: &str) -> Result<serde_json::Value> {
        self.core
            .get(&format!("/rhc/tokens/{}/risk", address), &())
            .await
    }

    /// Exact holder set + concentration (`GET /rhc/tokens/{address}/holders`, PRO+).
    ///
    /// Balances are folded from ERC-20 `Transfer` logs — **not** derived from
    /// trades — and reconciled against on-chain `totalSupply()` at a pinned block.
    ///
    /// **Check `verified` first.** `false` means the reconstruction is incomplete
    /// for that token and `unverified_reason` says why. Concentration **excludes
    /// liquidity pools and burn addresses** from the circulating denominator (the
    /// largest holder is otherwise the token's own pool) and reports them as
    /// `pool_held_pct` / `burned_pct`. `balance` is a raw uint256 returned as a
    /// decimal **string**. Holder addresses may be ERC-4337 smart accounts, so
    /// `holder_count` is not a headcount of people.
    ///
    /// `holder_growth.{1h,24h,7d}` reports `entered` (first `Transfer` at-or-after
    /// the window's `cutoff_block`), `entered_still_holding`, `exited` (pre-existing
    /// holders whose last `Transfer` in the window left them at zero) and `net` ≈
    /// Δ `holder_count` — typed as [`crate::types::HolderGrowth`]:
    /// `serde_json::from_value::<Option<HolderGrowth>>(resp["holder_growth"].clone())`.
    /// A window is `null` only when the chain had no ingested trades in it; the
    /// object is `null` only if the growth read failed.
    ///
    /// Returns raw JSON; for typed access deserialize it with
    /// `serde_json::from_value::<crate::types::HoldersResponse>(value)`.
    pub async fn holders(
        &self,
        address: &str,
        params: &HoldersParams,
    ) -> Result<serde_json::Value> {
        self.core
            .get(&format!("/rhc/tokens/{}/holders", address), params)
            .await
    }

    /// Up to **50** tokens in ONE call (`POST /rhc/token/batch`, BASIC+).
    ///
    /// Set-based — three queries server-side regardless of batch size, not a
    /// fan-out of [`get`](Self::get). Each entry returns metadata, live
    /// price/MC/FDV/liquidity, peak MC, primary DEX and the deployer reputation
    /// block. Every REQUESTED address is echoed back, unknown ones as
    /// `found: false`, so positions line up with what you sent.
    ///
    /// Narrower than [`get`](Self::get) on purpose: it does NOT bundle
    /// buyer-quality (a per-token cohort computation) — use
    /// [`batch_buyer_quality`](Self::batch_buyer_quality) for that.
    ///
    /// Returns a 400 [`Error::Api`](crate::Error) when the list is empty, over
    /// 50, or contains a non-EVM address.
    ///
    /// ```no_run
    /// # async fn run(client: robinhood_chain::RobinhoodChain) -> Result<(), Box<dyn std::error::Error>> {
    /// let batch = client.tokens.batch(&["0xabc…".to_string(), "0xdef…".to_string()]).await?;
    /// println!("{}/{} found", batch.found, batch.requested);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn batch(&self, addresses: &[String]) -> Result<TokenBatchResponse> {
        let body = BatchAddressesRequest {
            addresses: addresses.to_vec(),
        };
        self.core.post("/rhc/token/batch", &body).await
    }

    /// Early-buyer quality for up to **20** tokens
    /// (`POST /rhc/tokens/batch/buyer-quality`, BASIC+).
    ///
    /// Batched [`buyer_quality`](Self::buyer_quality): the 0–100 read on each
    /// token's earliest distinct buyer cohort. Per-token failures degrade to an
    /// entry carrying `error` rather than failing the whole batch, so one
    /// unpriced token never costs you the other 19 results.
    ///
    /// ⚠️ The cap is **20**, deliberately lower than the Solana batch cap of 50:
    /// RHC buyer-quality is a per-token cohort computation (ordered early-buyer
    /// scan + bundle detection + alpha/cluster joins), not one set-based query,
    /// so 50 would mean ~200 round-trips behind a single request. The cap is
    /// echoed back as `max_addresses`, including on the 400.
    pub async fn batch_buyer_quality(
        &self,
        addresses: &[String],
    ) -> Result<BatchBuyerQualityResponse> {
        let body = BatchAddressesRequest {
            addresses: addresses.to_vec(),
        };
        self.core
            .post("/rhc/tokens/batch/buyer-quality", &body)
            .await
    }

    /// Token locks & vesting feed (`GET /rhc/tokens/locks`, PRO+).
    ///
    /// Newest lock / vesting contracts CREATED on Robinhood Chain across every
    /// catalogued locker family. Create-only: withdrawals are not tracked
    /// (`withdrawn` is `None`, `coverage.withdrawals_tracked == false`). LP
    /// locks are excluded unless `subject` is `lp` or `all`. Page back with
    /// `pagination.next_cursor` (preferred) and poll with `next_since`.
    pub async fn locks_feed(&self, params: &TokenLocksParams) -> Result<TokenLocksResponse> {
        self.core.get("/rhc/tokens/locks", params).await
    }

    /// Per-token lock summary (`GET /rhc/tokens/{address}/locks`, PRO+).
    ///
    /// Locked / deposited amounts, 7-day and 30-day unlocking amounts, the next
    /// unlock, and counts by family and kind; LP locks are counted apart.
    pub async fn locks(
        &self,
        address: &str,
        params: &TokenLockSummaryParams,
    ) -> Result<TokenLockSummaryResponse> {
        self.core
            .get(&format!("/rhc/tokens/{}/locks", address), params)
            .await
    }

    /// Upcoming unlock events (`GET /rhc/tokens/unlocks`, PRO+).
    ///
    /// Cliff / tranche / final releases inside the `within` window (default
    /// `7d`), sortable by soonest or largest. Token-subject locks only.
    pub async fn unlocks(&self, params: &TokenUnlocksParams) -> Result<TokenUnlocksResponse> {
        self.core.get("/rhc/tokens/unlocks", params).await
    }

    /// First buyers of a token, ranked, with still-holding status
    /// (`GET /rhc/tokens/{address}/early-buyers`, PRO+).
    ///
    /// Up to 20 buyers by first observed buy (daily sweep, see `computed_at`).
    /// `realized_eth` is a profit only where `position == "closed"`, and
    /// `still_holding` is exact only when `holdings_verified` is `Some(true)`.
    pub async fn early_buyers(
        &self,
        address: &str,
        params: &EarlyBuyersParams,
    ) -> Result<EarlyBuyersResponse> {
        self.core
            .get(&format!("/rhc/tokens/{}/early-buyers", address), params)
            .await
    }

    /// v0.16 — Exact Robinhood Chain sell quote per venue
    /// (`GET /rhc/tokens/{address}/sell-quote?amount=<raw>`): what a seller of
    /// `amount` raw units receives on each known venue, measured by simulating
    /// the venue's own sell call on our node on top of one pinned block
    /// `as_of_block`, in the quote token's raw units (`quote_address`, zero
    /// address = native ETH; `quote_decimals`).
    ///
    /// **NOT RELEASED: server flag `SELL_QUOTE_API` off -> HTTP 404
    /// `sell_quote_not_released`** (arrives as [`Error::Api`](crate::Error::Api)
    /// with `status == 404`). Tier PRO+ (provisional).
    ///
    /// A quote is a SNAPSHOT (`price_semantics: "snapshot_not_guaranteed"`):
    /// later state can differ and execution is not guaranteed. A number is
    /// served only when the venue's engine proved it for this exact amount;
    /// otherwise the venue is `status: "refused"` with one closed `reason` and
    /// every amount `None` (never 0 for unknown). The ETH and USD values
    /// are estimates from a price and never change `amount_out_raw`. Up to 5
    /// venues per request; `best_pool_by_quote` ranks only within one quote
    /// token. Any query parameter other than `amount` is a 400
    /// `unsupported_parameter`.
    pub async fn sell_quote(
        &self,
        address: &str,
        params: &RhcSellQuoteParams,
    ) -> Result<RhcSellQuoteResponse> {
        self.core
            .get(&format!("/rhc/tokens/{}/sell-quote", address), params)
            .await
    }
}
