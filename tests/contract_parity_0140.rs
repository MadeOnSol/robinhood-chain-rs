//! 0.14.0 contract parity: the 42 response fields the release gate refused
//! (monorepo contract 3cca59f14acf). Every new struct is deserialized from a
//! representative body, plus the ABSENT case (key left out) and the NULL case
//! (key present as null). Absent and null both read as `None`, never zero.

use robinhood_chain::types::*;
use serde_json::json;

fn data_contract_json() -> serde_json::Value {
    json!({
        "version": "rhc-trades.v1", "assembled_at": "2026-12-04T10:00:00Z",
        "source_as_of": null, "source_as_of_evidence": "unknown", "source_as_of_basis": "ingest_watermark",
        "source_cursor": {"position": 123, "unit": "block"},
        "ingest_watermark": {"source": "signal_recovery_checkpoints", "collector": "rhc-dex-stream", "stream": "swaps",
            "position": 120, "position_unit": "block", "position_time": null, "recorded_at": "2026-12-04T09:59:59Z",
            "recorded_age_seconds": 1, "semantics": "s", "fresh_within_seconds": 30,
            "writer_state": {"head_block": 125, "lag_blocks": 5, "binding": "received", "open_loss_owed_ranges": 0,
                "lowest_open_loss_owed_block": null}},
        "ingest_watermark_status": "measured", "ingest_watermark_evidence": "verified", "ingest_note": "n",
        "method": {"name": "rhc_trades", "version": null},
        "coverage": {"see": ["pair_status"]}, "evidence": {"rows": "verified", "completeness": "inferred"}
    })
}

#[test]
fn data_contract_present_absent_null() {
    let dc: RhcDataContract = serde_json::from_value(data_contract_json()).unwrap();
    assert_eq!(dc.version.as_deref(), Some("rhc-trades.v1"));
    assert!(dc.source_as_of.is_none());
    let wm = dc.ingest_watermark.unwrap();
    assert_eq!(wm.fresh_within_seconds, Some(30));
    let ws = wm.writer_state.unwrap();
    assert_eq!(ws.lag_blocks, Some(5));
    assert!(ws.lowest_open_loss_owed_block.is_none());
    assert_eq!(dc.source_cursor.unwrap().unit.as_deref(), Some("block"));
    assert!(dc.method.unwrap().version.is_none());
    assert_eq!(dc.evidence.unwrap().get("rows").map(String::as_str), Some("verified"));

    let empty: RhcDataContract = serde_json::from_value(json!({})).unwrap();
    assert!(empty.version.is_none() && empty.ingest_watermark.is_none() && empty.evidence.is_none());
    let nulls: RhcDataContract =
        serde_json::from_value(json!({"ingest_watermark": null, "source_cursor": null, "method": null})).unwrap();
    assert!(nulls.ingest_watermark.is_none() && nulls.source_cursor.is_none());
    let ws_null: RhcIngestWatermark = serde_json::from_value(json!({"writer_state": null})).unwrap();
    assert!(ws_null.writer_state.is_none());
}

