use monad_server::eigenforms::generate_eigenform;

#[test]
fn eigenform_order0_sphere_valid_topology() {
    let result = generate_eigenform(0);
    assert_eq!(result.order, 0);
    assert!(result.name.contains("Sphere"));
    let tri_count = result.mesh.indices.len() / 3;
    assert!(tri_count > 10, "Sphere should have >10 triangles, got {tri_count}");

    let validation = result.shape.validate();
    assert!(validation.valid, "Sphere topology should be valid: {:?}", validation.errors);
    assert_eq!(validation.genus, Some(0), "Sphere genus should be 0");
}

#[test]
fn eigenform_order1_cone_valid_topology() {
    let result = generate_eigenform(1);
    assert_eq!(result.order, 1);
    assert!(result.name.contains("Cone"));
    let tri_count = result.mesh.indices.len() / 3;
    assert!(tri_count > 10, "Cone should have >10 triangles, got {tri_count}");

    let validation = result.shape.validate();
    assert!(validation.valid, "Cone topology should be valid: {:?}", validation.errors);
    assert_eq!(validation.genus, Some(0), "Cone genus should be 0");
}

#[test]
fn eigenform_order2_torus_valid_topology() {
    let result = generate_eigenform(2);
    assert_eq!(result.order, 2);
    assert!(result.name.contains("Torus"));
    let tri_count = result.mesh.indices.len() / 3;
    assert!(tri_count > 10, "Torus should have >10 triangles, got {tri_count}");

    let validation = result.shape.validate();
    assert!(validation.valid, "Torus topology should be valid: {:?}", validation.errors);
}

#[test]
fn eigenform_order3_frustum_valid_topology() {
    let result = generate_eigenform(3);
    assert_eq!(result.order, 3);
    assert!(result.name.contains("Frustum"));
    let tri_count = result.mesh.indices.len() / 3;
    assert!(tri_count > 10, "Frustum should have >10 triangles, got {tri_count}");

    let validation = result.shape.validate();
    assert!(validation.valid, "Frustum topology should be valid: {:?}", validation.errors);
}

#[test]
fn eigenform_unknown_order_falls_back() {
    let result = generate_eigenform(99);
    assert!(!result.mesh.vertices.is_empty(), "Fallback should produce non-empty mesh");
}
