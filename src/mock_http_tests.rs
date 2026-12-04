//! Public-method tests over real HTTP against a local mock server (#1749):
//! bundle-share completeness, the stonkbrokers-vesting lock family and the
//! async top-traders FIFO job. Bodies are shaped after the OpenAPI response
//! schemas (live keyed spec, 2026-12-04).

use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use crate::types::*;
use crate::error::RobinhoodChainError;
use crate::RobinhoodChain;

/// Serve `responses` in order (one per connection) and return the request
/// lines ("GET /path?query HTTP/1.1") that were received.
async fn serve(
    responses: Vec<(u16, serde_json::Value)>,
) -> (String, tokio::task::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/api/v1", listener.local_addr().unwrap());
    let handle = tokio::spawn(async move {
        let mut seen = Vec::new();
        for (status, body) in responses {
            let (mut sock, _) = listener.accept().await.unwrap();
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = sock.read(&mut chunk).await.unwrap();
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&chunk[..n]);
            }
            let head = String::from_utf8_lossy(&buf).to_string();
            seen.push(head.lines().next().unwrap_or_default().to_string());
            let payload = body.to_string();
            let resp = format!(
                "HTTP/1.1 {} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                status,
                payload.len(),
                payload
            );
            sock.write_all(resp.as_bytes()).await.unwrap();
            sock.shutdown().await.ok();
        }
        seen
    });
    (base, handle)
}

const TOKEN: &str = "0xabababababababababababababababababababab";
const JOB: &str = "rfj1_0123456789abcdef0123456789abcdef";

#[tokio::test]
async fn bundle_share_exposes_clusters_complete_and_limit() {
    let truncated = json!({
        "chain": "robinhood", "token_address": TOKEN, "window": "24h", "min_wallets": 3,
        "bundled_pct_of_supply_now": null, "bundled_pct_basis": "same_block_heuristic",
        "strict_bundle_pct_of_supply_now": null,
        "strict_bundle": {"status": "not_supported", "incomplete_reason": "not_supported_on_chain"},
        "scope": "launch_and_clusters", "clusters_status": "ok",
        "clusters_complete": false, "clusters_limit": 200,
        "wallets": {"total": 900, "launch_cohort_wallets": 5, "cluster_wallets": 895, "overlap": 0,
                    "clusters_counted": 200, "verified": 0, "holding": 0, "max": 1000},
        "held_now": {"source": "rhc_node_balanceOf_latest", "checked_at": null, "wallets": 900,
                     "verified_wallets": 0, "holding_wallets": 0, "complete": false,
                     "incomplete_reason": "clusters_truncated", "tokens_held_raw": null,
                     "tokens_held": null, "held_pct_of_supply": null, "supply_basis": null},
        "as_of": "2026-12-04T10:00:00Z", "note": "n"
    });
    let complete = json!({
        "chain": "robinhood", "token_address": TOKEN, "bundled_pct_of_supply_now": 0.125,
        "scope": "launch_and_clusters", "clusters_status": "ok",
        "clusters_complete": true, "clusters_limit": 200
    });
    let (base, server) = serve(vec![(200, truncated), (200, complete)]).await;
    let c = RobinhoodChain::with_base_url("msk_test", &base);
    let params = BundleShareParams { window: Some(BundleWindow::H24), min_wallets: Some(3) };
    let r = c.tokens.bundle_share(TOKEN, &params).await.unwrap();
    assert_eq!(r.clusters_complete, Some(false));
    assert_eq!(r.clusters_limit, Some(200));
    assert!(r.bundled_pct_of_supply_now.is_none());
    assert_eq!(r.bundled_pct_basis.as_deref(), Some("same_block_heuristic"));
    assert!(r.strict_bundle_pct_of_supply_now.is_none());
    assert_eq!(
        r.held_now.unwrap().incomplete_reason.as_deref(),
        Some("clusters_truncated")
    );
    let r2 = c.tokens.bundle_share(TOKEN, &Default::default()).await.unwrap();
    assert_eq!(r2.clusters_complete, Some(true));
    assert_eq!(r2.bundled_pct_of_supply_now, Some(0.125));
    let seen = server.await.unwrap();
    assert_eq!(
        seen[0],
        format!("GET /api/v1/rhc/tokens/{}/bundle-share?window=24h&min_wallets=3 HTTP/1.1", TOKEN)
    );
    assert_eq!(seen[1], format!("GET /api/v1/rhc/tokens/{}/bundle-share HTTP/1.1", TOKEN));
}

