use monad_server::eigenforms::generate_eigenform;

#[test]
fn eigenform_order0_sphere_produces_mesh() {
    let result = generate_eigenform(0);
    assert_eq!(result.order, 0);
    assert!(result.name.contains("Sphere"));
    let tri_count = result.mesh.indices.len() / 3;
    assert!(tri_count > 100, "Sphere should have >100 triangles, got {tri_count}");
}

#[test]
fn eigenform_order1_cone_produces_mesh() {
    let result = generate_eigenform(1);
    assert_eq!(result.order, 1);
    assert!(result.name.contains("Cone"));
    let tri_count = result.mesh.indices.len() / 3;
    assert!(tri_count > 100, "Cone should have >100 triangles, got {tri_count}");
}

#[test]
fn eigenform_order2_helix_produces_mesh() {
    let result = generate_eigenform(2);
    assert_eq!(result.order, 2);
    assert!(result.name.contains("Helix"));
    let tri_count = result.mesh.indices.len() / 3;
    assert!(tri_count > 200, "Helix should have >200 triangles, got {tri_count}");
}

#[test]
fn eigenform_order3_horn_produces_mesh() {
    let result = generate_eigenform(3);
    assert_eq!(result.order, 3);
    assert!(result.name.contains("Horn"));
    let tri_count = result.mesh.indices.len() / 3;
    assert!(tri_count > 200, "Horn should have >200 triangles, got {tri_count}");
}

#[test]
fn eigenform_unknown_order_falls_back() {
    let result = generate_eigenform(99);
    // Should not panic, returns a fallback mesh
    assert!(result.mesh.vertices.len() > 0);
}
