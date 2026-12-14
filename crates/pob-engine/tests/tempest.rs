use std::path::PathBuf;

use pob_engine::{Engine, EngineConfig};
use serde_json::{Value, json};

const EXAMPLE: &str = include_str!("fixtures/tempest.xml");

fn test_engine(name: &str) -> Option<Engine> {
    let root = std::env::var_os("POB_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../src-tauri/resources/pob")
        });
    if !root.join("Launch.lua").is_file() {
        eprintln!("skipping: run pob-sync or set POB_ROOT");
        return None;
    }
    let engine = Engine::boot(EngineConfig {
        pob_root: root,
        user_dir: std::env::temp_dir().join(format!("pob-tempest-{name}-{}", std::process::id())),
        cache_dir: None,
        data_dir: None,
    })
    .unwrap();
    Some(engine)
}

#[test]
fn anoint_previews_one_additional_megalomaniac_notable_across_sets() {
    let Some(engine) = test_engine("anoint") else {
        return;
    };
    let call = |method: &str, args: Value| engine.call(method, &args).unwrap();
    let xml = EXAMPLE.replace(
        r#"<ItemSet id="1" weaponSet="1">"#,
        r#"<Item id="6">
Rarity: NORMAL
Jade Amulet
Implicits: 1
{enchant}Allocates Rhythm of Ice
    </Item>
    <ItemSet id="1" weaponSet="1">
      <Slot name="Amulet" itemId="6"/>"#,
    );
    let load = |xml: &str| call("load_build_xml", json!({"xml":xml,"name":"Anoint test"}));
    let metrics = || call("get_sidebar", Value::Null)["metrics"].clone();
    load(&xml);
    let before = metrics();
    let options = json!({"tempest":true,"anoint":true,"depth":1,"weaponSet":2});
    let candidates = call("report_candidates", options.clone());
    let ids = candidates.as_array().unwrap();
    assert!(ids.contains(&json!(41972))); // Glaciation, well beyond the point limit.
    assert!(ids.contains(&json!(12412))); // Temporal Mastery
    // Current anoint, paid notable, ascendancy, campaign, socket and non-notable recipe.
    for excluded in [13693, 44765, 635, 17386, 11184, 57617] {
        assert!(!ids.contains(&json!(excluded)), "unexpected {excluded}");
    }
    let mut request = options;
    request["ids"] = json!([13693, 44765, 635, 17386, 11184, 57617, 41972, 12412]);
    let report = call("report_deltas", request);
    assert_eq!(report.as_array().unwrap().len(), 2);
    let row = &report[0];
    assert_eq!(row["name"], "Glaciation");
    assert_eq!(row["cost"], 0);
    assert_eq!(row["set"], 0);
    for key in ["ice", "iceOnSlam", "snipe"] {
        assert!(row["delta"][key].as_f64().unwrap() > 0., "{key}");
    }
    assert!(report[1]["delta"]["cooldown"].as_f64().unwrap() < 0.);
    assert_eq!(metrics(), before);
    assert_eq!(
        call("item_anoints", json!({"itemId":6}))["current"],
        json!(["Rhythm of Ice"])
    );
    // Independently grant both passives through item mods and compare with the preview.
    load(&xml.replace(
        "Implicits: 1\n{enchant}Allocates Rhythm of Ice",
        "Implicits: 2\n{enchant}Allocates Rhythm of Ice\n{enchant}Allocates Glaciation",
    ));
    let after = metrics();
    for (key, delta) in row["delta"].as_object().unwrap() {
        let actual = after[key].as_f64().unwrap() - before[key].as_f64().unwrap();
        assert!((actual - delta.as_f64().unwrap()).abs() < 1e-6, "{key}");
    }
}