#[test]
fn trades_quote_data_contract_exact_integers() {
    let base = json!({"block_number": 1, "block_time": "2026-12-04T00:00:00Z", "tx_hash": "0xh", "log_index": 0,
        "dex": "uniswap-v3", "pool": "0xp", "is_kol": false});
    let mut t = base.clone();
    t["quote"] = json!({"address": "0xw", "symbol": "WETH", "decimals": 18});
    t["quote_decimals"] = json!(18);
    let r: TradesResponse = serde_json::from_value(json!({
        "chain": "robinhood", "trades": [t, base.clone(), {
            "block_number": 2, "block_time": "2026-12-04T00:00:01Z", "tx_hash": "0xi", "log_index": 1,
            "dex": "uniswap-v2", "pool": "0xq", "is_kol": false, "quote": null, "quote_decimals": null}],
        "count": 3, "next_before": null,
        "data_contract": data_contract_json(),
        "exact_integers": {"applied": true, "fields": ["trades[].liquidity"], "unavailable": 0}
    }))
    .unwrap();
    let q = r.trades[0].quote.as_ref().unwrap();
    assert_eq!(q.symbol.as_deref(), Some("WETH"));
    assert_eq!(r.trades[0].quote_decimals, Some(18));
    assert!(r.trades[1].quote.is_none() && r.trades[1].quote_decimals.is_none()); // absent
    assert!(r.trades[2].quote.is_none() && r.trades[2].quote_decimals.is_none()); // null
    let m = r.exact_integers.unwrap();
    assert!(m.applied);
    assert_eq!(m.fields, vec!["trades[].liquidity".to_string()]);
    assert!(r.data_contract.is_some());

    let q2: RhcTradeQuote = serde_json::from_value(json!({"address": "0xt", "symbol": null, "decimals": null})).unwrap();
    assert!(q2.symbol.is_none() && q2.decimals.is_none());
    let old: TradesResponse = serde_json::from_value(json!({"chain": "robinhood", "trades": [], "count": 0})).unwrap();
    assert!(old.data_contract.is_none() && old.exact_integers.is_none());
}

#[test]
fn lp_event_active_share_reason() {
    let mk = |extra: serde_json::Value| {
        let mut e = json!({"event": "remove", "pool": "0xp", "dex": "uniswap-v3", "token_address": "0xt",
            "block_number": 1, "block_time": "2026-12-04T00:00:00Z", "tx_hash": "0xh", "log_index": 0});
        for (k, v) in extra.as_object().unwrap() {
            e[k] = v.clone();
        }
        json!({"chain": "robinhood", "events": [e], "count": 1, "has_more": false, "sells": 0, "net_eth": 0.0})
    };
    for (extra, want) in [
        (json!({"active_share_reason": "active_liquidity_unknown"}), Some("active_liquidity_unknown")),
        (json!({"active_share_reason": null}), None),
        (json!({}), None),
    ] {
        let r: Result<LpEventsResponse, _> = serde_json::from_value(mk(extra));
        match r {
            Ok(r) => assert_eq!(r.events[0].active_share_reason.as_deref(), want),
            Err(e) => panic!("lp event body did not deserialize: {e}"),
        }
    }
}

#[test]
fn token_project_and_exact_integers() {
    let p: RhcTokenProject = serde_json::from_value(json!({
        "name": "Tok", "symbol": null, "github": null, "website": "https://x.invalid", "twitter": null,
        "telegram": null, "discord": null, "description": null, "image_url": null,
        "source": "ipfs://meta", "observed_at": null, "created_on": null,
        "sources": {"website": {"source": "dexscreener", "path": "website", "observed_at": null}},
        "metadata": {"name": "Tok"}, "onchain_metadata": null,
        "additional_documents": [{"source": "ipfs://x", "metadata": null, "truncated": true}],
        "metadata_truncated": false,
        "website_check": {"status": "not_checked", "token": "0xt"}
    }))
    .unwrap();
    assert_eq!(p.name.as_deref(), Some("Tok"));
    assert!(p.symbol.is_none() && p.onchain_metadata.is_none());
    assert_eq!(p.sources.unwrap()["website"].source.as_deref(), Some("dexscreener"));
    let docs = p.additional_documents.unwrap();
    assert!(docs[0].metadata.is_none() && docs[0].truncated == Some(true));
    let wc = p.website_check.unwrap();
    assert_eq!(wc.status.as_deref(), Some("not_checked"));
    assert!(wc.source.is_none() && wc.observed_at.is_none()); // absent while not_checked
    let empty: RhcTokenProject = serde_json::from_value(json!({})).unwrap();
    assert!(empty.website_check.is_none() && empty.sources.is_none());
    let _: RhcTokenProjectSource = serde_json::from_value(json!({})).unwrap();
    let _: RhcTokenProjectDocument = serde_json::from_value(json!({"metadata": null})).unwrap();
    let _: RhcWebsiteCheck = serde_json::from_value(json!({})).unwrap();
    let _: ExactIntegersMarker = serde_json::from_value(json!({"applied": true, "fields": [], "unavailable": 2})).unwrap();
}

