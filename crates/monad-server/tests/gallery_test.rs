use monad_server::gallery::{gallery_entries, generate_gallery_mesh, Category};

#[test]
fn gallery_has_entries_in_all_categories() {
    let entries = gallery_entries();
    assert!(entries.iter().any(|e| e.category == Category::Primitive));
    assert!(entries.iter().any(|e| e.category == Category::Profile));
    assert!(entries.iter().any(|e| e.category == Category::Transform));
    assert!(entries.iter().any(|e| e.category == Category::Showcase));
}

#[test]
fn gallery_entry_count() {
    let entries = gallery_entries();
    assert!(
        entries.len() >= 17,
        "Expected at least 17 gallery entries, got {}",
        entries.len()
    );
}

#[test]
fn all_entries_produce_nonempty_mesh() {
    let entries = gallery_entries();
    for entry in &entries {
        let result = generate_gallery_mesh(entry.id)
            .unwrap_or_else(|| panic!("Gallery entry '{}' should produce a result", entry.id));
        let tri_count = result.mesh.indices.len() / 3;
        assert!(
            tri_count > 0,
            "Entry '{}' should have >0 triangles, got {tri_count}",
            entry.id,
        );
    }
}

#[test]
fn primitive_shapes_have_valid_topology() {
    let entries = gallery_entries();
    let primitives: Vec<_> = entries
        .iter()
        .filter(|e| e.category == Category::Primitive)
        .collect();
    assert!(!primitives.is_empty());

    for entry in primitives {
        let result = generate_gallery_mesh(entry.id)
            .unwrap_or_else(|| panic!("Primitive '{}' should produce a result", entry.id));
        let validation = result.shape.validate();
        assert!(
            validation.valid,
            "Primitive '{}' should have valid topology: {:?}",
            entry.id,
            validation.errors,
        );
    }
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
fn unknown_id_returns_none() {
    let result = generate_gallery_mesh("nonexistent-shape");
    assert!(result.is_none(), "Unknown id should return None");
}
