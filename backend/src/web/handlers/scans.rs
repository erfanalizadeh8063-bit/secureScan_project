use actix_web::{get, post, web, HttpResponse, Responder};
use serde::Deserialize;
use serde_json::json;
use url::Url;
use uuid::Uuid;

use crate::db::DbPool;
use crate::domain::errors::ApiError;
use crate::domain::scans_repo;
use crate::jobs::queue::{ScanJob, ScanQueue};

#[get("/api/scans")]
pub async fn list_scans(pool: web::Data<DbPool>) -> Result<impl Responder, ApiError> {
    let items = scans_repo::list_scans(pool.get_ref())
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    // تبدیل به شکلی که فرانت انتظار دارد: findings + completed_at
    let response: Vec<_> = items
        .into_iter()
        .map(|row| {
            let findings = row.issues.unwrap_or_else(|| json!([]));
            json!({
                "id": row.id,
                "url": row.url,
                "status": row.status,
                "created_at": row.created_at,
                "completed_at": row.completed_at,
                "findings": findings
            })
        })
        .collect();

    Ok(HttpResponse::Ok().json(response))
}

#[derive(Deserialize)]
pub struct StartScanRequest {
    #[serde(alias = "target_url", alias = "targetUrl")]
    pub url: String,
}

#[post("/api/scans")]
pub async fn start_scan(
    pool: web::Data<DbPool>,
    queue: web::Data<ScanQueue>,
    payload: web::Json<StartScanRequest>,
) -> Result<impl Responder, ApiError> {
    let target_str = payload.url.trim();
    if target_str.is_empty() {
        return Err(ApiError::BadRequest("url is empty".into()));
    }

    let parsed = Url::parse(target_str).map_err(|_| ApiError::BadRequest("invalid url".into()))?;
    crate::scanner::validate_target_url(&parsed)
        .await
        .map_err(|error| ApiError::BadRequest(error.to_string()))?;

    // Insert into DB (status starts as 'queued').
    let row = scans_repo::create_scan(pool.get_ref(), target_str)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    // Enqueue the job; a failed queue must not leave a successful-looking queued scan.
    let job = ScanJob {
        id: row.id,
        target: parsed,
    };
    if let Err(error) = queue.enqueue(job).await {
        tracing::error!(scan_id = %row.id, %error, "failed to enqueue scan job");
        if let Err(status_error) =
            scans_repo::update_scan_status(pool.get_ref(), row.id, "failed").await
        {
            tracing::error!(scan_id = %row.id, %status_error, "failed to mark scan as failed");
        }
        return Err(ApiError::Internal("scan queue is unavailable".into()));
    }

    Ok(HttpResponse::Ok().json(json!({
        "scan_id": row.id,
        "status": row.status,
        "url": row.url
    })))
}

#[get("/api/scans/{id}")]
pub async fn get_scan(
    pool: web::Data<DbPool>,
    path: web::Path<Uuid>,
) -> Result<impl Responder, ApiError> {
    let id = path.into_inner();

    // First fetch the scan row from `scans` table.
    let scan_row = scans_repo::get_scan(pool.get_ref(), id)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    if let Some(scan) = scan_row {
        // Then fetch the latest scan_result (if any) from `scan_results` table.
        let latest_result = scans_repo::get_latest_scan_result(pool.get_ref(), scan.id)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

        // If we have a result, include extra fields in the response.
        let body = if let Some(res) = latest_result {
            json!({
                "id": scan.id,
                "url": scan.url,
                "status": scan.status,
                "created_at": scan.created_at,
                "headers": res.headers,
                "ssl_grade": res.ssl_grade,
                "findings": res.issues.unwrap_or_else(|| json!([])),
                "completed_at": res.completed_at,
            })
        } else {
            // If there is no result yet, return scan with empty findings and null extras.
            json!({
                "id": scan.id,
                "url": scan.url,
                "status": scan.status,
                "created_at": scan.created_at,
                "headers": null,
                "ssl_grade": null,
                "findings": [],
                "completed_at": null,
            })
        };

        Ok(HttpResponse::Ok().json(body))
    } else {
        Err(ApiError::NotFound("scan not found".into()))
    }
}