#[test]
fn candles_gap_fill_and_open_bucket_start() {
    let r: CandlesResponse = serde_json::from_value(json!({
        "chain": "robinhood", "token_address": "0xt", "timeframe": "1m", "candles": [], "count": 0,
        "gap_fill": "none", "open_bucket_start": "2026-12-04T10:00:00Z"
    }))
    .unwrap();
    assert_eq!(r.gap_fill.as_deref(), Some("none"));
    assert_eq!(r.open_bucket_start.as_deref(), Some("2026-12-04T10:00:00Z"));
    let old: CandlesResponse = serde_json::from_value(json!({
        "chain": "robinhood", "token_address": "0xt", "timeframe": "1m", "candles": [], "count": 0}))
    .unwrap();
    assert!(old.gap_fill.is_none() && old.open_bucket_start.is_none());
}

fn tax_side(extra: serde_json::Value) -> serde_json::Value {
    let mut s = json!({"status": "unknown", "tax_bps": null, "basis": null, "declared": null, "conflict": null,
        "amount_in_raw": null, "amount_received_raw": null, "estimated_weth_raw": null, "route_fee_bps": null,
        "route_fee_source": null, "reason": "no_route"});
    for (k, v) in extra.as_object().unwrap() {
        s[k] = v.clone();
    }
    s
}

#[test]
fn risk_taxes_present_absent_null() {
    let measured = tax_side(json!({"status": "measured", "tax_bps": 300, "basis": "simulated",
        "declared": {"tax_bps": 300, "contract": "0xt", "helper": null, "block": 9},
        "amount_in_raw": "1000000000000000000000", "route_fee_bps": 25,
        "route_fee_source": {"kind": "uniswap_v4_hook", "address": "0xhook"}, "reason": null,
        "wallet_scope": "synthetic_fresh_wallet"}));
    let conflicted = tax_side(json!({"conflict": {"simulated_tax_bps": 500, "declared_tax_bps": 300}}));
    let r: TokenRiskResponse = serde_json::from_value(json!({
        "chain": "robinhood", "token_address": "0xt", "buy_tax_bps": 300, "sell_tax_bps": null,
        "taxes": {"status": "unknown", "buy_tax_bps": 300, "sell_tax_bps": null, "venue": "uniswap-v4", "pool": "0xp",
            "block": 9, "method": "eth_simulateV1_router_swap", "buy": measured, "sell": conflicted, "reason": null}
    }))
    .unwrap();
    assert_eq!(r.buy_tax_bps, Some(300));
    assert!(r.sell_tax_bps.is_none());
    let t = r.taxes.unwrap();
    assert_eq!(t.buy.tax_bps, Some(300));
    assert_eq!(t.buy.declared.as_ref().unwrap().tax_bps, 300);
    assert!(t.buy.declared.as_ref().unwrap().helper.is_none());
    assert_eq!(t.buy.route_fee_source.as_ref().unwrap().kind, "uniswap_v4_hook");
    assert_eq!(t.buy.wallet_scope.as_deref(), Some("synthetic_fresh_wallet"));
    assert!(t.sell.tax_bps.is_none() && t.sell.wallet_scope.is_none());
    assert_eq!(t.sell.conflict.as_ref().unwrap().simulated_tax_bps, 500);

    // Flag off: the three keys are absent.
    let off: TokenRiskResponse = serde_json::from_value(json!({"chain": "robinhood", "token_address": "0xt"})).unwrap();
    assert!(off.taxes.is_none() && off.buy_tax_bps.is_none() && off.sell_tax_bps.is_none());
    let _: RhcTaxDeclared = serde_json::from_value(json!({"tax_bps": 1, "contract": "0xt", "helper": "0xh", "block": 1})).unwrap();
    let _: RhcTaxConflict = serde_json::from_value(json!({"simulated_tax_bps": 1, "declared_tax_bps": 2})).unwrap();
    let _: RhcRouteFeeSource = serde_json::from_value(json!({"kind": "launchpad_fee", "address": "0xc"})).unwrap();
    let _: RhcTaxSide = serde_json::from_value(tax_side(json!({}))).unwrap();
}

