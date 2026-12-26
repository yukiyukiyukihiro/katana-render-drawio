use super::*;

#[test]
fn selector_loads_er_markers_without_mxgraph_shape() -> Result<(), String> {
    let selector = DrawioResourceSelector::new(
        r#"<mxCell style="startArrow=ERmandOne;endArrow=ERoneToMany;" edge="1"/>"#,
    );

    assert!(selector.includes("shapes/er/mxER.js"));
    assert!(!selector.includes("shapes/mxBasic.js"));

    let resources = DrawioResourceCatalog::builtin(
        r#"<mxCell style="startArrow=ERmandOne;endArrow=ERoneToMany;" edge="1"/>"#,
    )?;
    let marker_script = resources
        .iter()
        .find(|resource| resource.path == "shapes/er/mxER.js")
        .ok_or("ER marker script was not packaged")?;
    assert!(marker_script.content.contains("ERmandOne"));
    assert!(marker_script.content.contains("ERoneToMany"));
    Ok(())
}

#[test]
fn selector_does_not_load_er_markers_for_plain_arrows() {
    let selector = DrawioResourceSelector::new(
        r#"<mxCell style="startArrow=none;endArrow=classic;" edge="1"/>"#,
    );

    assert!(!selector.includes("shapes/er/mxER.js"));
}

#[test]
fn selector_maps_official_arista_asset_url_to_packaged_library_path() {
    let selector = DrawioResourceSelector::new(
        r#"<mxCell style="image=https://icons.diagrams.net/assets/arista/1/DCS-7050S-52.svg;"/>"#,
    );

    assert!(selector.includes("drawio-libs/libs/arista/DCS-7050S-52.svg"));
    assert!(!selector.includes("drawio-libs/libs/arista/DCS-7050S-48.svg"));
    let invalid = DrawioResourceSelector::new(
        "image=https://icons.diagrams.net/assets/arista/invalid/DCS-7050S-52.svg",
    );
    assert!(!invalid.includes("drawio-libs/libs/arista/DCS-7050S-52.svg"));
}

#[test]
fn selector_rejects_unrelated_paths_without_drawio_shape() {
    let selector = DrawioResourceSelector::new("image=photo.svg");

    assert!(!selector.includes("stencils/custom.xml"));
    assert!(!selector.includes("shapes/custom.js"));
    assert!(selector.includes("photo.svg"));
    assert!(!selector.includes("img/other.svg"));
    assert!(!selector.includes("img/photo.svg.map"));
    assert!(!selector.includes("assets/photo.png"));
}

#[test]
fn resource_group_aliases_and_prefix_delimiters_are_normalized() {
    for (prefix, expected) in [
        ("arrows2", "arrows"),
        ("ios", "ios7"),
        ("ios7", "ios7"),
        ("ios7ui", "ios7"),
        ("pid2misc", "pid2"),
        ("pid2valves", "pid2"),
        ("rackGeneral", "rack"),
        ("veeam2", "veeam"),
    ] {
        assert_eq!(resource_groups(prefix), vec![expected.to_string()]);
    }

    for suffix in [".rest", ";rest", "\"rest", "'rest", "&rest", " rest"] {
        assert_eq!(drawio_prefix(&format!("prefix{suffix}")), Some("prefix"));
    }
    assert_eq!(drawio_prefix(""), None);
    assert_eq!(drawio_prefix(".rest"), None);
}

#[test]
fn extract_resource_groups_scans_all_shape_references_and_ignores_empty_prefixes() {
    let groups = extract_resource_groups(
        "shape=mxgraph.ios7ui.button shape=mxgraph..invalid shape=mxgraph.veeam2.server",
    );

    assert!(groups.contains("ios7"));
    assert!(groups.contains("veeam"));
    assert!(!groups.contains("invalid"));
    assert_eq!(groups.len(), 2);
}