#[test]
fn spirit_follows_skill_assignments_independently_of_the_items_tab() {
    let Some(engine) = test_engine("spirit") else {
        return;
    };
    let call = |method: &str, args: Value| engine.call(method, &args).unwrap();
    let xml = EXAMPLE
        .replace("weaponSet=\"1\"", "weaponSet=\"3\"")
        .replace(
            "</SkillSet>",
            r#"<Skill enabled="true" set1="true" set2="true" set3="true">
            <Gem enabled="true" quality="20" nameSpec="Overwhelming Presence" level="20"/>
          </Skill>
          <Skill enabled="true" set1="true" set2="true" set3="true">
            <Gem enabled="true" quality="20" nameSpec="Charge Regulation" level="20"/>
          </Skill>
          <Skill enabled="true" set1="true" set2="true" set3="true">
            <Gem enabled="true" quality="20" nameSpec="Combat Frenzy" level="20"/>
          </Skill>
          <Skill enabled="true" set1="false" set2="false" set3="true">
            <Gem enabled="true" quality="20" nameSpec="Magma Barrier" level="20"/>
          </Skill>
        </SkillSet>"#,
        );
    call("load_build_xml", json!({"xml":xml,"name":"Spirit test"}));
    let balances = || {
        let s = call("get_sidebar", Value::Null);
        let m = &s["metrics"];
        json!([m["spirit1"], m["spirit2"], m["spirit3"]])
    };
    let summary = || call("build_summary", Value::Null);
    // Three shared 30-Spirit gems. The fourth is exclusive to Stampede.
    for items_set in [3, 1, 2] {
        call("set_weapon_set", json!({"set":items_set}));
        assert_eq!(summary()["spiritReserved"], 90);
        assert_eq!(balances(), json!([10, 10, -20]));
    }
    call("set_main_skill", json!({"index":3}));
    assert_eq!(summary()["spiritUnreserved"], 10);
    call("set_main_skill", json!({"index":1}));
    assert_eq!(summary()["spiritReserved"], 120);
    assert_eq!(summary()["spiritUnreserved"], -20);
    assert_eq!(balances(), json!([10, 10, -20]));

    // Each cost rounds independently (30 / 1.09 becomes 28).
    call(
        "set_config",
        json!({"var":"customMods","value":"+10 to Spirit\n9% increased Spirit Reservation Efficiency of Skills"}),
    );
    assert_eq!(balances(), json!([26, 26, -2]));
    call(
        "set_socket_group",
        json!({"index":7,"weaponSets":[false,true,true]}),
    );
    assert_eq!(balances(), json!([54, 26, -2]));
    call(
        "set_gem",
        json!({"groupIndex":8,"gemIndex":1,"enabled":false}),
    );
    assert_eq!(balances(), json!([82, 54, 26]));
    call("set_socket_group", json!({"index":10,"enabled":false}));
    assert_eq!(balances(), json!([82, 54, 54]));

    // Shared skills use efficiency on the bow only when the bow is active.
    let bow = xml.replace(
        "Shortbow\n",
        "Shortbow\nImplicits: 0\n9% increased Spirit Reservation Efficiency of Skills\n",
    );
    call("load_build_xml", json!({"xml":bow,"name":"Bow efficiency"}));
    call("set_main_skill", json!({"index":3}));
    assert_eq!(summary()["spiritReserved"], 84);
    assert_eq!(balances(), json!([10, 16, -20]));
}

