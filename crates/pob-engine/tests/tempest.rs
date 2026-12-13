use std::path::PathBuf;

use pob_engine::{Engine, EngineConfig};
use serde_json::{Value, json};

const EXAMPLE: &str = include_str!("fixtures/tempest.xml");

#[test]
fn tempest_roles_survive_edits_swaps_and_refunds() {
    let root = std::env::var_os("POB_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../src-tauri/resources/pob")
        });
    if !root.join("Launch.lua").is_file() {
        eprintln!("skipping: run pob-sync or set POB_ROOT");
        return;
    }
    let engine = Engine::boot(EngineConfig {
        pob_root: root,
        user_dir: std::env::temp_dir().join(format!("pob-tempest-{}", std::process::id())),
        cache_dir: None,
        data_dir: None,
    })
    .unwrap();
    let call = |method: &str, args: Value| {
        engine
            .call(method, &args)
            .unwrap_or_else(|e| panic!("{method}: {e}"))
    };
    let load = |xml: &str| {
        call(
            "load_build_xml",
            json!({"xml": xml, "name": "Tempest test"}),
        )
    };
    let metrics = || call("get_sidebar", Value::Null)["metrics"].clone();
    let save = || {
        call("save_build_xml", Value::Null)["xml"]
            .as_str()
            .unwrap()
            .to_owned()
    };

    let info = load(EXAMPLE);
    assert_eq!(info["points"]["weaponSetCount"], 3);
    assert_eq!(
        call("get_tree_state", Value::Null)["weaponSet3Nodes"],
        json!([44765])
    );
    let original = save();
    let baseline = metrics();
    assert_eq!(baseline["shots"], 11);
    assert_eq!(baseline["Str"], 130); // Manifold Master on a 163 Str hammer.
    assert_eq!(baseline["Dex"], 48); // Lamellar Mail, excluding gem requirements.
    for key in [
        "ice", "cooldown", "snipe", "freeze", "radius", "ehp", "block",
    ] {
        assert!(
            baseline[key].as_f64().unwrap() > 0.,
            "{key} missing from {baseline}"
        );
    }
    let search = call(
        "gem_search",
        json!({"groupIndex": 2, "query": "Cooldown Recovery", "validOnly": true}),
    );
    assert!(
        search["gems"]
            .as_array()
            .unwrap()
            .iter()
            .any(|g| g["name"] == "Cooldown Recovery II")
    );

    let ids = call("report_candidates", json!({"cut":true, "depth":1}));
    let cuts = json!([35739, 44974, 44765, 38214]);
    let report = call(
        "report_deltas",
        json!({"ids":cuts, "tempest":true, "cut":true, "weaponSet":0}),
    );
    for (i, key) in ["ice", "snipe", "speed", "ice"].iter().enumerate() {
        let id = &cuts[i];
        assert!(ids.as_array().unwrap().contains(id));
        let hover = call("node_compare", json!({"id":id, "weaponSet":0}));
        assert_eq!(report[i]["delta"], hover["metrics"]);
        assert!(
            hover["metrics"][key].as_f64().unwrap() < 0.,
            "node {id} should lower {key}"
        );
    }
    assert_eq!(report[1]["delta"]["ice"], 0);
    assert_eq!(report[0]["delta"]["snipe"], 0);
    let path = call(
        "report_deltas",
        json!({"ids":[635], "tempest":true, "cut":true, "path":true}),
    );
    assert!(path[0]["cost"].as_i64().unwrap() > 1);
    assert_eq!(
        path[0]["delta"]["ice"].as_f64(),
        baseline["ice"].as_f64().map(|v| -v)
    );
    assert_eq!(original, save(), "previews must not change the build");

    for set in [3, 2, 1] {
        let slots = call("set_weapon_set", json!({"set":set}));
        assert_eq!(slots["weaponSet"], set);
        assert_eq!(metrics(), baseline);
    }
    let groups = call(
        "set_socket_group",
        json!({"index":1,"weaponSets":[true,false,true]}),
    );
    assert_eq!(
        groups["socketGroups"][0]["weaponSets"],
        json!([true, false, true])
    );
    load(&save());
    assert_eq!(
        call("get_skills", Value::Null)["socketGroups"][0]["weaponSets"],
        json!([true, false, true])
    );
    assert_eq!(metrics(), baseline);

    for (gem, key) in [
        ("Unstable Ground", "ice"),
        ("Elemental Confluence", "snipe"),
        ("Freezing Mark", "freeze"),
        ("Cooldown Recovery II", "cooldown"),
    ] {
        let without = EXAMPLE
            .lines()
            .filter(|line| !line.contains(gem))
            .collect::<Vec<_>>()
            .join("\n");
        load(&without);
        let after = metrics();
        let delta = after[key].as_f64().unwrap() - baseline[key].as_f64().unwrap();
        assert!(
            if key == "cooldown" {
                delta > 0.
            } else {
                delta < 0.
            },
            "{gem} -> {delta}"
        );
        if gem == "Freezing Mark" {
            assert_eq!(
                after["snipe"], baseline["snipe"],
                "fixed 30% must apply exactly once"
            );
        }
    }
    call("new_build", json!({"name": "Ordinary"}));
    assert!(metrics().is_null());
}
