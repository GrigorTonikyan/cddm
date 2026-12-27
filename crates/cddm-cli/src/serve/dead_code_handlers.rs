#![forbid(unsafe_code)]

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use cddm_core::dead_code::{DeadCodeConfig, run_dead_code_detection};
use cddm_core::{DeadCodeGate, PolicyEngine, apply_dead_code_gate};
use serde_json::json;

use super::types::{AppState, DeadCodePruneRequest, DeadCodeScanRequest};

/// Handler for POST /api/dead-code/prune: executes safe dead clone cluster pruning.
pub async fn dead_code_prune_handler(
    State(_state): State<AppState>,
    Json(payload): Json<DeadCodePruneRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    tracing::info!(
        directory = ?payload.directory,
        dry_run = ?payload.dry_run,
        safe_only = ?payload.safe_only,
        threshold = ?payload.threshold,
        "Received REST request for dead code prune"
    );

    let config = cddm_core::dead_code::DeadClonePruneConfig {
        directory: payload.directory.unwrap_or_else(|| ".".to_string()),
        min_tokens: payload.min_tokens.unwrap_or(30),
        dry_run: payload.dry_run.unwrap_or(false),
        safe_only: payload.safe_only.unwrap_or(true),
        confidence_threshold: payload.threshold.unwrap_or(0.90),
        item_ids: payload.item_ids,
        languages: payload.languages,
        ignore: payload.ignore,
    };

    let result = cddm_core::dead_code::prune_dead_clone_clusters(config)
        .await
        .map_err(|err| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": format!("Dead clone pruning failed: {err}") })),
            )
        })?;

    Ok((StatusCode::OK, Json(result)))
}

/// Handler for POST /api/dead-code/scan: performs on-demand polyglot dead code analysis.
pub async fn dead_code_scan_handler(
    State(_state): State<AppState>,

    Json(payload): Json<DeadCodeScanRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    tracing::info!(
        directory = ?payload.directory,
        min_tokens = ?payload.min_tokens,
        "Received REST request for dead code scan"
    );

    let directory = payload.directory.unwrap_or_else(|| ".".to_string());
    let engine = PolicyEngine::discover(std::path::Path::new(&directory), None);
    let gate = DeadCodeGate::resolve(
        payload.fail_on_findings.unwrap_or(false),
        payload.max_items,
        engine.config().dead_code.as_ref(),
    );

    let config = DeadCodeConfig {
        directory,
        min_tokens: payload.min_tokens.unwrap_or(30),
        static_only: payload.static_only.unwrap_or(false),
        report_path: payload.report_path,
        report_content: payload.report_content,
        languages: payload.languages,
        ignore: payload.ignore,
        include_ignored: payload.include_ignored,
        cddmignore_path: None,
    };

    let mut summary = run_dead_code_detection(config).await.map_err(|err| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("Dead code detection failed: {err}") })),
        )
    })?;

    if let Some(ref gate_spec) = gate {
        apply_dead_code_gate(&mut summary, gate_spec);
    }

    Ok((StatusCode::OK, Json(summary)))
}

/// Handler for GET /api/dead-code: runs dead code scan on current workspace.
pub async fn dead_code_get_handler(
    State(_state): State<AppState>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    let config = DeadCodeConfig {
        directory: ".".to_string(),
        min_tokens: 30,
        static_only: false,
        ..Default::default()
    };

    let mut summary = run_dead_code_detection(config).await.map_err(|err| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("Dead code analysis failed: {err}") })),
        )
    })?;

    let engine = PolicyEngine::discover(std::path::Path::new("."), None);
    if let Some(gate_spec) = DeadCodeGate::resolve(false, None, engine.config().dead_code.as_ref())
    {
        apply_dead_code_gate(&mut summary, &gate_spec);
    }

    Ok((StatusCode::OK, Json(summary)))
}

/// Handler for GET /api/dead-code/reachability: retrieves cross-package reachability graph.
pub async fn dead_code_reachability_handler(
    State(_state): State<AppState>,
) -> Result<impl IntoResponse, (StatusCode, Json<serde_json::Value>)> {
    let config = DeadCodeConfig {
        directory: ".".to_string(),
        min_tokens: 30,
        static_only: false,
        ..Default::default()
    };

    let summary = run_dead_code_detection(config).await.map_err(|err| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("Reachability analysis failed: {err}") })),
        )
    })?;

    let reachability = summary.reachability_summary.unwrap_or_default();
    Ok((StatusCode::OK, Json(reachability)))
}
