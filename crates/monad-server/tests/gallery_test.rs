use monad_server::gallery::{gallery_entries, generate_gallery_mesh, Category};

#[test]
fn gallery_has_entries_in_all_categories() {
    let entries = gallery_entries();
    assert!(entries.iter().any(|e| e.category == Category::Primitive));
    assert!(entries.iter().any(|e| e.category == Category::Csg));
    assert!(entries.iter().any(|e| e.category == Category::Blend));
    assert!(entries.iter().any(|e| e.category == Category::Showcase));
}

#[test]
fn gallery_entry_count() {
    let entries = gallery_entries();
    // At least 25 entries across all categories
    assert!(
        entries.len() >= 25,
        "Expected at least 25 gallery entries, got {}",
        entries.len()
    );
}

#[test]
fn gallery_ids_are_unique() {
    let entries = gallery_entries();
    let mut ids: Vec<&str> = entries.iter().map(|e| e.id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), entries.len(), "Gallery entry IDs must be unique");
}

#[test]
fn primitive_sphere_generates_mesh() {
    let result = generate_gallery_mesh("primitive-sphere").expect("sphere should exist");
    assert_eq!(result.entry.category, Category::Primitive);
    let tri_count = result.mesh.indices.len() / 3;
    assert!(
        tri_count > 50,
        "Sphere should have >50 triangles, got {tri_count}"
    );
}

#[test]
fn csg_smooth_union_generates_mesh() {
    let result = generate_gallery_mesh("csg-smooth-union").expect("smooth union should exist");
    assert_eq!(result.entry.category, Category::Csg);
    let tri_count = result.mesh.indices.len() / 3;
    assert!(
        tri_count > 50,
        "Smooth union should have >50 triangles, got {tri_count}"
    );
}

#[test]
fn blend_g2_fillet_generates_mesh() {
    let result = generate_gallery_mesh("blend-g2-fillet").expect("G2 fillet should exist");
    assert_eq!(result.entry.category, Category::Blend);
    let tri_count = result.mesh.indices.len() / 3;
    assert!(
        tri_count > 50,
        "G2 fillet should have >50 triangles, got {tri_count}"
    );
}

#[test]
fn showcase_pipe_tee_generates_mesh() {
    let result = generate_gallery_mesh("showcase-pipe-tee").expect("pipe tee should exist");
    assert_eq!(result.entry.category, Category::Showcase);
    let tri_count = result.mesh.indices.len() / 3;
    assert!(
        tri_count > 50,
        "Pipe tee should have >50 triangles, got {tri_count}"
    );
}

#[test]
fn unknown_id_returns_none() {
    let result = generate_gallery_mesh("nonexistent-shape");
    assert!(result.is_none(), "Unknown id should return None");
}
