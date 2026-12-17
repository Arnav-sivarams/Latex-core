//! Admin-only resolution of the hidden trace id stamped into every compiled PDF.
//!
//! The id is the snapshot id of the exact source, so an administrator can go from a PDF to the
//! papers and accounts that used that source and download the exact TeX files for review.
use super::{
    AppState, BlobStore, HeaderMap, IntoResponse, Json, Path, Response, State, StatusCode,
    WorkspaceManifestV1, admin_session, build_source_archive, error, header, v2_error,
};
use core_types::SnapshotId;

fn parse_token(token: &str) -> Result<SnapshotId, Response> {
    compiler::parse_pdf_trace_token(token).ok_or_else(|| {
        error(
            StatusCode::BAD_REQUEST,
            "Enter the 64-character trace id from the PDF (LatexCoreTrace-…)",
        )
    })
}

pub async fn lookup(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Response {
    let actor = match admin_session(&state, &headers).await {
        Ok(value) => value,
        Err(response) => return response,
    };
    let snapshot = match parse_token(&token) {
        Ok(value) => value,
        Err(response) => return response,
    };
    match state.v2.pdf_trace(snapshot).await {
        Ok(record) => {
            tracing::info!(
                actor = %actor.user_id(),
                snapshot = %snapshot,
                matches = record.matches.len(),
                "admin resolved PDF trace id"
            );
            Json(record).into_response()
        }
        Err(error_value) => v2_error(error_value),
    }
}

pub async fn source(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Response {
    let actor = match admin_session(&state, &headers).await {
        Ok(value) => value,
        Err(response) => return response,
    };
    let snapshot = match parse_token(&token) {
        Ok(value) => value,
        Err(response) => return response,
    };
    let record = match state.v2.pdf_trace(snapshot).await {
        Ok(value) => value,
        Err(error_value) => return v2_error(error_value),
    };
    let Ok(manifest_bytes) = state.blobs.get(record.manifest_blob_hash).await else {
        return error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "traced source manifest is unavailable",
        );
    };
    let Ok(manifest) = serde_json::from_slice::<WorkspaceManifestV1>(&manifest_bytes) else {
        return error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "traced source manifest is invalid",
        );
    };
    if manifest.snapshot_id().ok() != Some(snapshot) {
        return error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "traced source manifest does not match the trace id",
        );
    }
    let mut files = Vec::with_capacity(manifest.files().len());
    for (path, entry) in manifest.files() {
        let Ok(bytes) = state.blobs.get(entry.blob_hash).await else {
            return error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "traced source file content is unavailable",
            );
        };
        files.push((path.clone(), bytes));
    }
    let archive = match build_source_archive(files) {
        Ok(value) => value,
        Err(failure) => {
            tracing::error!(snapshot = %snapshot, error = %failure, "trace source archive failed");
            return error(StatusCode::INTERNAL_SERVER_ERROR, failure.to_string());
        }
    };
    tracing::info!(
        actor = %actor.user_id(),
        snapshot = %snapshot,
        "admin downloaded traced PDF source"
    );
    let hex = snapshot.to_hex();
    (
        [
            (header::CONTENT_TYPE, "application/zip".to_owned()),
            (
                header::CONTENT_DISPOSITION,
                format!(
                    "attachment; filename=\"trace-{}-source.zip\"",
                    hex.get(..12).unwrap_or(hex.as_str())
                ),
            ),
            (header::CACHE_CONTROL, "no-store".to_owned()),
        ],
        archive,
    )
        .into_response()
}