#[test]
fn top_traders_data_contract() {
    let r: TopTradersResponse = serde_json::from_value(json!({
        "chain": "robinhood", "token_address": "0xt", "traders": [], "count": 0, "limit": 50, "offset": 0, "has_more": false,
        "data_contract": {"version": "rhc-top-traders.v1", "assembled_at": "2026-12-04T10:00:00Z", "source_as_of": null,
            "source_as_of_evidence": "unknown",
            "ranking": {"method": "net_eth_flow", "source": "rhc_wallet_token_stats", "source_cursor": null,
                "source_cursor_evidence": "unknown", "evidence": "inferred"},
            "fifo": {"method": "fifo_chain_order", "method_version": 2, "source": "rhc_trades", "window": "token_stored_history", "status": "ok"},
            "coverage": {"attributed_only": true, "attribution_complete_from": null},
            "holdings": {"evidence": "unknown", "note": "n"}}
    }))
    .unwrap();
    let dc = r.data_contract.unwrap();
    assert!(dc.source_as_of.is_none());
    assert!(dc.ranking.unwrap().source_cursor.is_none());
    assert_eq!(dc.fifo.unwrap().method_version, Some(2));
    assert!(dc.coverage.unwrap().attribution_complete_from.is_none());
    assert_eq!(dc.holdings.unwrap().evidence.as_deref(), Some("unknown"));
    let _: RhcTopTradersDataContract = serde_json::from_value(json!({})).unwrap();
    let _: RhcTopTradersRankingContract = serde_json::from_value(json!({"source_cursor": null})).unwrap();
    let _: RhcTopTradersFifoContract = serde_json::from_value(json!({})).unwrap();
    let _: RhcTopTradersCoverageContract = serde_json::from_value(json!({"attribution_complete_from": null})).unwrap();
    let _: RhcTopTradersHoldingsContract = serde_json::from_value(json!({})).unwrap();
}

#[test]
fn wallet_pnl_scope_fields_and_query() {
    let q = serde_json::to_value(WalletPnlParams { scope: Some(WalletPnlScope::Recent) }).unwrap();
    assert_eq!(q, json!({"scope": "recent"}));
    assert_eq!(serde_json::to_value(WalletPnlParams::default()).unwrap(), json!({}));

    let base = json!({"chain": "robinhood", "address": "0xw", "window_days": 90,
        "summary": {"realized_eth": 0.0, "unrealized_eth": 0.0, "total_pnl_eth": 0.0, "total_bought_eth": 0.0,
            "total_sold_eth": 0.0, "wins": 0, "losses": 0, "win_rate": null, "profit_factor": null,
            "avg_hold_minutes": null, "median_hold_minutes": null, "max_drawdown_eth": 0.0,
            "open_positions_count": 0, "closed_positions_count": 0, "total_tokens_traded": 0,
            "best_realized": null, "worst_realized": null},
        "notes": {"denomination": "ETH", "cost_basis_observable_from": "2026-07-18", "data_through": null,
            "trades_seen": 0, "trades_analyzed": 0, "trades_unattributed": 0, "trades_unsized": 0,
            "partial": false, "partial_reason": ""}});
    let mut recent = base.clone();
    for (k, v) in json!({"scope": "recent_trades", "trades_used": 10000, "trade_cap": 10000, "from": null, "to": null,
        "covers_full_window": false, "truncated_by": "trade_cap", "completeness": "incomplete",
        "incomplete_reasons": ["scope_recent"], "data_contract": {"version": "rhc-wallet-pnl.v1"}})
    .as_object()
    .unwrap()
    {
        recent[k] = v.clone();
    }
    let r: WalletPnlResponse = serde_json::from_value(recent).expect("pnl body (summary/notes shape) must deserialize");
    assert_eq!(r.trade_cap, Some(10000));
    assert_eq!(r.truncated_by.as_deref(), Some("trade_cap"));
    assert!(r.from.is_none() && r.to.is_none()); // null
    assert_eq!(r.covers_full_window, Some(false));
    assert_eq!(r.incomplete_reasons.unwrap(), vec!["scope_recent".to_string()]);
    assert!(r.data_contract.is_some());

    let full: WalletPnlResponse = serde_json::from_value(base).unwrap(); // absent
    assert!(full.scope.is_none() && full.trade_cap.is_none() && full.truncated_by.is_none());
    assert!(full.incomplete_reasons.is_none() && full.data_contract.is_none());
}