#[tokio::test]
async fn locks_feed_filters_and_returns_stonkbrokers_vesting() {
    let body = json!({
        "chain": "robinhood",
        "locks": [{
            "lock_id": "0xfeed:7", "locker": "0x2b4ad79da7bd3bf340bbd2ad2039b149214e9aa9",
            "locker_name": "StonkBrokers Safety Deposit Box",
            "provider": {"id": "stonkbrokers", "name": "StonkBrokers Safety Deposit Box", "identity": "verified",
                         "website_url": "https://www.stonkbrokers.cash/locker", "lock_url": null},
            "family": "stonkbrokers-vesting", "family_name": "StonkBrokers Safety Deposit Box (vesting)",
            "kind": "vesting", "subject": "token",
            "token_address": TOKEN, "sender": "0x1", "recipient": "0x2",
            "amount_raw": "1000000000000000000000", "status": "active",
            "tx_hash": "0xfeed", "log_index": 7, "block_number": 1, "created_at": "2026-12-01T00:00:00Z"
        }],
        "pagination": {"limit": 50, "count": 1, "has_more": false, "next_cursor": null, "next_since": null}
    });
    let (base, server) = serve(vec![(200, body)]).await;
    let c = RobinhoodChain::with_base_url("msk_test", &base);
    let params = TokenLocksParams { family: Some("stonkbrokers-vesting".into()), ..Default::default() };
    let r = c.tokens.locks_feed(&params).await.unwrap();
    assert_eq!(r.locks[0].family, "stonkbrokers-vesting");
    assert_eq!(r.locks[0].kind, "vesting");
    assert_eq!(r.locks[0].provider.as_ref().unwrap().id.as_deref(), Some("stonkbrokers"));
    let seen = server.await.unwrap();
    assert_eq!(seen[0], "GET /api/v1/rhc/tokens/locks?family=stonkbrokers-vesting HTTP/1.1");
}

#[tokio::test]
async fn top_traders_async_opt_in_and_fifo_job_poll() {
    let pending_tt = json!({
        "chain": "robinhood", "token_address": TOKEN,
        "traders": [{"trader_eoa": "0xcd", "net_eth": 1.0, "fifo": null, "pnl_coverage": "unavailable",
                     "cost_basis_evidence": "unknown", "holding_evidence": "unknown"}],
        "count": 1, "limit": 50, "offset": 0, "has_more": false, "ranking_metric": "net_eth_flow",
        "cost_method": "fifo", "fifo_status": "pending", "fifo_source": null, "fifo_as_of": null,
        "fifo_job": {"job_key": JOB, "status": "pending", "requested_at": "2026-12-04T10:00:00Z",
                     "completed_at": null, "expires_at": null, "retry_after_seconds": 5},
        "async_status": "applied"
    });
    let base_job = json!({"chain": "robinhood", "job_key": JOB, "requested_at": "2026-12-04T10:00:00Z", "fifo_method_version": 1});
    let mut pending = base_job.clone();
    pending.as_object_mut().unwrap().extend(json!({"status": "pending", "complete": false, "completed_at": null,
        "expires_at": null, "retry_after_seconds": 5, "fifo_as_of": null, "traders": [], "count": 0}).as_object().unwrap().clone());
    let mut ready = base_job.clone();
    ready.as_object_mut().unwrap().extend(json!({"status": "ready", "complete": true,
        "completed_at": "2026-12-04T10:00:07Z", "expires_at": "2026-12-04T10:10:07Z", "retry_after_seconds": null,
        "fifo_as_of": "2026-12-04T10:00:07Z", "count": 1,
        "traders": [{"trader_eoa": "0xcd", "fifo": {"realized_pnl_eth": 1.25, "roi": 0.5, "cost_basis_matched_eth": 2.5,
            "bought_eth": 2.5, "sold_eth": 3.75, "unmatched_sell_tokens": 0, "cost_basis_complete": true,
            "fifo_open_tokens": 0, "open_cost_basis_eth": 0, "sized_trades": 4, "unpriced_trades": 0, "unsized_trades": 0}}]
    }).as_object().unwrap().clone());
    let not_enabled = json!({"error": "async FIFO outcome not enabled", "code": "fifo_async_not_enabled"});
    let (base, server) = serve(vec![(200, pending_tt), (202, pending), (200, ready), (404, not_enabled)]).await;
    let c = RobinhoodChain::with_base_url("msk_test", &base);

    let params = TopTradersParams { limit: Some(50), respond_async: Some(true), ..Default::default() };
    let v = c.tokens.top_traders(TOKEN, &params).await.unwrap();
    let tt: TopTradersResponse = serde_json::from_value(v).unwrap();
    assert_eq!(tt.fifo_status.as_deref(), Some("pending"));
    assert_eq!(tt.async_status.as_deref(), Some("applied"));
    assert_eq!(tt.ranking_metric.as_deref(), Some("net_eth_flow"));
    assert!(tt.traders[0].fifo.is_none());
    assert_eq!(tt.traders[0].cost_basis_evidence.as_deref(), Some("unknown"));
    let job = tt.fifo_job.unwrap();
    assert_eq!(job.job_key, JOB);
    assert_eq!(job.retry_after_seconds, Some(5));

    let p = c.tokens.fifo_job(&job.job_key).await.unwrap();
    assert_eq!(p.status, "pending");
    assert!(!p.complete);
    assert!(p.traders.is_empty());
    let r = c.tokens.fifo_job(JOB).await.unwrap();
    assert_eq!(r.status, "ready");
    assert!(r.complete);
    assert_eq!(r.traders[0].fifo.realized_pnl_eth, 1.25);
    match c.tokens.fifo_job(JOB).await {
        Err(RobinhoodChainError::Api { status, .. }) => assert_eq!(status, 404),
        other => panic!("expected 404 API error, got {other:?}"),
    }

    let seen = server.await.unwrap();
    assert_eq!(seen[0], format!("GET /api/v1/rhc/tokens/{}/top-traders?limit=50&async=true HTTP/1.1", TOKEN));
    assert_eq!(seen[1], format!("GET /api/v1/rhc/fifo-jobs/{} HTTP/1.1", JOB));
}
