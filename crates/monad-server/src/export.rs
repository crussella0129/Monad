use axum::{
    extract::Path,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};
use crate::eigenforms::generate_eigenform;

pub async fn export_handler(Path((order, format)): Path<(u8, String)>) -> Response {
    let format = format.to_lowercase();
    let (content_type, extension) = match format.as_str() {
        "stl" => ("application/octet-stream", "stl"),
        "obj" => ("text/plain", "obj"),
        "step" | "stp" => ("application/step", "step"),
        _ => {
            return (StatusCode::NOT_FOUND, "Unsupported format. Use: stl, obj, step").into_response();
        }
    };

    let result = tokio::task::spawn_blocking(move || {
        let eigenform = generate_eigenform(order);
        let tmp_dir = tempfile::tempdir().map_err(|e| e.to_string())?;
        let file_path = tmp_dir.path().join(format!("eigenform.{extension}"));

        match format.as_str() {
            "stl" => crusst::export::write_stl(&eigenform.mesh, &file_path)
                .map_err(|e| e.to_string())?,
            "obj" => crusst::obj_export::write_obj(&eigenform.mesh, &file_path)
                .map_err(|e| e.to_string())?,
            "step" | "stp" => crusst::step_export::write_step(&eigenform.mesh, &file_path)
                .map_err(|e| e.to_string())?,
            _ => unreachable!(),
        }

        let bytes = std::fs::read(&file_path).map_err(|e| e.to_string())?;
        Ok::<(Vec<u8>, String), String>((bytes, eigenform.name))
    })
    .await;

    match result {
        Ok(Ok((bytes, name))) => {
            let filename = format!("{}.{}", name.replace(' ', "_").replace(['(', ')', '[', ']'], ""), extension);
            (
                StatusCode::OK,
                [
                    (header::CONTENT_TYPE, content_type.to_string()),
                    (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{filename}\"")),
                ],
                bytes,
            ).into_response()
        }
        Ok(Err(e)) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Export failed: {e}")).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("Task failed: {e}")).into_response(),
    }
}