#[test]
fn deployer_hunter_v2_fields() {
    let v1_row = json!({"deployer_address": "0xd", "tokens_deployed": 3, "graduated": 0, "graduation_rate": 0.0,
        "runners": 0, "runner_rate": 0.0, "best_peak_mc_usd": null, "launchpads": [], "first_deploy_at": null,
        "last_deploy_at": null, "tier": "neutral"});
    let mut v2_row = v1_row.clone();
    for (k, v) in json!({"rule_version": "v2.0", "resolved_launches": 4, "organic_runners": 1, "recent_rate": 0.25,
        "lifetime_rate": 0.2, "recent_resolved": 4, "recent_organic": 1,
        "recent_results": [{"token": "0xt", "organic": null, "peak_mc_usd": null, "survived_1h": true}],
        "survival_1h_rate": null, "survival_sample": 4, "independent_traders_median": 12.5,
        "manipulation_status": null, "manipulation_confidence": null, "confidence": "low",
        "unsafe_recent_share": 0.0, "cohort_7777_share": null, "instant_bundled_share": null, "history_days": 2.5,
        "coverage": null, "computed_at": "2026-12-04T00:00:00Z", "tier_reasons": null})
    .as_object()
    .unwrap()
    {
        v2_row[k] = v.clone();
    }
    let lb: DeployerLeaderboardResponse = serde_json::from_value(json!({
        "chain": "robinhood", "deployers": [v2_row, v1_row], "rule_version": "v2.0", "sort": "recent_rate",
        "sort_requested": "runner_rate", "sort_note": "mapped", "total": 2, "limit": 20, "offset": 0, "has_more": false
    }))
    .unwrap();
    let r0 = &lb.deployers[0];
    assert_eq!(r0.resolved_launches, Some(4));
    assert!(r0.survival_1h_rate.is_none() && r0.cohort_7777_share.is_none() && r0.tier_reasons.is_none());
    assert_eq!(r0.recent_results.as_ref().unwrap()[0].survived_1h, Some(true));
    assert!(r0.recent_results.as_ref().unwrap()[0].organic.is_none());
    assert!(lb.deployers[1].rule_version.is_none() && lb.deployers[1].recent_results.is_none());
    assert_eq!(lb.sort_requested.as_deref(), Some("runner_rate"));
    let lb_v1: DeployerLeaderboardResponse = serde_json::from_value(json!({
        "chain": "robinhood", "deployers": [], "total": 0, "limit": 20, "offset": 0, "has_more": false})).unwrap();
    assert!(lb_v1.sort_note.is_none() && lb_v1.sort.is_none());
    let _: RhcDeployerRecentResult = serde_json::from_value(json!({})).unwrap();

    let q = serde_json::to_value(DeployerLeaderboardParams {
        sort: Some(DeployerLeaderboardSort::Survival1hRate),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(q, json!({"sort": "survival_1h_rate"}));
    assert_eq!(DeployerLeaderboardSort::IndependentTradersMedian.as_str(), "independent_traders_median");
    assert_eq!(
        serde_json::to_value(DeployerLeaderboardSort::IndependentTradersMedian).unwrap(),
        json!("independent_traders_median")
    );

    let stats_base = json!({"chain": "robinhood", "total_deployers": 1, "total_tokens": 1, "reputable_deployers": 0,
        "by_tier": {}, "spam_token_share": null, "alerts_24h": 0, "alerts_7d": 0, "tier_rules": {},
        "graduation_definition": "g", "runner_definition": "r"});
    let mut stats_v2 = stats_base.clone();
    stats_v2["rule_version"] = json!("v2.0");
    stats_v2["organic_runner_definition"] = json!("durable organic runner");
    let s: DeployerStatsResponse = serde_json::from_value(stats_v2).unwrap();
    assert_eq!(s.organic_runner_definition.as_deref(), Some("durable organic runner"));
    let s1: DeployerStatsResponse = serde_json::from_value(stats_base).unwrap();
    assert!(s1.organic_runner_definition.is_none());

    let alert = |extra: serde_json::Value| {
        let mut a = json!({"id": "1", "deployer_address": "0xd", "alert_type": "new_deploy", "priority": "high",
            "is_active": true, "created_at": "2026-12-04T00:00:00Z"});
        for (k, v) in extra.as_object().unwrap() {
            a[k] = v.clone();
        }
        json!({"chain": "robinhood", "alerts": [a], "limit": 50, "offset": 0, "tradability_filter": "liquidity_usd >= $100"})
    };
    let v2: DeployerAlertsResponse = serde_json::from_value(alert(json!({
        "deployer_reputation": {"tier": "good", "rule_version": "v2.0", "resolved_launches": 5, "organic_runners": 2,
            "recent_rate": 0.4, "survival_1h_rate": null, "survival_sample": 5, "manipulation_status": "none", "confidence": null},
        "token_outcome": {"rule_version": "v2.0", "launched_at": null, "detected_at": "2026-12-04T00:00:01Z",
            "detected_mc_usd": 5000.0, "detection_delay_s": 1, "resolved": false, "reached_100k": null,
            "durable_runner": null, "organic_runner": null, "independent_traders": 3, "survived_1h": null,
            "risk_status": "unknown", "manipulation_flags": [], "manipulation_confidence": null, "confidence": "low"}
    })))
    .unwrap();
    let rep = v2.alerts[0].deployer_reputation.as_ref().unwrap();
    assert_eq!(rep.tier.as_deref(), Some("good"));
    assert!(rep.survival_1h_rate.is_none() && rep.confidence.is_none());
    let out = v2.alerts[0].token_outcome.as_ref().unwrap();
    assert!(out.reached_100k.is_none());
    assert!(out.manipulation_flags.as_ref().unwrap().is_empty());
    let nulls: DeployerAlertsResponse =
        serde_json::from_value(alert(json!({"deployer_reputation": null, "token_outcome": null}))).unwrap();
    assert!(nulls.alerts[0].deployer_reputation.is_none() && nulls.alerts[0].token_outcome.is_none());
    let v1: DeployerAlertsResponse = serde_json::from_value(alert(json!({}))).unwrap();
    assert!(v1.alerts[0].deployer_reputation.is_none() && v1.alerts[0].token_outcome.is_none());
    let _: RhcDeployerV2Reputation = serde_json::from_value(json!({})).unwrap();
    let _: RhcDeployerTokenOutcome = serde_json::from_value(json!({})).unwrap();
}

#[test]
fn holders_data_contract() {
    let base = json!({"chain": "robinhood", "token_address": "0xt", "verified": true, "holders": [], "count": 0, "has_more": false});
    let mut with = base.clone();
    with["data_contract"] = json!({"version": "rhc-holders.v1", "source_cursor": {"position": 9, "unit": "block"}});
    match serde_json::from_value::<HoldersResponse>(with) {
        Ok(h) => assert_eq!(h.data_contract.unwrap().version.as_deref(), Some("rhc-holders.v1")),
        Err(e) => panic!("holders body did not deserialize: {e}"),
    }
    let mut null = base.clone();
    null["data_contract"] = json!(null);
    let h: HoldersResponse = serde_json::from_value(null).unwrap();
    assert!(h.data_contract.is_none());
    let h0: HoldersResponse = serde_json::from_value(base).unwrap();
    assert!(h0.data_contract.is_none());
}