#[test]
fn support_scores_follow_the_edited_group_without_switching_main() {
    let Some(engine) = test_engine("supports") else {
        return;
    };
    let call = |method: &str, args: Value| engine.call(method, &args).unwrap();
    call(
        "load_build_xml",
        json!({"xml":EXAMPLE, "name":"Support test"}),
    );
    call(
        "set_skills_options",
        json!({"sortGemsByDPSField":"CombinedDPS"}),
    );
    let main = || call("get_skills", Value::Null)["mainSocketGroup"].clone();
    let combined =
        || call("get_stats", json!({"fields":["CombinedDPS"]}))["stats"]["CombinedDPS"].clone();
    let worth = |group| call("gem_toggle_dps", json!({"groupIndex":group}));

    // Ice Burst stays main while editing Freezing Salvo on the bow.
    let ice = combined();
    let ranked = call(
        "gem_search",
        json!({
            "groupIndex":4, "validOnly":true, "onlySupports":true,
            "sortByDps":true, "limit":10
        }),
    );
    let rows = ranked["gems"].as_array().unwrap();
    assert_eq!(rows.len(), 10);
    let gains: Vec<_> = rows
        .iter()
        .map(|r| r["dpsDiff"].as_f64().unwrap())
        .collect();
    assert!(gains[0] > 0.0);
    assert!(gains.windows(2).all(|p| p[0] >= p[1]));
    let bow = ranked["baseDps"].clone();
    assert_ne!(bow, ice);
    assert_eq!(worth(4)["base"], bow);
    assert_eq!(worth(2)["base"], ice);
    assert_eq!(main(), 2);
    assert_eq!(combined(), ice);

    // The worker and the picker must predict the same change as socketing it.
    let gem = &rows[0]["gemId"];
    let score = call(
        "score_gems",
        json!({"groupIndex":4, "gemIds":[gem], "dpsField":"CombinedDPS"}),
    );
    assert_eq!(score["base"], bow);
    assert_eq!(score["dps"][gem.as_str().unwrap()], rows[0]["dps"]);
    // Empty Full DPS selections fall back to the edited skill's Combined DPS.
    let fallback = call(
        "score_gems",
        json!({"groupIndex":4, "gemIds":[gem], "dpsField":"FullDPS"}),
    );
    assert_eq!(fallback, score);
    call("add_gem", json!({"groupIndex":4, "gemId":gem, "level":1}));
    let after = worth(4);
    assert_eq!(after["base"], rows[0]["dps"]);
    assert_eq!(after["gems"][1]["worth"], rows[0]["dpsDiff"]);
    assert_eq!(main(), 2);
    call("set_main_skill", json!({"index":4}));
    assert_eq!(combined(), after["base"]);
    assert_eq!(worth(4)["gems"], after["gems"]);
    // Full DPS still respects the user's explicit inclusion list.
    call(
        "set_socket_group",
        json!({"index":4,"includeInFullDPS":true}),
    );
    call(
        "set_skills_options",
        json!({"sortGemsByDPSField":"FullDPS"}),
    );
    let full = call("get_stats", json!({"fields":["FullDPS"]}));
    assert!(full["stats"]["FullDPS"].as_f64().unwrap() > 0.0);
    assert_eq!(worth(2)["base"], full["stats"]["FullDPS"]);
}

