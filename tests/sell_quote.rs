//! Wire-shape tests for `GET /rhc/tokens/{address}/sell-quote` (contract `sell-quote.v1`):
//! an ok venue and a refused venue (every amount null, never 0).

use robinhood_chain::types::*;
use serde_json::json;

#[test]
fn params_serialize_amount_only() {
    let p = RhcSellQuoteParams { amount: "1000000".into() };
    assert_eq!(serde_json::to_value(&p).unwrap(), json!({ "amount": "1000000" }));
}

#[test]
fn ok_and_refused_venues_deserialize() {
    let r: RhcSellQuoteResponse = serde_json::from_value(json!({
        "contract": "sell-quote.v1", "chain": "robinhood", "address": "0xabc",
        "status": "ok", "reason": null, "reason_detail": null, "retryable": false,
        "amount_in_raw": "1000000", "token_decimals": 18,
        "price_semantics": "snapshot_not_guaranteed",
        "best_pool_by_quote": { "0x0000000000000000000000000000000000000000": "P1" },
        "quotes": [
            { "venue_model": "uniswap-v3", "pool": "P1", "status": "ok", "reason": null,
              "reason_detail": null, "retryable": false,
              "quote_address": "0x0000000000000000000000000000000000000000", "quote_decimals": 9,
              "amount_out_raw": "18446744073709551615", "gross_out_raw": "18446744073709551615",
              "fees": { "protocol": "100" }, "amount_out_eth_estimate": 1.5,
              "amount_out_usd_estimate": 300.0, "estimate_status": "ok", "age_ms": 120,
              "price_semantics": "snapshot_not_guaranteed",
              "as_of_block": 100, "head_block": 101, "blocks_behind_head": 1 },
            { "venue_model": "uniswap-v2", "pool": "P2", "status": "refused", "reason": "block_unavailable",
              "reason_detail": null, "retryable": true, "quote_address": null, "quote_decimals": null,
              "amount_out_raw": null, "gross_out_raw": null, "fees": null,
              "amount_out_eth_estimate": null, "amount_out_usd_estimate": null, "estimate_status": null,
              "age_ms": null, "price_semantics": "snapshot_not_guaranteed",
              "as_of_block": null, "head_block": null, "blocks_behind_head": null }
        ]
    }))
    .unwrap();
    assert_eq!(r.quotes.len(), 2);
    assert_eq!(r.quotes[0].amount_out_raw.as_deref(), Some("18446744073709551615"));
    assert_eq!(r.quotes[0].as_of_block, Some(100));
    assert!(r.quotes[1].amount_out_raw.is_none());
    assert_eq!(r.quotes[1].reason.as_deref(), Some("block_unavailable"));
    assert_eq!(r.best_pool_by_quote.len(), 1);
}
