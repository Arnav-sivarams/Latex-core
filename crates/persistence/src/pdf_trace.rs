//! Admin lookup for the hidden trace id embedded in compiled PDFs.
//!
//! The trace id is the snapshot id of the exact source that produced a PDF. This module resolves
//! it to the paper versions and compile requests that used that snapshot, with the accounts
//! involved, so plagiarism and security checks can start from a downloaded PDF.

use crate::{V2Error, V2Repository};
use core_types::{BlobHash, SnapshotId};
use serde::Serialize;
use sqlx::Row;
use uuid::Uuid;

/// Most recent matches returned by one trace lookup.
const TRACE_MATCH_LIMIT: i64 = 500;

#[derive(Clone, Debug, Serialize)]
pub struct PdfTraceMatch {
    /// `compile` for a compile request, `version` for a saved paper version.
    pub source: String,
    pub at: String,
    pub workspace_id: Uuid,
    pub paper_id: Option<Uuid>,
    pub paper_name: Option<String>,
    /// `team`, `personal`, or `workspace` when no V2 paper owns the workspace.
    pub paper_kind: String,
    pub paper_status: Option<String>,
    /// Account that requested the compile or created the version.
    pub account_email: Option<String>,
    /// Team members (or the personal paper owner) of the paper.
    pub members: Option<String>,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct PdfTraceRecord {
    pub schema_version: u32,
    pub snapshot_id: String,
    pub snapshot_created_at: String,
    #[serde(skip)]
    pub manifest_blob_hash: BlobHash,
    pub matches: Vec<PdfTraceMatch>,
}

impl V2Repository {
    /// Resolves a PDF trace id. Returns `NotFound` when no snapshot has that id.
    pub async fn pdf_trace(&self, snapshot_id: SnapshotId) -> Result<PdfTraceRecord, V2Error> {
        let snapshot_hex = snapshot_id.to_hex();
        let snapshot = sqlx::query(
            "SELECT manifest_blob_hash,created_at::text AS created_at \
             FROM latex_core.snapshots WHERE snapshot_id=$1",
        )
        .bind(&snapshot_hex)
        .fetch_optional(self.database.pool())
        .await
        .map_err(V2Error::Database)?
        .ok_or(V2Error::NotFound {
            entity: "PDF trace snapshot",
        })?;
        let manifest_blob_hash = snapshot
            .try_get::<String, _>("manifest_blob_hash")
            .map_err(V2Error::Database)?
            .parse::<BlobHash>()
            .map_err(|_| V2Error::NotFound {
                entity: "PDF trace manifest",
            })?;
        let snapshot_created_at = snapshot
            .try_get::<String, _>("created_at")
            .map_err(V2Error::Database)?;
        let rows = sqlx::query(
            "WITH hits AS ( \
               SELECT 'compile'::text AS source,j.created_at,j.workspace_id,j.user_id,j.state::text AS detail \
               FROM latex_core.compile_jobs j WHERE j.snapshot_id=$1 \
               UNION ALL \
               SELECT 'version'::text,v.created_at,v.workspace_id,v.created_by_user_id, \
                      ('Version ' || v.version_number::text || ' (' || v.version_type || ')' || COALESCE(': ' || v.name,'')) \
               FROM latex_core.paper_versions v WHERE v.snapshot_id=$1 \
             ) \
             SELECT h.source,h.created_at::text AS at,h.workspace_id,h.detail, \
                    c.email AS account_email, \
                    COALESCE(pt.id,pp.id) AS paper_id, \
                    COALESCE(pt.name,pp.name) AS paper_name, \
                    COALESCE(pt.status,pp.status) AS paper_status, \
                    CASE WHEN pt.id IS NOT NULL THEN 'team' WHEN pp.id IS NOT NULL THEN 'personal' ELSE 'workspace' END AS paper_kind, \
                    CASE WHEN pt.id IS NOT NULL THEN ( \
                           SELECT string_agg(mc.email,', ' ORDER BY mc.email) \
                           FROM latex_core.paper_team_members m \
                           JOIN latex_core.user_credentials mc ON mc.user_id=m.user_id \
                           WHERE m.paper_team_id=pt.id) \
                         ELSE oc.email END AS members \
             FROM hits h \
             LEFT JOIN latex_core.user_credentials c ON c.user_id=h.user_id \
             LEFT JOIN latex_core.paper_teams pt ON pt.workspace_id=h.workspace_id \
             LEFT JOIN latex_core.personal_papers pp ON pp.workspace_id=h.workspace_id \
             LEFT JOIN latex_core.user_credentials oc ON oc.user_id=pp.owner_user_id \
             ORDER BY h.created_at DESC,h.source \
             LIMIT $2",
        )
        .bind(&snapshot_hex)
        .bind(TRACE_MATCH_LIMIT)
        .fetch_all(self.database.pool())
        .await
        .map_err(V2Error::Database)?;
        let matches = rows
            .into_iter()
            .map(|row| {
                Ok(PdfTraceMatch {
                    source: row.try_get("source")?,
                    at: row.try_get("at")?,
                    workspace_id: row.try_get("workspace_id")?,
                    paper_id: row.try_get("paper_id")?,
                    paper_name: row.try_get("paper_name")?,
                    paper_kind: row.try_get("paper_kind")?,
                    paper_status: row.try_get("paper_status")?,
                    account_email: row.try_get("account_email")?,
                    members: row.try_get("members")?,
                    detail: row.try_get("detail")?,
                })
            })
            .collect::<Result<Vec<_>, sqlx::Error>>()
            .map_err(V2Error::Database)?;
        Ok(PdfTraceRecord {
            schema_version: 1,
            snapshot_id: snapshot_hex,
            snapshot_created_at,
            manifest_blob_hash,
            matches,
        })
    }
}