#[test]
fn tempest_roles_survive_edits_swaps_and_refunds() {
    let Some(engine) = test_engine("roles") else {
        return;
    };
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
        json!([17077, 44765])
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
    let cuts = json!([35739, 44974, 44765]);
    let report = call(
        "report_deltas",
        json!({"ids":cuts, "tempest":true, "cut":true, "weaponSet":0, "path":true}),
    );
    for (i, key) in ["ice", "snipe", "speed"].iter().enumerate() {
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
    // Only paid passives count. A ten-point cut qualifies at the default
    // limit, while an eleven-point cut appears only after raising it.
    let ten = call("report_candidates", json!({"cut":true, "depth":10}));
    let all = call("report_candidates", json!({"cut":true, "depth":null}));
    assert!(!ids.as_array().unwrap().contains(&json!(21274)));
    assert!(ten.as_array().unwrap().contains(&json!(21274)));
    assert!(!ten.as_array().unwrap().contains(&json!(42794)));
    assert!(all.as_array().unwrap().contains(&json!(42794)));
    for excluded in [38214, 635, 17386, 9654] {
        assert!(!all.as_array().unwrap().contains(&json!(excluded)));
    }
    let path = call(
        "report_deltas",
        json!({"ids":[21274,42794,38214,635,17386,9654], "tempest":true, "cut":true, "path":true, "depth":10}),
    );
    assert_eq!(path.as_array().unwrap().len(), 1);
    assert_eq!(path[0]["id"], 21274);
    assert_eq!(path[0]["cost"], 10);
    let branch = call("node_compare", json!({"id":21274}));
    assert_eq!(branch["pathMetrics"], path[0]["delta"]);
    // The tree itself still compares ascendancy nodes.
    let source = call("node_compare", json!({"id":635}));
    assert_eq!(
        source["pathMetrics"]["ice"].as_f64(),
        baseline["ice"].as_f64().map(|v| -v)
    );
    assert!(
        call("node_compare", json!({"id":38214}))["metrics"]["ice"]
            .as_f64()
            .unwrap()
            < 0.
    );
    // While-moving damage on III changes the footstep model only. The
    // fixture doesn't assume the player is always moving in Configuration.
    let candidate = json!({"id":36114, "weaponSet":3});
    let add = call("node_compare", candidate.clone());
    let moving = add["metrics"]["iceOnSlam"].as_f64().unwrap();
    assert!(moving > 0.);
    assert_eq!(add["metrics"]["ice"], 0);
    let remove = call("node_compare", json!({"id":17077,"weaponSet":1}));
    assert!(remove["metrics"]["iceOnSlam"].as_f64().unwrap() < 0.);
    assert_eq!(remove["metrics"]["ice"], 0);
    assert_eq!(report[0]["delta"]["iceOnSlam"], 0);
    let additions = call(
        "report_deltas",
        json!({"ids":[36114],"weaponSet":3,"cut":false,"tempest":true}),
    );
    assert_eq!(additions[0]["delta"], add["metrics"]);

    let item_diff = |params: Value| {
        call("item_tooltip", params)["lines"]
            .as_array()
            .unwrap()
            .iter()
            .find_map(|line| line.get("metrics").cloned())
            .unwrap_or(Value::Null)
    };
    let hammer = item_diff(json!({"itemId":1}));
    let bow = item_diff(json!({"itemId":2}));
    let shield = item_diff(json!({"itemId":4}));
    assert!(hammer["ice"].as_f64().unwrap() < 0.);
    assert!(hammer["iceOnSlam"].as_f64().unwrap() < 0.);
    assert_eq!(hammer["block"], 0);
    assert!(bow["snipe"].as_f64().unwrap() < 0.);
    assert!(bow["freeze"].as_f64().unwrap() < 0.);
    assert_eq!(bow["iceOnSlam"], 0);
    assert!(shield["block"].as_f64().unwrap() < 0.);
    assert!(shield["ehp"].as_f64().unwrap() < 0.);
    assert!(item_diff(json!({"itemId":1,"statDifferences":false})).is_null());
    let replacement =
        "Rarity: RARE\nCold Test\nFanatic Greathammer\nImplicits: 0\nAdds 60 to 120 Cold Damage";
    let preview = item_diff(json!({"raw":replacement}));
    assert_eq!(original, save(), "previews must not change the build");

    // Combatant is the Duelist version of Volatile Catalyst. Its shield
    // condition follows the active offhand, not the thrown two-hander.
    let combatant = json!({"id":11037, "weaponSet":3});
    let add_shield_damage = call("node_compare", combatant.clone());
    let add_path = call(
        "report_deltas",
        json!({"ids":[11037],"weaponSet":3,"cut":false,"tempest":true,"path":true,"depth":2}),
    );
    assert_eq!(add_path[0]["cost"], 2);
    assert_eq!(add_path[0]["delta"], add_shield_damage["pathMetrics"]);
    assert_eq!(
        call(
            "report_deltas",
            json!({"ids":[11037],"weaponSet":3,"cut":false,"tempest":true,"path":true,"depth":1}),
        ),
        json!([])
    );
    let gain = add_shield_damage["metrics"]["iceOnSlam"].as_f64().unwrap();
    assert!(gain > 0.);
    for key in ["ice", "snipe", "freeze"] {
        assert_eq!(add_shield_damage["metrics"][key], 0);
    }
    let shield_nodes = call(
        "report_deltas",
        json!({"ids":[11037,52796],"weaponSet":3,"cut":false,"tempest":true}),
    );
    assert_eq!(shield_nodes[0]["name"], "Combatant");
    assert_eq!(shield_nodes[0]["delta"], add_shield_damage["metrics"]);
    let small_gain = shield_nodes[1]["delta"]["iceOnSlam"].as_f64().unwrap();
    // PoB rounds the hit range before averaging the 10% and 20% cases.
    assert!(small_gain > 0. && (gain - 2. * small_gain).abs() < 1.);
    for set in [1, 2] {
        let inactive = call("node_compare", json!({"id":11037,"weaponSet":set}));
        assert_eq!(inactive["metrics"]["iceOnSlam"], 0);
        assert_eq!(inactive["metrics"]["ice"], 0);
    }
    call("tree_click", combatant.clone());
    let boosted = metrics();
    let predicted = baseline["iceOnSlam"].as_f64().unwrap()
        + add_shield_damage["pathMetrics"]["iceOnSlam"]
            .as_f64()
            .unwrap();
    assert!((boosted["iceOnSlam"].as_f64().unwrap() - predicted).abs() < 1e-6);
    let remove_shield = item_diff(json!({"itemId":4}));
    assert!((remove_shield["iceOnSlam"].as_f64().unwrap() + gain).abs() < 1e-6);
    assert_eq!(remove_shield["ice"], 0);
    let without_shield = save()
        .lines()
        .filter(|line| !line.contains(r#"name="Weapon 2 Set 3""#))
        .collect::<Vec<_>>()
        .join("\n");
    load(&without_shield);
    assert!((metrics()["iceOnSlam"].as_f64().unwrap() - predicted + gain).abs() < 1e-6);
    assert_eq!(call("node_compare", combatant)["metrics"]["iceOnSlam"], 0);
    assert!(
        (item_diff(json!({"itemId":4}))["iceOnSlam"]
            .as_f64()
            .unwrap()
            - gain)
            .abs()
            < 1e-6
    );
    load(EXAMPLE);

    call("tree_click", candidate);
    let allocated = metrics();
    let expected = baseline["iceOnSlam"].as_f64().unwrap() + moving;
    assert!((allocated["iceOnSlam"].as_f64().unwrap() - expected).abs() < 1e-6);
    assert_eq!(allocated["ice"], baseline["ice"]);
    load(&EXAMPLE.replace("Adds 30 to 60", "Adds 60 to 120"));
    let upgraded = metrics();
    for key in ["ice", "iceOnSlam"] {
        let predicted = baseline[key].as_f64().unwrap() + preview[key].as_f64().unwrap();
        assert!((upgraded[key].as_f64().unwrap() - predicted).abs() < 1e-6);
    }
    load(EXAMPLE);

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

    // Level 20 Overwhelming Presence gives 24% less elemental ailment
    // threshold and 25% less stun threshold. Snipe damage stays constant.
    let presence = EXAMPLE.replace(
        "</SkillSet>",
        r#"<Skill enabled="true" set1="true" set2="true" set3="true">
            <Gem enabled="true" quality="0" nameSpec="Overwhelming Presence" level="20"/>
          </Skill>
        </SkillSet>"#,
    );
    let stampede_stun = || {
        call("set_main_skill", json!({"index":1}));
        call("get_stats", json!({"fields":["HeavyStunBuildupAvg"]}))["stats"]["HeavyStunBuildupAvg"]
            .as_f64()
            .unwrap()
    };
    load(EXAMPLE);
    let base_stun = stampede_stun();
    let base_freeze = baseline["freeze"].as_f64().unwrap();
    load(&presence);
    let active = metrics();
    // PoB rounds the scaled threshold down to an integer.
    let active_freeze = active["freeze"].as_f64().unwrap();
    assert!((active_freeze / base_freeze - 1.0 / 0.76).abs() < 0.001);
    assert_eq!(active["snipe"], baseline["snipe"]);
    assert!((stampede_stun() / base_stun - 1.0 / 0.75).abs() < 0.001);

    // Set II keeps the aura when Stampede is selected on set III.
    call(
        "set_socket_group",
        json!({"index":7, "weaponSets":[false,true,false]}),
    );
    assert_eq!(stampede_stun(), base_stun);
    assert_eq!(metrics()["freeze"], active["freeze"]);
    call(
        "set_gem",
        json!({"groupIndex":7, "gemIndex":1, "quality":20}),
    );
    assert!(metrics()["freeze"].as_f64().unwrap() > active_freeze);
    call(
        "set_socket_group",
        json!({"index":7, "weaponSets":[true,false,false]}),
    );
    assert_eq!(metrics()["freeze"], baseline["freeze"]);

    // Compare at the same distance because accuracy also changes with range.
    let distant_freeze = || {
        call("set_config", json!({"var":"enemyDistance", "value":50}));
        metrics()["freeze"].clone()
    };
    load(&presence);
    let distant = distant_freeze();
    load(EXAMPLE);
    assert_eq!(distant, distant_freeze());

    call("new_build", json!({"name": "Ordinary"}));
    assert!(metrics().is_null());
}
