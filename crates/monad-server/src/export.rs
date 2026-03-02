use axum::{
    extract::Path,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};
use crusst::builder::Shape;
use crusst::types::TessSettings;

use crate::eigenforms::generate_eigenform;
use crate::gallery;

enum FormatKind {
    Stl,
    Obj,
    Step,
    ThreeMf,
}

struct FormatInfo {
    kind: FormatKind,
    extension: &'static str,
    content_type: &'static str,
}

fn parse_format(name: &str) -> Option<FormatInfo> {
    let lower = name.to_lowercase();
    let canonical = match lower.as_str() {
        "stp" => "step",
        other => other,
    };
    match canonical {
        "stl" => Some(FormatInfo {
            kind: FormatKind::Stl,
            extension: "stl",
            content_type: "application/octet-stream",
        }),
        "obj" => Some(FormatInfo {
            kind: FormatKind::Obj,
            extension: "obj",
            content_type: "text/plain",
        }),
        "step" => Some(FormatInfo {
            kind: FormatKind::Step,
            extension: "step",
            content_type: "application/step",
        }),
        "3mf" => Some(FormatInfo {
            kind: FormatKind::ThreeMf,
            extension: "3mf",
            content_type: "application/octet-stream",
        }),
        _ => None,
    }
}

pub fn supported_formats() -> Vec<&'static str> {
    vec!["stl", "obj", "step", "3mf"]
}

fn write_to_bytes(shape: &Shape, kind: &FormatKind) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::new();
    let settings = TessSettings::default();
    match kind {
        FormatKind::Stl => shape.write_stl(&settings, &mut buf)?,
        FormatKind::Obj => shape.write_obj(&settings, &mut buf)?,
        FormatKind::Step => shape.write_step(&mut buf)?,
        FormatKind::ThreeMf => shape.write_3mf(&settings, &mut buf)?,
    }
    Ok(buf)
}

fn build_response(bytes: Vec<u8>, name: &str, extension: &str, content_type: &str) -> Response {
    let filename = format!(
        "{}.{}",
        name.replace(' ', "_").replace(['(', ')', '[', ']'], ""),
        extension
    );
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type.to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{filename}\""),
            ),
        ],
        bytes,
    )
        .into_response()
}

pub async fn export_handler(Path((order, format)): Path<(u8, String)>) -> Response {
    let Some(fmt) = parse_format(&format) else {
        let supported = supported_formats().join(", ");
        return (
            StatusCode::NOT_FOUND,
            format!("Unsupported format '{format}'. Supported: {supported}"),
        )
            .into_response();
    };

    let result = tokio::task::spawn_blocking(move || {
        let eigenform = generate_eigenform(order);
        let bytes = write_to_bytes(&eigenform.shape, &fmt.kind).map_err(|e| e.to_string())?;
        Ok::<(Vec<u8>, String, &str, &str), String>((
            bytes,
            eigenform.name,
            fmt.extension,
            fmt.content_type,
        ))
    })
    .await;

    match result {
        Ok(Ok((bytes, name, ext, ct))) => build_response(bytes, &name, ext, ct),
        Ok(Err(e)) => {
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Export failed: {e}")).into_response()
        }
        Err(e) => {
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Task failed: {e}")).into_response()
        }
    }
}

pub async fn gallery_export_handler(Path((id, format)): Path<(String, String)>) -> Response {
    let Some(fmt) = parse_format(&format) else {
        let supported = supported_formats().join(", ");
        return (
            StatusCode::NOT_FOUND,
            format!("Unsupported format '{format}'. Supported: {supported}"),
        )
            .into_response();
    };

    let result = tokio::task::spawn_blocking(move || {
        let shape = gallery::build_shape(&id)
            .ok_or_else(|| format!("Unknown gallery id: {id}"))?;
        let bytes = write_to_bytes(&shape, &fmt.kind).map_err(|e| e.to_string())?;
        Ok::<(Vec<u8>, String, &str, &str), String>((
            bytes,
            id,
            fmt.extension,
            fmt.content_type,
        ))
    })
    .await;

    match result {
        Ok(Ok((bytes, name, ext, ct))) => build_response(bytes, &name, ext, ct),
        Ok(Err(e)) => (StatusCode::NOT_FOUND, e).into_response(),
        Err(e) => {
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Task failed: {e}")).into_response()
        }
    }
}
