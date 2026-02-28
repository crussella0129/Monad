use std::path::Path as FilePath;

use axum::{
    extract::Path,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};
use crusst::mesh::TriangleMesh;

use crate::eigenforms::generate_eigenform;

/// Supported export format definition.
/// Add new formats here as Crusst gains support (e.g. IGES, DXF).
struct ExportFormat {
    extension: &'static str,
    content_type: &'static str,
    write_fn: fn(&TriangleMesh, &FilePath) -> std::io::Result<()>,
}

/// Registry of all supported export formats.
/// To add a new format: add an entry here and the corresponding Crusst function.
const FORMATS: &[ExportFormat] = &[
    ExportFormat {
        extension: "stl",
        content_type: "application/octet-stream",
        write_fn: crusst::export::write_stl,
    },
    ExportFormat {
        extension: "obj",
        content_type: "text/plain",
        write_fn: crusst::obj_export::write_obj,
    },
    ExportFormat {
        extension: "step",
        content_type: "application/step",
        write_fn: crusst::step_export::write_step,
    },
];

/// Aliases that map to a canonical format (e.g. "stp" -> "step").
const FORMAT_ALIASES: &[(&str, &str)] = &[
    ("stp", "step"),
];

fn resolve_format(name: &str) -> Option<&'static ExportFormat> {
    let canonical = FORMAT_ALIASES
        .iter()
        .find(|(alias, _)| *alias == name)
        .map(|(_, target)| *target)
        .unwrap_or(name);

    FORMATS.iter().find(|f| f.extension == canonical)
}

/// Returns the list of supported format names (for error messages and API discovery).
pub fn supported_formats() -> Vec<&'static str> {
    FORMATS.iter().map(|f| f.extension).collect()
}

pub async fn export_handler(Path((order, format)): Path<(u8, String)>) -> Response {
    let format_key = format.to_lowercase();

    let Some(fmt) = resolve_format(&format_key) else {
        let supported = supported_formats().join(", ");
        return (
            StatusCode::NOT_FOUND,
            format!("Unsupported format '{format_key}'. Supported: {supported}"),
        ).into_response();
    };

    let extension = fmt.extension;
    let content_type = fmt.content_type;
    let write_fn = fmt.write_fn;

    let result = tokio::task::spawn_blocking(move || {
        let eigenform = generate_eigenform(order);
        let tmp_dir = tempfile::tempdir().map_err(|e| e.to_string())?;
        let file_path = tmp_dir.path().join(format!("eigenform.{extension}"));

        (write_fn)(&eigenform.mesh, &file_path).map_err(|e| e.to_string())?;

        let bytes = std::fs::read(&file_path).map_err(|e| e.to_string())?;
        Ok::<(Vec<u8>, String), String>((bytes, eigenform.name))
    })
    .await;

    match result {
        Ok(Ok((bytes, name))) => {
            let filename = format!(
                "{}.{}",
                name.replace(' ', "_").replace(['(', ')', '[', ']'], ""),
                extension
            );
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
