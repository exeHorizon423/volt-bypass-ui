use super::*;
use crate::{assets::Assets, blocks::BlockFacts, items::Items};

#[test]
fn renames_ids_keys_and_states() {
    let mut r = Rename::new("minecraft:iron_block", "ruby:ruby_block");
    r.states = 10..12;
    r.first = 100;
    assert_eq!(
        r.string("minecraft:iron_block").as_deref(),
        Some("ruby:ruby_block")
    );
    assert_eq!(
        r.string("Block{minecraft:iron_block}").as_deref(),
        Some("Block{ruby:ruby_block}")
    );
    assert_eq!(
        r.string("block.minecraft.iron_block").as_deref(),
        Some("block.ruby.ruby_block")
    );
    assert_eq!(r.string("minecraft:iron_blocks"), None);
    assert_eq!(r.string("block.minecraft.iron_bars"), None);
    assert_eq!(
        (r.id(9), r.id(10), r.id(11), r.id(12)),
        (None, Some(100), Some(101), None)
    );
}

#[test]
fn json_keeps_key_order_and_numbers() {
    let text = r#"{"z":1,"a":[0.6,5.0,-1,{"m":null,"b":true}],"k":"v"}"#;
    let doc: J = serde_json::from_str(text).unwrap();
    assert_eq!(serde_json::to_string(&doc).unwrap(), text);
}

#[test]
fn item_components_patch_the_template_entry() {
    let mut entry: J =
        serde_json::from_str(r#"{"minecraft:max_damage": 250, "minecraft:repairable": {}}"#)
            .unwrap();
    let known: BTreeSet<String> = [
        "minecraft:max_damage",
        "minecraft:repairable",
        "minecraft:food",
    ]
    .map(str::to_owned)
    .into();
    let patch = |text: &str| -> Vec<(String, J)> {
        let J::Obj(o) = serde_json::from_str(text).unwrap() else {
            unreachable!()
        };
        o
    };
    patch_components(
        &mut entry,
        &patch(r#"{"minecraft:max_damage": 900, "!minecraft:repairable": {}, "minecraft:food": {"nutrition": 4}}"#),
        &known,
    )
    .unwrap();
    assert_eq!(
        serde_json::to_string(&entry).unwrap(),
        r#"{"minecraft:max_damage":900,"minecraft:food":{"nutrition":4}}"#
    );
    for typo in [r#"{"minecraft:fod": {}}"#, r#"{"!minecraft:fod": {}}"#] {
        let e = patch_components(&mut entry, &patch(typo), &known).unwrap_err();
        assert_eq!(e, "minecraft:fod is no component a vanilla item has");
    }
}

/// A block item's patch goes over its template block's item, and a type no
/// vanilla item has fails the build.
#[test]
fn block_items_patch_their_template_item() {
    let scratch = std::env::temp_dir().join(format!("horizon-block-item-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let base = scratch.join("base");
    fs::create_dir_all(&base).unwrap();
    fs::write(
        base.join("facts.json"),
        r#"{"states": [["minecraft:iron_block"]], "defaults": {"minecraft:iron_block": 0}}"#,
    )
    .unwrap();
    fs::write(
        base.join("gameplay-facts.json"),
        r#"{"states": [{"item": "minecraft:iron_block"}]}"#,
    )
    .unwrap();
    let items = r##"{"minecraft:iron_block": {"minecraft:max_stack_size": 64,
        "minecraft:item_name": {"translate": "block.minecraft.iron_block"}},
        "minecraft:netherite_block": {"minecraft:damage_resistant": {"types": "#minecraft:is_fire"}}}"##;
    let block = |dir: &str, components: &str| {
        folder_mod(
            &scratch.join(dir),
            &[
                ("horizon-mod.toml", &manifest("ruby", "")),
                (
                    "data/ruby/horizon/block/ruby_block.json",
                    &format!(
                        r#"{{"template": "minecraft:iron_block", "components": {components}}}"#
                    ),
                ),
            ],
        )
    };
    let mods = [block(
        "ruby",
        r##"{"minecraft:max_stack_size": 16, "minecraft:damage_resistant": {"types": "#minecraft:is_fire"}}"##,
    )];
    let mut doc: J = serde_json::from_str(items).unwrap();
    Plan::new(&base, &mods)
        .unwrap()
        .json("items.json", &mut doc)
        .unwrap();
    let doc: serde_json::Value = serde_json::to_value(&doc).unwrap();
    assert_eq!(
        doc["ruby:ruby_block"],
        serde_json::json!({"minecraft:max_stack_size": 16,
            "minecraft:item_name": {"translate": "block.ruby.ruby_block"},
            "minecraft:damage_resistant": {"types": "#minecraft:is_fire"}})
    );
    assert_eq!(doc["minecraft:iron_block"]["minecraft:max_stack_size"], 64);
    let mods = [block("typo", r#"{"minecraft:fod": {}}"#)];
    let mut doc: J = serde_json::from_str(items).unwrap();
    let e = Plan::new(&base, &mods)
        .unwrap()
        .json("items.json", &mut doc)
        .unwrap_err();
    assert_eq!(
        e.to_string(),
        "ruby:ruby_block: minecraft:fod is no component a vanilla item has"
    );
    fs::remove_dir_all(scratch).unwrap();
}

#[test]
fn tags_merge_without_repeats() {
    let vanilla = r#"{"values": ["minecraft:stone"]}"#;
    let more = [
        J::Str("ruby:ruby_block".into()),
        J::Str("minecraft:stone".into()),
    ];
    let merged: serde_json::Value =
        serde_json::from_str(&merge_tag(Some(vanilla), &more, "t").unwrap()).unwrap();
    assert_eq!(
        merged["values"],
        serde_json::json!(["minecraft:stone", "ruby:ruby_block"])
    );
}

/// Registry IDs and state IDs must not depend on package discovery order.
#[test]
fn allocated_ids_follow_mod_and_entry_order_after_vanilla() {
    let scratch = std::env::temp_dir().join(format!("horizon-mod-order-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let base = scratch.join("base");
    fs::create_dir_all(&base).unwrap();
    fs::write(
        base.join("facts.json"),
        r#"{"states": [["minecraft:iron_block"], ["minecraft:iron_block"], ["minecraft:stone"]],
            "defaults": {"minecraft:iron_block": 0, "minecraft:stone": 2}}"#,
    )
    .unwrap();
    fs::write(
        base.join("gameplay-facts.json"),
        r#"{"states": [{"item":"minecraft:iron_block"}, {"item":"minecraft:iron_block"},
            {"item":"minecraft:stone"}]}"#,
    )
    .unwrap();
    fs::write(
        base.join("items.json"),
        r#"{"minecraft:stone": {}, "minecraft:iron_block": {}}"#,
    )
    .unwrap();
    fs::write(
        base.join("registries.json"),
        r#"{"minecraft:item":{"entries":{"minecraft:stone":{"protocol_id":4},
            "minecraft:iron_block":{"protocol_id":9}}},
            "minecraft:block":{"entries":{"minecraft:stone":{"protocol_id":7},
            "minecraft:iron_block":{"protocol_id":11}}},
            "minecraft:mob_effect":{"entries":{"minecraft:speed":{"protocol_id":0},
            "minecraft:luck":{"protocol_id":25}}}}"#,
    )
    .unwrap();
    fs::create_dir_all(base.join("assets/minecraft/blockstates")).unwrap();
    fs::write(
        base.join("assets/minecraft/blockstates/iron_block.json"),
        "{}",
    )
    .unwrap();
    fs::write(base.join("assets/minecraft/blockstates/stone.json"), "{}").unwrap();
    let ruby = folder_mod(
        &scratch.join("ruby"),
        &[
            ("horizon-mod.toml", &manifest("ruby", "")),
            (
                "data/ruby/horizon/block/zblock.json",
                r#"{"template":"minecraft:stone"}"#,
            ),
            (
                "data/ruby/horizon/item/aitem.json",
                r#"{"template":"minecraft:stone"}"#,
            ),
            (
                "data/ruby/horizon/mob_effect/glow.json",
                r#"{"category":"beneficial","color":16711680}"#,
            ),
        ],
    );
    let alpha = folder_mod(
        &scratch.join("alpha"),
        &[
            ("horizon-mod.toml", &manifest("alpha", "")),
            (
                "data/alpha/horizon/block/zblock.json",
                r#"{"template":"minecraft:iron_block"}"#,
            ),
            (
                "data/alpha/horizon/item/aitem.json",
                r#"{"template":"minecraft:stone"}"#,
            ),
            (
                "data/alpha/horizon/mob_effect/zap.json",
                r#"{"category":"harmful","color":255}"#,
            ),
            (
                "data/alpha/horizon/mob_effect/dull.json",
                r#"{"category":"neutral","color":0}"#,
            ),
        ],
    );
    let mut mods = vec![ruby, alpha];
    for index in 0..2 {
        let plan = Plan::new(&base, &mods).unwrap();
        let blocks: Vec<_> = plan
            .blocks
            .iter()
            .map(|block| {
                (
                    block.decl.id.as_str(),
                    block.rename.first,
                    block.rename.states.len(),
                )
            })
            .collect();
        assert_eq!(blocks, [("alpha:zblock", 3, 2), ("ruby:zblock", 5, 1)]);
        let items: Vec<_> = plan
            .items
            .iter()
            .map(|item| item.rename.to.as_str())
            .collect();
        assert_eq!(
            items,
            ["alpha:aitem", "alpha:zblock", "ruby:aitem", "ruby:zblock"]
        );

        // Exercise the same registry rewrite the game and server read.
        let mut registry: J = serde_json::from_str(
            r#"{"minecraft:item":{"entries":{"minecraft:stone":{"protocol_id":4},
                "minecraft:iron_block":{"protocol_id":9}}},
                "minecraft:block":{"entries":{"minecraft:stone":{"protocol_id":7},
                "minecraft:iron_block":{"protocol_id":11}}},
                "minecraft:mob_effect":{"entries":{"minecraft:speed":{"protocol_id":0},
                "minecraft:luck":{"protocol_id":25}}}}"#,
        )
        .unwrap();
        plan.json("registries.json", &mut registry).unwrap();
        let registry: serde_json::Value =
            serde_json::from_str(&serde_json::to_string(&registry).unwrap()).unwrap();
        let id = |kind: &str, name: &str| {
            registry[kind]["entries"][name]["protocol_id"]
                .as_u64()
                .unwrap()
        };
        assert_eq!(id("minecraft:item", "minecraft:stone"), 4);
        assert_eq!(id("minecraft:item", "minecraft:iron_block"), 9);
        assert_eq!(id("minecraft:item", "alpha:aitem"), 10);
        assert_eq!(id("minecraft:item", "alpha:zblock"), 11);
        assert_eq!(id("minecraft:item", "ruby:aitem"), 12);
        assert_eq!(id("minecraft:item", "ruby:zblock"), 13);
        assert_eq!(id("minecraft:block", "minecraft:stone"), 7);
        assert_eq!(id("minecraft:block", "minecraft:iron_block"), 11);
        assert_eq!(id("minecraft:block", "alpha:zblock"), 12);
        assert_eq!(id("minecraft:block", "ruby:zblock"), 13);
        assert_eq!(id("minecraft:mob_effect", "minecraft:luck"), 25);
        assert_eq!(id("minecraft:mob_effect", "alpha:dull"), 26);
        assert_eq!(id("minecraft:mob_effect", "alpha:zap"), 27);
        assert_eq!(id("minecraft:mob_effect", "ruby:glow"), 28);

        // `/effect` and the mob_effect arguments check ids against this table.
        let mut commands: J = serde_json::from_str(
            r#"{"blocks":[],"items":[],"effects":["minecraft:speed"],
                "by_registry":{"minecraft:mob_effect":{"ids":["minecraft:speed"]}}}"#,
        )
        .unwrap();
        plan.json("command-registries.json", &mut commands).unwrap();
        let commands: serde_json::Value =
            serde_json::from_str(&serde_json::to_string(&commands).unwrap()).unwrap();
        let want = ["minecraft:speed", "alpha:dull", "alpha:zap", "ruby:glow"];
        assert_eq!(commands["effects"], serde_json::json!(want));
        assert_eq!(
            commands["by_registry"]["minecraft:mob_effect"]["ids"],
            serde_json::json!(want)
        );
        drop(plan);

        let output = scratch.join(format!("output-{index}"));
        build(&base, &mods, &output).unwrap();
        let built: serde_json::Value =
            serde_json::from_slice(&fs::read(output.join("registries.json")).unwrap()).unwrap();
        assert_eq!(
            built, registry,
            "the built root must use the tested allocation"
        );
        mods.reverse();
    }
    fs::remove_dir_all(scratch).unwrap();
}

fn prepared() -> Option<PathBuf> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    [
        manifest.join("../../.local/horizon-client/26.3"),
        manifest.join("../../../../.local/horizon-client/26.3"),
    ]
    .into_iter()
    .find(|root| root.join("gameplay-facts.json").exists())
}

/// A content mod folder: a full block, a door and an item-less glass from
/// templates, items, a recipe, a vanilla tag addition and a language file.
fn ruby_mod(dir: &Path) -> ContentMod {
    let files: [(&str, &str); 11] = [
        (
            "horizon-mod.toml",
            "id = \"ruby\"\nname = \"Ruby\"\nversion = \"0.1.0\"\napi = \"0.2\"\nside = \"both\"\ncapabilities = [\"registries\"]\n",
        ),
        (
            "data/ruby/horizon/block/ruby_block.json",
            r##"{"template": "minecraft:iron_block", "properties": {"hardness": 4.0, "light": 3,
                "sounds": "minecraft:amethyst_block", "map_color": 28, "friction": 0.8},
                "components": {"minecraft:max_stack_size": 16,
                    "minecraft:damage_resistant": {"types": "#minecraft:is_fire"}}}"##,
        ),
        (
            "data/ruby/horizon/block/ruby_door.json",
            r#"{"template": "minecraft:oak_door"}"#,
        ),
        (
            "data/ruby/horizon/block/ruby_glass.json",
            r#"{"template": "minecraft:glass", "item": false}"#,
        ),
        (
            "data/ruby/horizon/item/ruby.json",
            r#"{"template": "minecraft:diamond", "max_stack_size": 16, "rarity": "rare"}"#,
        ),
        (
            "data/ruby/horizon/item/ruby_sword.json",
            r#"{"template": "minecraft:iron_sword", "components": {"minecraft:max_damage": 900,
                "minecraft:attribute_modifiers": [{"type": "minecraft:attack_damage",
                    "id": "minecraft:base_attack_damage", "amount": 7.0,
                    "operation": "add_value", "slot": "mainhand"}],
                "!minecraft:repairable": {}}}"#,
        ),
        (
            "data/ruby/horizon/item/ruby_stew.json",
            r#"{"template": "minecraft:mushroom_stew", "crafting_remainder": "minecraft:bowl"}"#,
        ),
        (
            "data/ruby/recipe/ruby_from_stew.json",
            r#"{"type": "minecraft:crafting_shapeless", "category": "misc",
                "ingredients": ["ruby:ruby_stew"], "result": {"id": "ruby:ruby"}}"#,
        ),
        // Carried-over tags name blocks left out and other mods' ids too.
        (
            "data/minecraft/tags/block/mineable/pickaxe.json",
            r##"{"values": ["ruby:ruby_block", "ruby:left_out", "othermod:thing",
                {"id": "othermod:optional", "required": false}, "#c:storage_blocks/ruby"]}"##,
        ),
        (
            "data/c/tags/item/gems/ruby.json",
            r#"{"values": ["ruby:ruby", "othermod:ruby"]}"#,
        ),
        (
            "assets/ruby/lang/en_us.json",
            r#"{"block.ruby.ruby_block": "Block of Ruby"}"#,
        ),
    ];
    for (name, text) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let package = horizon_mods::Package::read(dir).unwrap();
    ContentMod {
        id: "ruby".into(),
        content: Content::read(dir, &package.manifest).unwrap(),
    }
}

/// The overlay over the real prepared resources: every loader reads it, the
/// new blocks behave like their templates with the overrides, and vanilla's
/// states are where they were.
#[test]
#[ignore = "full content root: CI and pr_ready run it"]
fn content_root_loads_with_every_table() {
    let Some(base) = prepared() else {
        return;
    };
    let scratch = std::env::temp_dir().join(format!("horizon-mod-content-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let m = ruby_mod(&scratch.join("ruby"));
    // The base as a relative path (cargo runs tests in the crate's folder):
    // the overlay's links still resolve.
    let relative = Path::new("../../.local/horizon-client/26.3");
    let root = resource_root(relative, std::slice::from_ref(&m), &scratch.join("cache")).unwrap();
    assert_ne!(root, base);

    let vanilla = Assets::load(&base).unwrap();
    let assets = Assets::load(&root).unwrap();
    let (old, new) = (vanilla.registry, assets.registry);
    let n = old.len() as u32;
    let iron = old.default_state("minecraft:iron_block").unwrap();
    let door = old.default_state("minecraft:oak_door").unwrap();
    let door_first = (0..n)
        .map(BlockStateId)
        .find(|&s| old.state(s).unwrap().name == "minecraft:oak_door")
        .unwrap();
    // Vanilla keeps its ids; blocks come after, sorted: ruby_block, ruby_door, ruby_glass.
    assert_eq!(new.len(), old.len() + 1 + 64 + 1);
    assert_eq!(new.default_state("minecraft:iron_block"), Some(iron));
    let ruby = new.default_state("ruby:ruby_block").unwrap();
    assert_eq!(ruby, BlockStateId(n));
    let ruby_door = new.default_state("ruby:ruby_door").unwrap();
    assert_eq!(ruby_door, BlockStateId(n + 1 + (door.0 - door_first.0)));
    assert_eq!(
        new.default_state("ruby:ruby_glass"),
        Some(BlockStateId(n + 65))
    );
    // Network ids: the new items and blocks follow vanilla's in the registries report, which
    // the game and its server both read (a missing one travels as air).
    let report = |root: &Path| {
        horizon_protocol::registry::Builtin::load(&root.join("registries.json")).unwrap()
    };
    let (vanilla_ids, ids) = (report(&base), report(&root));
    let item = |b: &horizon_protocol::registry::Builtin, name: &str| {
        b.get("minecraft:item").and_then(|r| r.id(name))
    };
    let vanilla_items = (0..)
        .take_while(|&i| vanilla_ids.get("minecraft:item").unwrap().name(i).is_some())
        .count() as i32;
    assert_eq!(
        item(&ids, "minecraft:stone"),
        item(&vanilla_ids, "minecraft:stone")
    );
    let ruby_item = item(&ids, "ruby:ruby_block").unwrap();
    assert!(ruby_item >= vanilla_items, "{ruby_item} < {vanilla_items}");
    assert_eq!(
        ids.get("minecraft:item").unwrap().name(ruby_item),
        Some("ruby:ruby_block")
    );
    assert!(item(&ids, "ruby:ruby_glass").is_none(), "no item declared");
    assert!(
        ids.get("minecraft:block")
            .unwrap()
            .id("ruby:ruby_glass")
            .is_some()
    );

    let old_facts = BlockFacts::load(&base, old).unwrap();
    let facts = BlockFacts::load(&root, new).unwrap();
    let shared_json: serde_json::Value = serde_json::from_reader(std::io::BufReader::new(
        fs::File::open(root.join("block-behaviours.json")).unwrap(),
    ))
    .unwrap();
    let (shared_facts, shared_behaviours) =
        BlockFacts::load_with_behaviours(&root, new, &shared_json).unwrap();
    let independent_behaviours = horizon_world::level::Behaviours::load(new, &root).unwrap();
    let (deferred_facts, gameplay) =
        BlockFacts::load_with_projection(&root, new, &shared_json).unwrap();
    let deferred_behaviours =
        horizon_world::level::Behaviours::load_with_gameplay(new, &root, &shared_json, &gameplay)
            .unwrap();
    assert_eq!(shared_facts.states.len(), facts.states.len());
    for state in [ruby, ruby_door, BlockStateId(n + 65)] {
        assert_eq!(shared_facts.get(state).hardness, facts.get(state).hardness);
        assert_eq!(
            deferred_facts.get(state).hardness,
            facts.get(state).hardness
        );
        assert_eq!(deferred_facts.get(state).classes, facts.get(state).classes);
        assert_eq!(
            deferred_behaviours.facts(state).flags,
            independent_behaviours.facts(state).flags
        );
        assert_eq!(
            deferred_behaviours.data(state).sounds.place,
            independent_behaviours.data(state).sounds.place
        );
        assert_eq!(shared_facts.get(state).emission, facts.get(state).emission);
        assert_eq!(shared_facts.get(state).classes, facts.get(state).classes);
        assert_eq!(
            shared_behaviours.facts(state).flags,
            independent_behaviours.facts(state).flags,
        );
        assert_eq!(
            shared_behaviours.data(state).sounds.place,
            independent_behaviours.data(state).sounds.place,
        );
    }

    let (a, b) = (old_facts.get(iron), facts.get(ruby));
    assert_eq!((b.hardness, b.emission, b.friction), (4.0, 3, 0.8));
    assert_eq!(b.explosion_resistance, a.explosion_resistance);
    assert_eq!(b.outline, a.outline);
    assert_eq!(b.classes, a.classes);
    assert_eq!(&*b.item, "ruby:ruby_block");
    assert_eq!(b.map_color, 28);
    let amethyst = old_facts.get(old.default_state("minecraft:amethyst_block").unwrap());
    assert_eq!(b.sounds.break_sound, amethyst.sounds.break_sound);
    for i in 0..64 {
        let (v, m) = (
            old_facts.get(BlockStateId(door_first.0 + i)),
            facts.get(BlockStateId(n + 1 + i)),
        );
        assert_eq!(
            (v.outline.clone(), v.hardness, v.classes.clone()),
            (m.outline.clone(), m.hardness, m.classes.clone())
        );
        assert_eq!(&*m.name, "ruby:ruby_door");
    }
    let glass = facts.get(BlockStateId(n + 65));
    assert_eq!(&*glass.item, "minecraft:air");
    // Vanilla's own rows are untouched.
    assert_eq!(facts.get(iron).hardness, a.hardness);
    assert_eq!(&*facts.get(iron).name, "minecraft:iron_block");

    let items = Items::load(&root, new, &facts, &PackOverlay::NONE).unwrap();
    let ruby_block = &items.items["ruby:ruby_block"];
    assert_eq!(ruby_block.block, Some(ruby));
    let iron_block = &items.items["minecraft:iron_block"];
    assert_eq!((ruby_block.max_stack, iron_block.max_stack), (16, 64));
    assert!(ruby_block.fire_resistant && !iron_block.fire_resistant);
    let gem = &items.items["ruby:ruby"];
    assert_eq!(gem.max_stack, 16);
    let sword = &items.items["ruby:ruby_sword"];
    let iron_sword = &items.items["minecraft:iron_sword"];
    assert_eq!((sword.max_damage, iron_sword.max_damage), (900, 250));
    assert_eq!(sword.modifiers.len(), 1);
    assert_eq!(sword.modifiers[0].2, 7.0);
    assert_eq!(sword.tool.len(), iron_sword.tool.len());
    // The stew leaves its bowl in the grid; vanilla's stew leaves none.
    let stew = &items.items["ruby:ruby_stew"];
    assert_eq!(stew.crafting_remainder.as_deref(), Some("minecraft:bowl"));
    assert_eq!(
        items.items["minecraft:mushroom_stew"].crafting_remainder,
        None
    );
    let recipes = crate::crafting::Recipes::load(&root, &items, &PackOverlay::NONE).unwrap();
    let grid = [
        Some(crate::items::ItemStack::new("ruby:ruby_stew", 1)),
        None,
        None,
        None,
    ];
    let (id, result) = recipes.find(&grid, 2).unwrap();
    assert_eq!(&*result.item, "ruby:ruby");
    let rest = recipes.remainders(id, &grid, 2);
    assert_eq!(rest[0].as_ref().map(|s| &*s.item), Some("minecraft:bowl"));
    assert!(!items.items.contains_key("ruby:ruby_glass"));
    let pickaxe = &items.block_tags["minecraft:mineable/pickaxe"];
    assert!(pickaxe.contains("ruby:ruby_block"));
    assert!(!pickaxe.contains("ruby:left_out") && !pickaxe.contains("othermod:thing"));
    assert!(pickaxe.contains("minecraft:stone"));
    // Convention tags load, with the ids nobody registers dropped.
    assert_eq!(items.item_tag_order["c:gems/ruby"], ["ruby:ruby"]);

    crate::collisions::load(&root, new).unwrap();
    crate::models::load_visibility(&root, new).unwrap();
    crate::light::LightTables::load(&root, new, &facts).unwrap();
    crate::motion::MotionResources::load(&root, &assets).unwrap();
    horizon_world::worldgen::generator::GeneratorData::load(&root.join("worldgen"), new).unwrap();
    assert!(root.join("assets/ruby/lang/en_us.json").is_file());
    // Blocks without a blockstate of their own take their template's.
    assert_eq!(
        fs::read(root.join("assets/ruby/blockstates/ruby_door.json")).unwrap(),
        fs::read(base.join("assets/minecraft/blockstates/oak_door.json")).unwrap()
    );

    // The base root was only read.
    assert!(
        fs::symlink_metadata(base.join("facts.json"))
            .unwrap()
            .is_file()
    );
    fs::remove_dir_all(&scratch).unwrap();
}

#[test]
fn refuses_unknown_templates_and_vanilla_ids() {
    let Some(base) = prepared() else {
        return;
    };
    let scratch = std::env::temp_dir().join(format!("horizon-mod-refuse-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let mut m = ruby_mod(&scratch.join("ruby"));
    m.content.blocks[0].template = "minecraft:not_a_block".into();
    let e = build(&base, std::slice::from_ref(&m), &scratch.join("out")).unwrap_err();
    assert!(e.to_string().contains("is not a block"), "{e}");
    m.content.blocks[0].template = "minecraft:iron_block".into();
    let stew = m
        .content
        .items
        .iter_mut()
        .find(|i| i.id == "ruby:ruby_stew");
    stew.unwrap().crafting_remainder = Some("minecraft:bowll".into());
    let e = build(&base, std::slice::from_ref(&m), &scratch.join("out")).unwrap_err();
    assert!(
        e.to_string()
            .contains(r#"crafting_remainder "minecraft:bowll" is not an item"#),
        "{e}"
    );
    fs::remove_dir_all(&scratch).unwrap();
}

#[test]
fn refuses_more_states_than_a_world_holds() {
    let Some(base) = prepared() else {
        return;
    };
    let scratch = std::env::temp_dir().join(format!("horizon-mod-states-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let mut m = ruby_mod(&scratch.join("ruby"));
    // Redstone wire has 1296 states: 810 copies pass 2^20 with any game.
    let mut wire = m.content.blocks[0].clone();
    wire.template = "minecraft:redstone_wire".into();
    for i in 0..810 {
        let mut b = wire.clone();
        b.id = format!("ruby:wire_{i}");
        m.content.blocks.push(b);
    }
    let e = build(&base, std::slice::from_ref(&m), &scratch.join("out")).unwrap_err();
    assert!(
        e.to_string()
            .contains("more than the 1048576 a world can hold"),
        "{e}"
    );
    assert!(e.to_string().contains("the mods: ruby "), "{e}");
    fs::remove_dir_all(&scratch).unwrap();
}

#[test]
fn builds_past_sixteen_bit_states() {
    let Some(base) = prepared() else {
        return;
    };
    let scratch = std::env::temp_dir().join(format!("horizon-mod-wide-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let mut m = ruby_mod(&scratch.join("ruby"));
    // 40 redstone wires: 51,840 states, past 65,536 with vanilla's 35,723.
    let mut wire = m.content.blocks[0].clone();
    wire.template = "minecraft:redstone_wire".into();
    for i in 0..40 {
        let mut b = wire.clone();
        b.id = format!("ruby:wire_{i}");
        m.content.blocks.push(b);
    }
    build(&base, std::slice::from_ref(&m), &scratch.join("out")).unwrap();
    fs::remove_dir_all(&scratch).unwrap();
}

#[test]
fn no_content_keeps_the_base_root() {
    let base = Path::new("/nonexistent/base");
    assert_eq!(
        resource_root(base, &[], Path::new("/nonexistent/cache")).unwrap(),
        base
    );
}

use horizon_world::loot::PackOverlay;
use horizon_world::registry::BlockStateId;

#[test]
#[ignore = "full content root: CI and pr_ready run it"]
fn shared_behaviour_document_matches_independent_loaders() {
    let Some(root) = prepared() else { return };
    let assets = Assets::load(&root).expect("assets");
    let doc: serde_json::Value = serde_json::from_reader(std::io::BufReader::new(
        std::fs::File::open(root.join("block-behaviours.json")).unwrap(),
    ))
    .unwrap();
    let original = BlockFacts::load(&root, assets.registry).unwrap();
    let (shared, b) = BlockFacts::load_with_behaviours(&root, assets.registry, &doc).unwrap();
    let (deferred_facts, projection) =
        BlockFacts::load_with_projection(&root, assets.registry, &doc).unwrap();
    let deferred = horizon_world::level::Behaviours::load_with_gameplay(
        assets.registry,
        &root,
        &doc,
        &projection,
    )
    .unwrap();
    assert_eq!(deferred_facts.states.len(), shared.states.len());
    assert_eq!(original.states.len(), shared.states.len());
    for (a, b) in original.states.iter().zip(&shared.states) {
        assert_eq!(a.classes, b.classes);
        assert_eq!(a.legacy_solid, b.legacy_solid);
        assert_eq!(a.sturdy_full, b.sturdy_full);
        assert_eq!(a.emission, b.emission);
        assert_eq!(a.dampening, b.dampening);
        assert_eq!(a.hardness, b.hardness);
        assert_eq!(a.sounds.volume, b.sounds.volume);
        assert_eq!(a.sounds.pitch, b.sounds.pitch);
    }
    let a = horizon_world::level::Behaviours::load(assets.registry, &root).unwrap();
    for id in 0..assets.registry.len() {
        let state = horizon_world::registry::BlockStateId(id as u32);
        let (a_state, b_state) = (a.facts(state), b.facts(state));
        let deferred_state = deferred.facts(state);
        assert_eq!(b_state.flags, deferred_state.flags);
        assert_eq!(b_state.emission, deferred_state.emission);
        assert_eq!(b_state.dampening, deferred_state.dampening);
        assert_eq!(b_state.hardness, deferred_state.hardness);
        assert_eq!(b_state.push, deferred_state.push);
        assert_eq!(a_state.flags, b_state.flags);
        assert_eq!(a_state.sturdy, b_state.sturdy);
        assert_eq!(a_state.weak, b_state.weak);
        assert_eq!(a_state.strong, b_state.strong);
        assert_eq!(a_state.fluid, b_state.fluid);
        assert_eq!(a_state.emission, b_state.emission);
        assert_eq!(a_state.dampening, b_state.dampening);
        assert_eq!(a_state.hardness, b_state.hardness);
        assert_eq!(a_state.push, b_state.push);
        assert_eq!(a_state.instrument, b_state.instrument);
        assert_eq!(a_state.shape, b_state.shape);
        let (a_sound, b_sound) = (&a.data(state).sounds, &b.data(state).sounds);
        assert_eq!(a_sound.volume, b_sound.volume);
        assert_eq!(a_sound.pitch, b_sound.pitch);
        assert_eq!(a_sound.place, b_sound.place);
        assert_eq!(a_sound.break_, b_sound.break_);
        assert_eq!(a_sound.fall, b_sound.fall);
    }
}

#[cfg(unix)]
#[test]
#[ignore = "full content root: CI and pr_ready run it"]
fn independent_reloads_read_changed_behaviour_json_and_report_invalid_files() {
    let Some(base) = prepared() else { return };
    let scratch = std::env::temp_dir().join(format!("horizon-json-reloads-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    fs::create_dir_all(&scratch).unwrap();
    // Keep the remaining resource tree intact without copying a huge prepared client.
    for entry in fs::read_dir(&base).unwrap() {
        let entry = entry.unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(entry.path(), scratch.join(entry.file_name())).unwrap();
    }
    let assets = Assets::load(&base).unwrap();
    let registry = assets.registry;
    let original = fs::read(base.join("block-behaviours.json")).unwrap();
    fs::remove_file(scratch.join("block-behaviours.json")).unwrap();
    fs::write(scratch.join("block-behaviours.json"), &original).unwrap();
    // Independent facts and behaviours can load first, followed by paired data.
    let independent_first = BlockFacts::load(&scratch, registry).unwrap();
    let independent_world_first =
        horizon_world::level::Behaviours::load(registry, &scratch).unwrap();
    let (facts, paired_world) = BlockFacts::load_pair(&scratch, registry).unwrap();
    assert_eq!(facts.states.len(), registry.len());
    for state in [0, 1, registry.len() - 1] {
        let state = horizon_world::registry::BlockStateId(state as u32);
        assert_eq!(
            facts.get(state).classes,
            independent_first.get(state).classes
        );
        assert_eq!(
            facts.get(state).sounds.place,
            independent_first.get(state).sounds.place
        );
        assert_eq!(
            paired_world.facts(state).flags,
            independent_world_first.facts(state).flags
        );
    }

    // Override one exported state bit at the same path and verify that a later
    // independent and paired read sees it while the original resource root does not.
    let mut changed: serde_json::Value = serde_json::from_slice(&original).unwrap();
    let original_bits = changed["states"][0][1].as_u64().unwrap();
    changed["states"][0][1] = (original_bits ^ 1).into();
    fs::write(
        scratch.join("block-behaviours.json"),
        serde_json::to_vec(&changed).unwrap(),
    )
    .unwrap();
    let changed_pair = BlockFacts::load_pair(&scratch, registry).unwrap();
    let changed_independent = BlockFacts::load(&scratch, registry).unwrap();
    let base_facts = BlockFacts::load(&base, registry).unwrap();
    let state = horizon_world::registry::BlockStateId(0);
    assert_ne!(
        changed_pair.0.get(state).legacy_solid,
        base_facts.get(state).legacy_solid
    );
    assert_eq!(
        changed_pair.0.get(state).legacy_solid,
        changed_independent.get(state).legacy_solid
    );
    // The world loader sees the same overridden legacy solidity flag.
    let changed_world = horizon_world::level::Behaviours::load(registry, &scratch).unwrap();
    assert_eq!(
        changed_world.facts(state).flags & 1 != 0,
        changed_pair.0.get(state).legacy_solid
    );

    fs::write(scratch.join("block-behaviours.json"), b"{").unwrap();
    let paired_error = BlockFacts::load_pair(&scratch, registry)
        .err()
        .unwrap()
        .to_string();
    let independent_error = BlockFacts::load(&scratch, registry)
        .err()
        .unwrap()
        .to_string();
    assert_eq!(paired_error, independent_error);
    assert!(horizon_world::level::Behaviours::load(registry, &scratch).is_err());

    fs::write(scratch.join("block-behaviours.json"), b"{}").unwrap();
    assert!(BlockFacts::load_pair(&scratch, registry).is_err());
    assert!(BlockFacts::load(&scratch, registry).is_err());
    assert!(horizon_world::level::Behaviours::load(registry, &scratch).is_err());

    fs::write(scratch.join("block-behaviours.json"), original).unwrap();
    assert_eq!(
        BlockFacts::load_pair(&scratch, registry)
            .unwrap()
            .0
            .states
            .len(),
        registry.len()
    );
    fs::remove_file(scratch.join("gameplay-facts.json")).unwrap();
    fs::write(scratch.join("gameplay-facts.json"), b"{\"states\":[]}").unwrap();
    assert!(BlockFacts::load_pair(&scratch, registry).is_err());
    assert!(BlockFacts::load(&scratch, registry).is_err());
    assert!(horizon_world::level::Behaviours::load(registry, &scratch).is_err());
    fs::write(scratch.join("gameplay-facts.json"), b"{").unwrap();
    assert!(BlockFacts::load_pair(&scratch, registry).is_err());
    assert!(BlockFacts::load(&scratch, registry).is_err());
    assert!(horizon_world::level::Behaviours::load(registry, &scratch).is_err());
    fs::write(
        scratch.join("gameplay-facts.json"),
        fs::read(base.join("gameplay-facts.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        BlockFacts::load_pair(&scratch, registry)
            .unwrap()
            .0
            .states
            .len(),
        registry.len()
    );
    fs::remove_dir_all(&scratch).unwrap();
}

/// A built root is kept for later starts, and built again when a mod's
/// files change.
#[test]
#[ignore = "full content root: CI and pr_ready run it"]
fn content_root_is_reused_until_a_mod_changes() {
    let Some(base) = prepared() else {
        return;
    };
    let scratch = std::env::temp_dir().join(format!("horizon-mod-reuse-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let m = ruby_mod(&scratch.join("ruby"));
    let cache = scratch.join("cache");
    let root = resource_root(&base, std::slice::from_ref(&m), &cache).unwrap();
    // A rebuild starts from an empty folder: this file tells them apart.
    let sentinel = root.join("sentinel");
    fs::write(&sentinel, b"").unwrap();
    assert_eq!(
        resource_root(&base, std::slice::from_ref(&m), &cache).unwrap(),
        root
    );
    assert!(sentinel.exists(), "an unchanged mod rebuilt the root");
    let lang = scratch.join("ruby/assets/ruby/lang/en_us.json");
    fs::write(&lang, r#"{"block.ruby.ruby_block": "Ruby Block"}"#).unwrap();
    let file = fs::File::options().write(true).open(&lang).unwrap();
    file.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(5))
        .unwrap();
    resource_root(&base, std::slice::from_ref(&m), &cache).unwrap();
    assert!(!sentinel.exists(), "a changed mod kept the old root");
    assert!(
        fs::read_to_string(root.join("assets/ruby/lang/en_us.json"))
            .unwrap()
            .contains("Ruby Block")
    );
    let _ = fs::remove_dir_all(&scratch);
}

/// A structure mod's worldgen reaches the worldgen loader: its structure,
/// set, pool and templates join the bundles, and its biome tag keeps only
/// what the loader knows.
#[test]
#[ignore = "full content root: CI and pr_ready run it"]
fn content_root_carries_a_structure_mod() {
    let Some(base) = prepared() else {
        return;
    };
    let scratch = std::env::temp_dir().join(format!("horizon-mod-worldgen-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let dir = scratch.join("huts");
    let files = [
        (
            "horizon-mod.toml",
            "id = \"huts\"\nname = \"Huts\"\nversion = \"1.0\"\napi = \"0.2\"\nside = \"both\"\ncapabilities = [\"registries\"]\n",
        ),
        (
            "data/huts/worldgen/structure/hut.json",
            r##"{"type": "minecraft:jigsaw", "biomes": "#huts:has_hut", "step": "surface_structures",
                "spawn_overrides": {}, "terrain_adaptation": "beard_thin", "start_pool": "huts:hut/start",
                "size": 1, "start_height": {"absolute": 0}, "project_start_to_heightmap": "WORLD_SURFACE_WG",
                "max_distance_from_center": 80}"##,
        ),
        (
            "data/huts/worldgen/template_pool/hut/start.json",
            r#"{"fallback": "minecraft:empty", "elements": [{"weight": 1, "element": {
                "element_type": "minecraft:single_pool_element", "location": "huts:hut",
                "projection": "rigid", "processors": "minecraft:empty"}}]}"#,
        ),
        (
            "data/huts/worldgen/structure_set/huts.json",
            r#"{"structures": [{"structure": "huts:hut", "weight": 1}],
                "placement": {"type": "minecraft:random_spread", "salt": 7, "spacing": 4, "separation": 2}}"#,
        ),
        (
            "data/huts/tags/worldgen/biome/has_hut.json",
            r##"{"values": ["#minecraft:is_overworld", "#c:is_plains", "othermod:glade", "minecraft:plains"]}"##,
        ),
        // Additions to vanilla's set and pool; a target nobody defines is skipped.
        (
            "data/huts/worldgen/structure_set/added/villages.json",
            r#"{"horizon:add_to": "minecraft:villages",
                "structures": [{"structure": "huts:hut", "weight": 3}]}"#,
        ),
        (
            "data/huts/worldgen/template_pool/added/houses.json",
            r#"{"horizon:add_to": ["othermod:houses", "minecraft:village/plains/houses"],
                "elements": [{"weight": 2, "element": {"element_type": "minecraft:single_pool_element",
                "location": "huts:hut", "projection": "rigid", "processors": "minecraft:empty"}}]}"#,
        ),
    ];
    for (name, text) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    // The template: vanilla's smallest plains house, as the mod's own file.
    let house =
        base.join("worldgen/structure/minecraft/village/plains/houses/plains_small_house_1.nbt");
    fs::create_dir_all(dir.join("data/huts/structure")).unwrap();
    fs::copy(&house, dir.join("data/huts/structure/hut.nbt")).unwrap();
    let package = horizon_mods::Package::read(&dir).unwrap();
    let m = ContentMod {
        id: "huts".into(),
        content: Content::read(&dir, &package.manifest).unwrap(),
    };
    let root = resource_root(&base, &[m], &scratch.join("cache")).unwrap();
    assert!(root.join("worldgen/structure/huts/hut.nbt").exists());
    let tags: BTreeMap<String, String> =
        serde_json::from_slice(&fs::read(root.join("worldgen/biome_tags.json")).unwrap()).unwrap();
    let hut: serde_json::Value = serde_json::from_str(&tags["huts:has_hut"]).unwrap();
    assert_eq!(
        hut["values"],
        serde_json::json!(["#minecraft:is_overworld", "minecraft:plains"])
    );
    // The additions join vanilla's entries at the end and are no set or pool
    // of their own.
    let bundle = |name: &str, base: &Path| -> BTreeMap<String, String> {
        serde_json::from_slice(&fs::read(base.join("worldgen").join(name)).unwrap()).unwrap()
    };
    for (name, id, list, added) in [
        (
            "structure_sets.json",
            "minecraft:villages",
            "structures",
            serde_json::json!({"structure": "huts:hut", "weight": 3}),
        ),
        (
            "template_pools.json",
            "minecraft:village/plains/houses",
            "elements",
            serde_json::json!({"weight": 2, "element": {"element_type": "minecraft:single_pool_element",
                "location": "huts:hut", "projection": "rigid", "processors": "minecraft:empty"}}),
        ),
    ] {
        let (ours, vanilla) = (bundle(name, &root), bundle(name, &base));
        let entries = |text: &str| -> Vec<serde_json::Value> {
            let v: serde_json::Value = serde_json::from_str(text).unwrap();
            v[list].as_array().unwrap().clone()
        };
        let mut expected = entries(&vanilla[id]);
        expected.push(added);
        assert_eq!(entries(&ours[id]), expected, "{id}");
        assert!(!ours.keys().any(|k| k.starts_with("huts:added/")), "{name}");
        assert!(!ours.contains_key("othermod:houses"));
    }

    // The commands suggest the mod's structure, set and pool.
    let registries: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("command-registries.json")).unwrap()).unwrap();
    for (registry, id) in [
        ("minecraft:worldgen/structure", "huts:hut"),
        ("minecraft:worldgen/structure_set", "huts:huts"),
        ("minecraft:worldgen/template_pool", "huts:hut/start"),
    ] {
        let ids = registries["by_registry"][registry]["ids"]
            .as_array()
            .unwrap();
        assert!(ids.iter().any(|v| v == id), "{registry} lacks {id}");
        assert!(
            ids.iter()
                .any(|v| v.as_str().unwrap().starts_with("minecraft:"))
        );
    }

    let assets = Assets::load(&root).unwrap();
    let biomes = crate::biome::Biomes::load(&root).unwrap();
    let terrain = crate::vanillagen::VanillaTerrain::new(
        &root.join("worldgen"),
        assets.registry,
        &biomes,
        1234,
    )
    .unwrap();
    let (name, at) = terrain
        .locate(&["huts:hut".to_owned()], [0, 64, 0], 16)
        .expect("the mod's structure generates");
    assert_eq!(name, "huts:hut");
    assert!(at[0].abs() < 1024 && at[2].abs() < 1024, "{at:?}");
    let _ = fs::remove_dir_all(&scratch);
}

/// A mod's mob effect gets the network id after vanilla's last, on the game
/// and its server alike, and joins the ids `/effect` and its suggestions
/// check.
#[test]
#[ignore = "full content root: CI and pr_ready run it"]
fn content_root_registers_a_mod_mob_effect() {
    let Some(base) = prepared() else {
        return;
    };
    let scratch = std::env::temp_dir().join(format!("horizon-mod-effect-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let m = folder_mod(
        &scratch.join("glow"),
        &[
            ("horizon-mod.toml", &manifest("glow", "")),
            (
                "data/glow/horizon/mob_effect/radiance.json",
                r#"{"category": "beneficial", "color": 16773120}"#,
            ),
        ],
    );
    let root = resource_root(&base, std::slice::from_ref(&m), &scratch.join("cache")).unwrap();
    let report = |root: &Path| {
        horizon_protocol::registry::Builtin::load(&root.join("registries.json")).unwrap()
    };
    let (vanilla, ids) = (report(&base), report(&root));
    let vanilla = vanilla.get("minecraft:mob_effect").unwrap();
    let ids = ids.get("minecraft:mob_effect").unwrap();
    let count = (0..).take_while(|&i| vanilla.name(i).is_some()).count() as i32;
    assert_eq!(ids.id("glow:radiance"), Some(count));
    assert_eq!(ids.id("minecraft:speed"), vanilla.id("minecraft:speed"));
    let commands: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("command-registries.json")).unwrap()).unwrap();
    for ids in [
        &commands["effects"],
        &commands["by_registry"]["minecraft:mob_effect"]["ids"],
    ] {
        let ids = ids.as_array().unwrap();
        assert!(ids.contains(&"glow:radiance".into()) && ids.contains(&"minecraft:speed".into()));
    }
    assert!(root.join(crate::content_identity::MARKER).exists());
    fs::remove_dir_all(&scratch).unwrap();
}

/// A content mod folder from `(path, text)` pairs, read as the game reads it.
fn folder_mod(dir: &Path, files: &[(&str, &str)]) -> ContentMod {
    for (name, text) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let package = horizon_mods::Package::read(dir).unwrap();
    ContentMod {
        id: package.manifest.id.clone(),
        content: Content::read(dir, &package.manifest).unwrap(),
    }
}

fn manifest(id: &str, namespaces: &str) -> String {
    format!(
        "id = \"{id}\"\nname = \"{id}\"\nversion = \"1.0\"\napi = \"0.2\"\ncapabilities = [\"registries\"]\nnamespaces = [{namespaces}]\n"
    )
}

/// A mod whose files sit under namespaces besides its id (Towns and Towers'
/// `kaisyn`): they join the root, and loaders read those namespaces.
#[test]
fn listed_namespaces_join_the_root() {
    let Some(base) = prepared() else {
        return;
    };
    let scratch = std::env::temp_dir().join(format!("horizon-mod-ns-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let toml = manifest("towers", "\"kaisyn\"");
    let m = folder_mod(
        &scratch.join("towers"),
        &[
            ("horizon-mod.toml", &toml),
            (
                "data/kaisyn/worldgen/processor_list/mossy.json",
                r#"{"processors": []}"#,
            ),
            (
                "data/kaisyn/tags/worldgen/biome/has_tower.json",
                r#"{"values": ["minecraft:plains"]}"#,
            ),
            (
                "assets/kaisyn/lang/en_us.json",
                r#"{"block.kaisyn.x": "X"}"#,
            ),
        ],
    );
    let root = scratch.join("root");
    build(&base, &[m], &root).unwrap();
    assert_eq!(namespaces(&root), ["kaisyn", "towers"]);
    assert!(tag_namespaces(&root).contains(&"kaisyn".to_owned()));
    let lists: BTreeMap<String, String> =
        serde_json::from_slice(&fs::read(root.join("worldgen/processor_lists.json")).unwrap())
            .unwrap();
    assert!(lists.contains_key("kaisyn:mossy"));
    let tags: BTreeMap<String, String> =
        serde_json::from_slice(&fs::read(root.join("worldgen/biome_tags.json")).unwrap()).unwrap();
    assert!(tags.contains_key("kaisyn:has_tower"));
    let _ = fs::remove_dir_all(&scratch);
}

/// Two mods owning one namespace (one's listed namespace is the other's id,
/// or both list it) are refused together, naming both.
#[test]
fn mods_sharing_a_namespace_are_refused() {
    let scratch = std::env::temp_dir().join(format!("horizon-mod-clash-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let towers = folder_mod(
        &scratch.join("towers"),
        &[("horizon-mod.toml", &manifest("towers", "\"kaisyn\""))],
    );
    let kaisyn = folder_mod(
        &scratch.join("kaisyn"),
        &[("horizon-mod.toml", &manifest("kaisyn", ""))],
    );
    let other = folder_mod(
        &scratch.join("other"),
        &[("horizon-mod.toml", &manifest("other", "\"kaisyn\""))],
    );
    // The check runs before the base is read.
    let base = scratch.join("no-base");
    let out = scratch.join("root");
    let e = build(&base, &[towers, kaisyn], &out).unwrap_err();
    assert_eq!(
        e.to_string(),
        "mods towers and kaisyn both use the namespace kaisyn; turn one of them off"
    );
    let towers = folder_mod(
        &scratch.join("towers"),
        &[("horizon-mod.toml", &manifest("towers", "\"kaisyn\""))],
    );
    let e = build(&base, &[towers, other], &out).unwrap_err();
    assert!(e.to_string().starts_with("mods towers and other"), "{e}");
    let _ = fs::remove_dir_all(&scratch);
}

/// Mods merge into a tag in load order, as data packs do: each adds its
/// values, and one that replaces drops what came before it, with a warning
/// naming what it dropped.
#[test]
fn tags_merge_in_load_order_and_replace_warns() {
    let v = |ids: &[&str]| -> Vec<J> { ids.iter().map(|i| J::Str((*i).into())).collect() };
    let file = "data/minecraft/tags/worldgen/biome/has_structure/village_plains.json";
    let mut merge = TagMerge::default();
    assert_eq!(merge.add("a", file, false, true, &v(&["a:x"])), None);
    let warning = merge.add("b", file, true, true, &v(&["minecraft:plains"]));
    assert_eq!(
        warning.as_deref(),
        Some(
            "mod b replaces data/minecraft/tags/worldgen/biome/has_structure/village_plains.json: \
             vanilla's entries and those of a are left out, as a data pack's replace does; \
             the mods after it in load order still add to it"
        )
    );
    assert_eq!(merge.add("c", file, false, true, &v(&["c:y"])), None);
    assert!(merge.replaced);
    assert_eq!(merge.values, v(&["minecraft:plains", "c:y"]));
    // A second replace drops only the mods' entries.
    let warning = merge.add("d", file, true, true, &v(&["d:z"])).unwrap();
    assert!(
        warning.contains(": those of b, c are left out"),
        "{warning}"
    );
    assert_eq!(merge.values, v(&["d:z"]));
    // A mod replacing a tag of its own that nobody added to drops nothing.
    let own = "data/a/tags/item/gems.json";
    assert_eq!(
        TagMerge::default().add("a", own, true, false, &v(&["a:x"])),
        None
    );
}

/// A replacing mod's tag leaves vanilla's entries out of the tag file and of
/// the worldgen loader's biome tags, and the root keeps the warning for the
/// starts that reuse it.
#[test]
fn a_replacing_mod_tag_reaches_the_root() {
    let Some(base) = prepared() else {
        return;
    };
    let scratch = std::env::temp_dir().join(format!("horizon-mod-replace-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let file = "data/minecraft/tags/worldgen/biome/has_structure/village_plains.json";
    let adds = folder_mod(
        &scratch.join("adds"),
        &[
            ("horizon-mod.toml", &manifest("adds", "")),
            (file, r#"{"values": ["minecraft:forest"]}"#),
        ],
    );
    let towns = folder_mod(
        &scratch.join("towns"),
        &[
            ("horizon-mod.toml", &manifest("towns", "")),
            (file, r#"{"replace": true, "values": ["minecraft:plains"]}"#),
        ],
    );
    let late = folder_mod(
        &scratch.join("late"),
        &[
            ("horizon-mod.toml", &manifest("late", "")),
            (file, r#"{"values": ["minecraft:savanna"]}"#),
        ],
    );
    let vanilla: serde_json::Value =
        serde_json::from_slice(&fs::read(base.join(file)).unwrap()).unwrap();
    assert!(vanilla["values"].as_array().unwrap().len() > 1, "{vanilla}");
    let root = resource_root(&base, &[adds, towns, late], &scratch.join("cache")).unwrap();
    let expected = serde_json::json!(["minecraft:plains", "minecraft:savanna"]);
    let tag: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join(file)).unwrap()).unwrap();
    assert_eq!(tag["values"], expected);
    let tags: BTreeMap<String, String> =
        serde_json::from_slice(&fs::read(root.join("worldgen/biome_tags.json")).unwrap()).unwrap();
    let bundled: serde_json::Value =
        serde_json::from_str(&tags["minecraft:has_structure/village_plains"]).unwrap();
    assert_eq!(bundled["values"], expected);
    let warnings = fs::read_to_string(root.join(WARNINGS)).unwrap();
    assert!(
        warnings.starts_with("mod towns replaces data/minecraft/tags/worldgen/biome/has_structure/village_plains.json: vanilla's entries and those of adds are left out"),
        "{warnings}"
    );
    let _ = fs::remove_dir_all(&scratch);
}

#[test]
#[ignore = "full content root: needs prepared vanilla data"]
fn content_shapes_drive_outline_and_collision() {
    use horizon_core::{
        geometry::{Aabb, Axis, Vec3},
        position::BlockPos,
    };
    use horizon_world::{collision::CachedCollisionRegistry, registry::BlockStateId};
    let Some(base) = prepared() else {
        return;
    };
    let scratch =
        std::env::temp_dir().join(format!("horizon-content-shapes-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let m = folder_mod(
        &scratch.join("mod"),
        &[
            ("horizon-mod.toml", &manifest("shapetest", "")),
            (
                "data/shapetest/horizon/block/rod.json",
                r#"{"template":"minecraft:oak_log","shapes":{"property":"axis","values":{"x":[[0,0.25,0.25,1,0.75,0.75]],"y":[[0.25,0,0.25,0.75,1,0.75]],"z":[[0.25,0.25,0,0.75,0.75,1]]}}}"#,
            ),
            (
                "data/shapetest/horizon/block/plain.json",
                r#"{"template":"minecraft:oak_log"}"#,
            ),
        ],
    );
    let root = resource_root(&base, &[m], &scratch.join("cache")).unwrap();
    let assets = Assets::load(&root).unwrap();
    let registry = assets.registry;
    let facts = BlockFacts::load(&root, registry).unwrap();
    let (named, _) = nbt::read_named(
        &fs::read(root.join("cached-collision.nbt")).unwrap(),
        Limits::tables(),
    )
    .unwrap();
    let collision = CachedCollisionRegistry::from_nbt(&named.tag, registry).unwrap();
    for axis in ["x", "y", "z"] {
        let state = (0..registry.len())
            .map(|i| BlockStateId(i as u32))
            .find(|id| {
                let s = registry.state(*id).unwrap();
                s.name == "shapetest:rod" && s.properties.get("axis").is_some_and(|v| v == axis)
            })
            .unwrap();
        let shape = collision.cached_shape(state).unwrap().unwrap();
        let f = facts.get(state);
        assert_eq!(shape.boxes().len(), 1);
        assert_eq!(f.outline.len(), 1);
        assert_eq!(f.outline_edges.len(), 12);
        let expected = match axis {
            "x" => [0., 0.25, 0.25, 1., 0.75, 0.75],
            "y" => [0.25, 0., 0.25, 0.75, 1., 0.75],
            _ => [0.25, 0.25, 0., 0.75, 0.75, 1.],
        };
        assert_eq!(f.outline[0], expected);
        let start = Vec3::new(-1., 0.5, 0.5);
        let end = Vec3::new(2., 0.5, 0.5);
        let target = BlockPos::new(0, 0, 0);
        assert!(shape.clip(start, end, target).is_some());
        let bounds = f.outline[0];
        let outline = Aabb::new(
            Vec3::new(bounds[0], bounds[1], bounds[2]),
            Vec3::new(bounds[3], bounds[4], bounds[5]),
        );
        assert_eq!(
            shape.clip(start, end, target),
            Aabb::clip_boxes([outline], start, end, target)
        );
        let player = Aabb::new(Vec3::new(-1., 0.4, 0.4), Vec3::new(-0.2, 0.6, 0.6));
        assert!((shape.collide(Axis::X, player, 2.) - (expected[0] + 0.2)).abs() < 1e-9);
        let miss = Aabb::new(Vec3::new(-1., 0.05, 0.05), Vec3::new(-0.2, 0.15, 0.15));
        assert_eq!(shape.collide(Axis::X, miss, 2.), 2.);
    }
    let plain = registry.default_state("shapetest:plain").unwrap();
    let oak = registry.default_state("minecraft:oak_log").unwrap();
    assert_eq!(facts.get(plain).outline, facts.get(oak).outline);
    assert_eq!(
        collision.cached_shape(plain).unwrap().unwrap().boxes(),
        collision.cached_shape(oak).unwrap().unwrap().boxes()
    );
    fs::remove_dir_all(scratch).unwrap();
}

#[test]
fn content_block_default_state_is_validated_and_overlaid() {
    let scratch = std::env::temp_dir().join(format!("horizon-mod-default-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let base = scratch.join("base");
    fs::create_dir_all(&base).unwrap();
    let facts = r#"{"states":[
      ["minecraft:piston",false,false,"",{"id":"minecraft:piston","properties":{"facing":"up","extended":"false"}}],
      ["minecraft:piston",false,false,"",{"id":"minecraft:piston","properties":{"facing":"north","extended":"false"}}],
      ["minecraft:piston",false,false,"",{"id":"minecraft:piston","properties":{"facing":"north","extended":"true"}}]],
      "defaults":{"minecraft:piston":0}}"#;
    fs::write(base.join("facts.json"), facts).unwrap();
    fs::write(base.join("gameplay-facts.json"), r#"{"states":[{"item":"minecraft:piston"},{"item":"minecraft:piston"},{"item":"minecraft:piston"}]}"#).unwrap();
    fs::write(base.join("items.json"), r#"{"minecraft:piston":{}}"#).unwrap();
    fs::write(base.join("registries.json"), r#"{"minecraft:item":{"entries":{"minecraft:piston":{"protocol_id":0}}},"minecraft:block":{"entries":{"minecraft:piston":{"protocol_id":0}}}}"#).unwrap();
    for (declaration, expected) in [
        (r#"{"template":"minecraft:piston"}"#, Some(3)),
        (
            r#"{"template":"minecraft:piston","default_state":{"facing":"north"}}"#,
            Some(4),
        ),
        (
            r#"{"template":"minecraft:piston","default_state":{"facing":"north","extended":"true"}}"#,
            Some(5),
        ),
        (
            r#"{"template":"minecraft:piston","default_state":{"facing":"sideways"}}"#,
            None,
        ),
        (
            r#"{"template":"minecraft:piston","default_state":{"direction":"north"}}"#,
            None,
        ),
    ] {
        let m = folder_mod(
            &scratch.join("mod"),
            &[
                ("horizon-mod.toml", &manifest("testmod", "")),
                ("data/testmod/horizon/block/test.json", declaration),
            ],
        );
        let mods = [m];
        match (Plan::new(&base, &mods), expected) {
            (Ok(plan), Some(id)) => {
                let mut doc: J = serde_json::from_str(facts).unwrap();
                plan.json("facts.json", &mut doc).unwrap();
                assert_eq!(
                    doc.get("defaults").unwrap().get("testmod:test"),
                    Some(&J::Num(id.into()))
                );
            }
            (Err(e), None) => assert!(e.to_string().contains("testmod:test"), "{e}"),
            _ => panic!("unexpected result for {declaration}"),
        }
    }
    // A malformed registry with duplicate states must not choose one silently.
    let duplicate = facts.replace(
        r#"["minecraft:piston",false,false,"",{"id":"minecraft:piston","properties":{"facing":"north","extended":"true"}}]"#,
        r#"["minecraft:piston",false,false,"",{"id":"minecraft:piston","properties":{"facing":"north","extended":"false"}}]"#,
    );
    fs::write(base.join("facts.json"), duplicate).unwrap();
    let m = folder_mod(
        &scratch.join("mod"),
        &[
            ("horizon-mod.toml", &manifest("testmod", "")),
            (
                "data/testmod/horizon/block/test.json",
                r#"{"template":"minecraft:piston","default_state":{"facing":"north"}}"#,
            ),
        ],
    );
    let error = match Plan::new(&base, &[m]) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("duplicate states accepted"),
    };
    assert!(error.contains("matches 2 states"), "{error}");
    fs::remove_dir_all(scratch).unwrap();
}

#[test]
fn shapes_reject_unknown_or_missing_template_values() {
    let Some(base) = prepared() else { return };
    let scratch =
        std::env::temp_dir().join(format!("horizon-shape-invalid-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    for declaration in [
        r#"{"template":"minecraft:oak_log","shapes":{"property":"typo","values":{"x":[]}}}"#,
        r#"{"template":"minecraft:oak_log","shapes":{"property":"axis","values":{"x":[]}}}"#,
        r#"{"template":"minecraft:oak_log","shapes":{"property":"axis","values":{"x":[],"y":[],"z":[],"bad":[]}}}"#,
    ] {
        let m = folder_mod(
            &scratch.join("mod"),
            &[
                ("horizon-mod.toml", &manifest("shapetest", "")),
                ("data/shapetest/horizon/block/rod.json", declaration),
            ],
        );
        let mods = [m];
        let e = match Plan::new(&base, &mods) {
            Ok(_) => panic!("accepted {declaration}"),
            Err(e) => e.to_string(),
        };
        assert!(e.contains("shapetest:rod"), "{e}");
    }
    fs::remove_dir_all(scratch).unwrap();
}

#[test]
fn climate_entry_strips_keys_and_quantizes() {
    let text = r#"{"temperature":0.8,"downfall":0.4,"has_precipitation":true,"horizon:dimension":"minecraft:the_nether","horizon:climate":{"temperature":[0.5,1.5],"humidity":0.0,"offset":0.25}}"#;
    let (entry, stripped) = ClimateEntry::take("ruby:cove", text).unwrap().unwrap();
    // The nether DIMENSION maps to the `minecraft:nether` parameter list:
    // that is the key the real `presets.json` holds (the engine's built-in
    // preset holders are `minecraft:overworld` and `minecraft:nether`,
    // `biome_source/codec.rs`). `minecraft:the_nether` matched nothing.
    assert_eq!(entry.preset, "minecraft:nether");
    assert!(!stripped.contains("horizon:climate") && !stripped.contains("horizon:dimension"));
    assert!(stripped.contains("\"temperature\":0.8"));
    let q = serde_json::to_string(&entry.quantized()).unwrap();
    assert!(q.contains("\"coordinates\":[[5000,15000],[0,0]"), "{q}");
    assert!(q.contains("\"offset\":2500,\"biome\":\"ruby:cove\""), "{q}");
    // No climate keys: registers only, placed by nothing.
    assert!(
        ClimateEntry::take("ruby:x", r#"{"temperature":0.8}"#)
            .unwrap()
            .is_none()
    );
    // Out-of-range and inverted ranges are refused, not clamped silently.
    assert!(
        ClimateEntry::take("ruby:x", r#"{"horizon:climate":{"temperature":[2.0,1.0]}}"#).is_err()
    );
    assert!(ClimateEntry::take("ruby:x", r#"{"horizon:climate":{"temperature":9.0}}"#).is_err());
    assert!(
        ClimateEntry::take(
            "ruby:x",
            r#"{"horizon:dimension":"minecraft:the_end","horizon:climate":{}}"#
        )
        .is_err()
    );
}

/// The real `biomes_unseen.hmod` (MIT, Biomes Unseen Contributors; the
/// placement name `minecraft:surface_heightmap` fixed to vanilla's
/// `minecraft:heightmap`): its 44 biome definitions load through the mod
/// reader, every one carries valid `horizon:climate` data, the stripped
/// text parses as the engine's biome codec does, every placement modifier
/// of its placed features is one the engine decodes, and the appended
/// preset tables parse back through the same `from_quantized_json` the
/// world generator runs on `worldgen/presets.json`.
#[test]
fn biomes_unseen_hmod_biomes_reach_the_preset_tables() {
    use horizon_mods::{Content, Package};
    use horizon_world::worldgen::biome::MultiNoiseBiomeSource;
    use horizon_world::worldgen::biome_temperature::BiomeTemperatureSettings;
    use horizon_world::worldgen::placement::PlacementModifier;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/biomes_unseen.hmod");
    let package = Package::read(&path).unwrap();
    assert_eq!(package.manifest.id, "biomes_unseen");
    let content = Content::read(&path, &package.manifest).unwrap();
    let m = ContentMod {
        id: package.manifest.id.clone(),
        content,
    };
    let mut reader = m.content.reader().unwrap();
    let mut overworld: Vec<ClimateEntry> = Vec::new();
    let mut nether: Vec<ClimateEntry> = Vec::new();
    let mut placements = 0;
    let mut features = 0;
    for file in &m.content.files {
        // Tag files (data/<ns>/tags/...) take build()'s tag path, exactly
        // as its is_tag check routes them.
        if file.starts_with("data/") && file.contains("/tags/") {
            continue;
        }
        let Some((bundle, id)) = worldgen_entry(file) else {
            continue;
        };
        let text = String::from_utf8(reader.read(file).unwrap()).unwrap();
        match bundle {
            "worldgen/biomes.json" => {
                let (entry, stripped) = ClimateEntry::take(&id, &text)
                    .unwrap_or_else(|e| panic!("{file}: {e}"))
                    .unwrap_or_else(|| panic!("{file}: no horizon:climate"));
                // The engine's biome codec reads the stripped text.
                BiomeTemperatureSettings::from_json(&stripped)
                    .unwrap_or_else(|e| panic!("{file}: {e}"));
                assert!(!stripped.contains("horizon:climate"), "{file}");
                match entry.preset.as_str() {
                    "minecraft:overworld" => overworld.push(entry),
                    "minecraft:nether" => nether.push(entry),
                    other => panic!("{file}: unexpected preset {other}"),
                }
            }
            "worldgen/placed_features.json" => {
                let doc: serde_json::Value = serde_json::from_str(&text).unwrap();
                let Some(list) = doc["placement"].as_array() else {
                    panic!("{file}: no placement list");
                };
                for p in list {
                    // Every placement modifier is one the engine decodes.
                    PlacementModifier::from_json(&p.to_string())
                        .unwrap_or_else(|e| panic!("{file}: {p}: {e}"));
                    placements += 1;
                }
            }
            "worldgen/features.json" => features += 1,
            _ => {}
        }
    }
    assert_eq!(overworld.len() + nether.len(), 44, "biome definitions");
    assert_eq!(features, 25);
    assert!(placements > 0, "placed features carry placements");
    // The entries joined to a vanilla-shaped table, parsed back by the same
    // code the world generator runs on `presets.json`.
    let vanilla = r#"[{"coordinates":[[-10000,10000],[-5000,5000],[-10000,10000],[-10000,10000],[0,0],[-10000,10000]],"offset":0,"biome":"minecraft:plains"}]"#;
    for (preset, entries) in [
        ("minecraft:overworld", &overworld),
        ("minecraft:nether", &nether),
    ] {
        let refs: Vec<&ClimateEntry> = entries.iter().collect();
        let table = append_climates(vanilla, preset, &refs).unwrap();
        let source = MultiNoiseBiomeSource::from_quantized_json(&table).unwrap();
        let mut ids: Vec<&str> = source
            .parameters()
            .entries()
            .iter()
            .map(|(_, biome)| biome.as_str())
            .filter(|biome| biome.starts_with("biomes_unseen:"))
            .collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), entries.len(), "{preset}");
        println!(
            "{preset}: {} Biomes Unseen biome(s) registered in the multi-noise preset table",
            ids.len()
        );
        for id in &ids {
            println!("  {id}");
        }
    }
    assert_eq!((overworld.len(), nether.len()), (39, 5));
}

/// Every Biomes Unseen block and item ships complete client assets — a
/// blockstate whose models exist, model chains that resolve to real
/// textures, an `items/<name>.json` client item definition and an English
/// name — and `append_creative` places every item in the creative
/// category and search tabs next to its vanilla template.
#[test]
fn biomes_unseen_hmod_ships_textures_models_lang_and_creative_entries() {
    use horizon_assets::item_model::ClientItem;
    use horizon_mods::{Content, Package};
    use serde_json::Value;
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::Path;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/biomes_unseen.hmod");
    let package = Package::read(&path).unwrap();
    let content = Content::read(&path, &package.manifest).unwrap();
    let files: BTreeSet<&str> = content.files.iter().map(String::as_str).collect();
    let mut reader = content.reader().unwrap();
    let mut read = |file: &str| -> Value {
        serde_json::from_slice(&reader.read(file).unwrap())
            .unwrap_or_else(|e| panic!("{file}: {e}"))
    };
    // The declarations: block path -> (template, has an item), item path -> template.
    let mut blocks: BTreeMap<String, (String, bool)> = BTreeMap::new();
    let mut items: BTreeMap<String, String> = BTreeMap::new();
    for file in &content.files {
        if let Some(p) = file
            .strip_prefix("data/biomes_unseen/horizon/block/")
            .and_then(|p| p.strip_suffix(".json"))
        {
            let d = read(file);
            let template = d["template"].as_str().unwrap().to_owned();
            let item = d["item"].as_bool().unwrap_or(true);
            blocks.insert(p.to_owned(), (template, item));
        } else if let Some(p) = file
            .strip_prefix("data/biomes_unseen/horizon/item/")
            .and_then(|p| p.strip_suffix(".json"))
        {
            items.insert(
                p.to_owned(),
                read(file)["template"].as_str().unwrap().to_owned(),
            );
        }
    }
    assert_eq!((blocks.len(), items.len()), (176, 29));
    // Every model of the mod: parents and declared textures must exist.
    let mut models: BTreeMap<String, Value> = BTreeMap::new();
    let mut textures = 0;
    for file in &content.files {
        if let Some(p) = file
            .strip_prefix("assets/biomes_unseen/models/")
            .and_then(|p| p.strip_suffix(".json"))
        {
            models.insert(format!("biomes_unseen:{p}"), read(file));
        } else if file.starts_with("assets/biomes_unseen/textures/") && file.ends_with(".png") {
            textures += 1;
        }
    }
    for (id, model) in &models {
        if let Some(parent) = model["parent"].as_str()
            && let Some(p) = parent.strip_prefix("biomes_unseen:")
        {
            assert!(models.contains_key(parent), "{id}: parent {p} missing");
        }
        for (slot, value) in model["textures"].as_object().into_iter().flatten() {
            let t = value.as_str().unwrap_or_default();
            if let Some(p) = t.strip_prefix("biomes_unseen:") {
                assert!(
                    files.contains(format!("assets/biomes_unseen/textures/{p}.png").as_str()),
                    "{id}: texture {slot} = {t} missing"
                );
            }
        }
    }
    // A model's chain inside the mod must reach at least one real texture
    // (a chain ending at a vanilla parent still needs its own textures:
    // `minecraft:block/cube_all` and the like draw the `textures` slots).
    let textured = |mut id: String| -> bool {
        for _ in 0..10 {
            let Some(model) = models.get(&id) else {
                return false; // A vanilla model carries no mod texture.
            };
            if model["textures"].as_object().is_some_and(|t| {
                t.values()
                    .any(|v| v.as_str().is_some_and(|s| !s.starts_with('#')))
            }) {
                return true;
            }
            match model["parent"].as_str() {
                Some(p) if p.starts_with("biomes_unseen:") => id = p.to_owned(),
                _ => return false,
            }
        }
        false
    };
    // Blockstates: every block has one and its models exist and are textured.
    let blockstate_models = |d: &Value| -> Vec<String> {
        let mut out = Vec::new();
        let entries = |v: &Value, out: &mut Vec<String>| {
            for e in v.as_array().cloned().unwrap_or_else(|| vec![v.clone()]) {
                if let Some(m) = e["model"].as_str() {
                    out.push(m.to_owned());
                }
            }
        };
        for v in d["variants"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(_, v)| v)
        {
            entries(v, &mut out);
        }
        for p in d["multipart"].as_array().into_iter().flatten() {
            entries(&p["apply"], &mut out);
        }
        out
    };
    let lang = read("assets/biomes_unseen/lang/en_us.json");
    for (block, _) in &blocks {
        let file = format!("assets/biomes_unseen/blockstates/{block}.json");
        assert!(files.contains(file.as_str()), "{block}: no blockstate");
        let refs = blockstate_models(&read(&file));
        assert!(!refs.is_empty(), "{block}: blockstate names no model");
        for m in refs {
            assert!(models.contains_key(&m), "{block}: model {m} missing");
            assert!(
                textured(m.clone()),
                "{block}: model {m} resolves to no texture"
            );
        }
        assert!(
            lang[format!("block.biomes_unseen.{block}")].is_string(),
            "{block}: no lang key"
        );
    }
    // Item definitions: every item-bearing id has `items/<name>.json` the
    // engine's own decoder accepts, naming a model that exists and is
    // textured; and its English name.
    let mut bearing: Vec<(String, String)> = Vec::new(); // (id, template item)
    for (b, (template, item)) in &blocks {
        if *item {
            bearing.push((format!("biomes_unseen:{b}"), template.clone()));
        }
    }
    for (i, template) in &items {
        bearing.push((format!("biomes_unseen:{i}"), template.clone()));
        assert!(
            lang[format!("item.biomes_unseen.{i}")].is_string(),
            "{i}: no lang key"
        );
    }
    bearing.sort_by(|a, b| a.0.cmp(&b.0)); // `Plan` sorts items by id.
    let mut definitions = 0;
    for (id, _) in &bearing {
        let name = id.strip_prefix("biomes_unseen:").unwrap();
        let file = format!("assets/biomes_unseen/items/{name}.json");
        assert!(files.contains(file.as_str()), "{id}: no item definition");
        let d = read(&file);
        ClientItem::from_json(&d.to_string()).unwrap_or_else(|e| panic!("{id}: {e}"));
        let model = d["model"]["model"].as_str().unwrap().to_owned();
        assert!(
            models.contains_key(&model),
            "{id}: definition model {model} missing"
        );
        assert!(
            textured(model.clone()),
            "{id}: definition model {model} untextured"
        );
        definitions += 1;
    }
    println!(
        "assets: {} blockstates, {} models, {definitions} item definitions, {textures} textures, {} lang keys verified",
        blocks.len(),
        models.len(),
        lang.as_object().map_or(0, serde_json::Map::len)
    );
    // The creative export: templates listed once per tab (plus a duplicate
    // to prove only the first listing takes insertions), an operator-only
    // index and the search tab's aligned arrays.
    let templates: BTreeSet<&str> = bearing.iter().map(|(_, t)| t.as_str()).collect();
    let mut tab_items: Vec<String> = templates.iter().map(|t| (*t).to_owned()).collect();
    tab_items.push("minecraft:command_block".into()); // Operator-only.
    let operator_index = tab_items.len() - 1;
    tab_items.push("minecraft:oak_planks".into()); // The duplicate listing.
    let search_lines: Vec<Value> = tab_items.iter().map(|_| serde_json::json!([])).collect();
    let doc = serde_json::json!({ "tabs": [
        { "type": "CATEGORY", "id": "minecraft:building_blocks", "items": tab_items,
          "permissions_only": [operator_index] },
        { "type": "INVENTORY", "id": "minecraft:inventory", "items": [] },
        { "type": "SEARCH", "id": "minecraft:search", "items": tab_items,
          "lines": search_lines, "tags": search_lines,
          "permissions_only": [operator_index] },
    ]});
    let mut doc: J = serde_json::from_str(&doc.to_string()).unwrap();
    let warnings = append_creative(&mut doc, &bearing);
    assert_eq!(warnings, Vec::<String>::new());
    for (t, want_arrays) in [(0usize, false), (2, true)] {
        let Some(J::Arr(tabs)) = doc.get_mut("tabs") else {
            panic!("no tabs")
        };
        let tab = &tabs[t];
        let Some(J::Arr(stacks)) = tab.get("items") else {
            panic!("no items")
        };
        let ids: Vec<&str> = stacks
            .iter()
            .map(|v| match v {
                J::Str(s) => s.as_str(),
                _ => "",
            })
            .collect();
        for (id, _) in &bearing {
            assert_eq!(
                ids.iter().filter(|s| *s == id).count(),
                1,
                "tab {t}: {id} must appear exactly once"
            );
        }
        if want_arrays {
            for key in ["lines", "tags"] {
                let Some(J::Arr(a)) = tab.get(key) else {
                    panic!("no {key}")
                };
                assert_eq!(a.len(), ids.len(), "{key} aligned");
            }
        }
        let Some(J::Arr(only)) = tab.get("permissions_only") else {
            panic!()
        };
        let J::Num(n) = &only[0] else { panic!() };
        let moved = n.as_u64().unwrap() as usize;
        assert_eq!(
            ids[moved], "minecraft:command_block",
            "tab {t}: operator index follows its item"
        );
    }
    println!(
        "creative inventory: {} Biomes Unseen item(s) join the category and search tabs",
        bearing.len()
    );
}

/// The Android importer's archive check (`content_files::validate`,
/// `android/documents.rs` runs it on every picked file) accepts the
/// shipped Biomes Unseen content mod: manifest at the ZIP root plus
/// content, no `mod.wasm` required for a content-only `.hmod`.
#[test]
fn biomes_unseen_hmod_passes_android_import_validation() {
    use crate::content_files::{Kind, validate};
    use std::path::Path;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/biomes_unseen.hmod");
    let native_shader = validate(&path, Kind::Mods, "biomes_unseen.hmod", || false)
        .unwrap_or_else(|e| panic!("rejected: {e}"));
    assert!(!native_shader);
    println!("android import validation: biomes_unseen.hmod accepted as a Mods package");
}

/// The DEVICE path end to end, over the REAL prepared root: `resource_root`
/// with the shipped `biomes_unseen.hmod` (exactly what `game/mods.rs::
/// content_root` runs on Android at startup), then the loaders a running
/// game uses - the block registry, the item network ids `/give` resolves,
/// `GeneratorData::load` and the multi-noise preset tables a new world's
/// server samples, and the creative export the creative screens read.
#[test]
#[ignore = "full prepared root: the CI worldgen job runs it"]
fn biomes_unseen_full_root_runtime() {
    use horizon_mods::{Content, Package};
    use horizon_world::worldgen::biome::MultiNoiseBiomeSource;
    let Some(base) = prepared() else {
        panic!("no prepared root: run tools/android_prepare.py first");
    };
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/biomes_unseen.hmod");
    let package = Package::read(&path).unwrap();
    let m = ContentMod {
        id: package.manifest.id.clone(),
        content: Content::read(&path, &package.manifest).unwrap(),
    };
    let scratch = std::env::temp_dir().join(format!("volt-biomes-full-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    let root = resource_root(&base, std::slice::from_ref(&m), &scratch).unwrap();
    assert_ne!(root, base, "the overlay must be built");

    // 1. Block registry: every declared block is a real state.
    let assets = Assets::load(&root).unwrap();
    let vanilla = Assets::load(&base).unwrap();
    let mut blocks = 0;
    for block in &m.content.blocks {
        assert!(
            assets.registry.default_state(&block.id).is_some(),
            "{} missing from the block registry",
            block.id
        );
        blocks += 1;
    }
    assert_eq!(blocks, 176);
    assert!(assets.registry.len() > vanilla.registry.len());

    // 2. /give: the item registry report resolves mod item ids to network ids.
    let ids = horizon_protocol::registry::Builtin::load(&root.join("registries.json")).unwrap();
    let items = ids.get("minecraft:item").unwrap();
    for id in [
        "biomes_unseen:cherry_planks",
        "biomes_unseen:tanzanite",
        "biomes_unseen:fir_door",
    ] {
        assert!(items.id(id).is_some(), "{id} missing from /give's registry");
    }

    // 3. The world generator loads the overlay and its preset tables place
    // the mod biomes (this is what a new world's server samples).
    let data = horizon_world::worldgen::generator::GeneratorData::load(
        &root.join("worldgen"),
        assets.registry,
    );
    let data = data.unwrap_or_else(|e| panic!("GeneratorData::load on the overlay: {e}"));
    drop(data);
    let presets: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("worldgen/presets.json")).unwrap())
            .unwrap();
    for (preset, want) in [("minecraft:overworld", 39), ("minecraft:nether", 5)] {
        let table = presets[preset]
            .as_str()
            .unwrap_or_else(|| panic!("{preset} table missing"));
        let source = MultiNoiseBiomeSource::from_quantized_json(table).unwrap();
        let mut found: Vec<&str> = source
            .parameters()
            .entries()
            .iter()
            .map(|(_, biome)| biome.as_str())
            .filter(|b| b.starts_with("biomes_unseen:"))
            .collect();
        found.sort_unstable();
        found.dedup();
        assert_eq!(found.len(), want, "{preset}");
        println!(
            "full root {preset}: {} Biomes Unseen biome(s) in the live preset table",
            found.len()
        );
    }

    // 4. Creative screens: the export the game reads lists the mod items.
    let creative = creative_count(&root, &m.content.namespaces);
    assert_eq!(creative, 193, "creative export");
    println!("full root creative: {creative} Biomes Unseen item(s) in the export");
    println!(
        "full root runtime: resource_root, registry, /give ids, GeneratorData and creative all verified over the real prepared root"
    );
    let _ = fs::remove_dir_all(&scratch);
}

/// Subtle Effects AT RUNTIME, over the REAL prepared root and the REAL
/// render path: the exact `animate_tick` call `game/render_tick.rs` makes
/// every render tick, with the real `AnimateTables`, block registry,
/// collision cache and a world holding torches, glowstone and lit
/// campfires. The same scene is ticked once with the built-in off and once
/// on: the off run spawns NO small-flame sparks and NO glowing dust (so
/// the counted particles are attributable to the mod alone), the on run
/// spawns hundreds - the bursts a player actually sees near a torch.
#[test]
#[ignore = "full prepared root: the CI worldgen job runs it"]
fn subtle_effects_burst_in_the_live_animate_tick() {
    use crate::animate_tick::{AnimateContext, AnimateTables, animate_tick};
    use crate::biome::Biomes;
    use crate::chunk::Chunk;
    use crate::particles::{ParticleEngine, ParticleType};
    use crate::subtle_effects::{self, Flags};
    use crate::world::World;
    use horizon_world::block_collision::BlockCollisionRegistry;
    use horizon_world::collision::CachedCollisionRegistry;
    use horizon_world::registry::BlockStateId;
    use std::collections::{HashMap, HashSet};
    use std::sync::Arc;
    let _guard = subtle_effects::FLAGS_LOCK.lock().unwrap();
    let Some(base) = prepared() else {
        panic!("no prepared root: run tools/android_prepare.py first");
    };
    let assets = Assets::load(&base).unwrap();
    let registry = assets.registry;
    let facts = BlockFacts::load(&base, registry).unwrap();
    let (named, _) = nbt::read_named(
        &fs::read(base.join("cached-collision.nbt")).unwrap(),
        Limits::tables(),
    )
    .unwrap();
    let cached = CachedCollisionRegistry::from_nbt(&named.tag, registry).unwrap();
    let collision = BlockCollisionRegistry::new(Arc::new(cached)).unwrap();
    let biomes = Biomes::load(&base).unwrap();
    let tables = AnimateTables::load(&base, registry, &biomes).unwrap();

    // A dense display layer at y 70 in chunk (0, 0): a row of lit
    // campfires, then alternating torches and glowstone. Neighbour chunks
    // are resident air, like a loaded world around the player.
    let torch = registry.default_state("minecraft:torch").unwrap();
    let glowstone = registry.default_state("minecraft:glowstone").unwrap();
    let lit = "true";
    let campfire = (0..registry.len() as u32)
        .map(BlockStateId)
        .find(|id| {
            registry.state(*id).is_some_and(|s| {
                s.name == "minecraft:campfire"
                    && s.properties.get("lit").is_some_and(|v| v == lit)
                    && s.properties.get("waterlogged").is_none_or(|v| v == "false")
            })
        })
        .expect("a lit, dry campfire state exists");
    assert!(
        tables.is_lit_campfire(campfire.0),
        "the chosen campfire state ticks particles"
    );
    let air = registry.default_state("minecraft:air").unwrap();
    let mut world = World::new(air, 1);
    for cx in -2..=2 {
        for cz in -2..=2 {
            world
                .chunks
                .insert((cx, cz), Arc::new(Chunk::empty(cx, cz)));
        }
    }
    let (mut torches, mut stones, mut fires) = (0, 0, 0);
    for x in 0..16 {
        for z in 0..16 {
            let state = if z == 0 {
                fires += 1;
                campfire
            } else if (x + z) % 2 == 0 {
                torches += 1;
                torch
            } else {
                stones += 1;
                glowstone
            };
            world.set(x, 70, z, state).unwrap();
        }
    }
    assert!(torches > 100 && stones > 90 && fires == 16);

    // The same context render_tick.rs builds, with a clear sky.
    let raining_at = |_: [i32; 3]| -> bool { false };
    let height_no_leaves = |_: [i32; 3]| -> i32 { 0 };
    let model_offset = |_: BlockStateId, _: i32, _: i32| -> Option<[f64; 3]> { None };
    let gateway_particles = |_: BlockStateId, _: [i32; 3]| -> usize { 0 };
    let ctx = AnimateContext {
        world: &world,
        facts: &facts,
        collision: &collision,
        biomes: &biomes,
        registry,
        raining_at: &raining_at,
        height_no_leaves: &height_no_leaves,
        firefly_bush_sounds: false,
        creaking_active: false,
        sky_darken: 0,
        marker: None,
        model_offset: &model_offset,
        gateway_particles: &gateway_particles,
        thundering: false,
        ultrawarm: false,
    };
    let before = subtle_effects::flags();
    let run = |enabled: bool| {
        subtle_effects::set_flags(Flags {
            enabled,
            sparks: true,
            dust: true,
            burning: true,
            slimes: true,
            density: 1,
        });
        subtle_effects::set_suspended(false);
        let mut engine = ParticleEngine::new(Path::new(""), &HashMap::new(), &HashSet::new());
        engine.seed_randoms(7, 7, 7);
        engine.requested = Some(Vec::new());
        // 30 render ticks with the player standing on the display floor.
        for _ in 0..30 {
            animate_tick(&tables, &mut engine, &ctx, [8, 70, 8]);
        }
        let got = engine.requested.take().unwrap();
        let count = |ty: ParticleType| got.iter().filter(|(o, _, _)| o.ty == ty).count();
        (
            count(ParticleType::SmallFlame),
            count(ParticleType::Dust),
            count(ParticleType::Flame),
        )
    };
    let (off_small, off_dust, off_flame) = run(false);
    let (on_small, on_dust, on_flame) = run(true);
    subtle_effects::set_flags(before);
    // Off: vanilla alone - torches make Flame and Smoke, never SmallFlame;
    // glowstone makes nothing. So every counted spark/dust mote is ours.
    assert_eq!(off_small, 0, "vanilla spawns no small-flame sparks here");
    assert_eq!(off_dust, 0, "vanilla spawns no glowing dust");
    assert!(
        off_flame > 100,
        "the torches do burn in vanilla: {off_flame}"
    );
    // On: the bursts are unmissable - hundreds of sparks and motes in a
    // 1.5-second window - and the campfires add ember flames over vanilla.
    assert!(on_small > 300, "torch spark bursts at runtime: {on_small}");
    assert!(
        on_dust > 150,
        "glowstone dust shimmer at runtime: {on_dust}"
    );
    assert!(
        on_flame > off_flame + 50,
        "campfire embers add flames: {on_flame} vs {off_flame}"
    );
    println!(
        "live animate_tick: subtle effects off {off_small}/{off_dust}/{off_flame} on {on_small}/{on_dust}/{on_flame} (small flame/dust/flame over 30 render ticks)"
    );
    println!("live animate_tick: Subtle Effects spawns visible bursts on the real render path");
}

/// The ANDROID-SHAPED root: the public APK ships no `worldgen/presets.json`
/// (tools/android_build.py's `generated_engine_file` allowlist), only the
/// `worldgen/biome_parameters/*.json` reports - the exact shape that made
/// every mod biome silently vanish on devices. `build` must synthesize the
/// quantized tables from the reports and append the mod's climates.
#[test]
#[cfg(unix)]
#[ignore = "full prepared root: the CI worldgen job runs it"]
fn biomes_unseen_android_shaped_root_places_biomes() {
    use horizon_mods::{Content, Package};
    use horizon_world::worldgen::biome::MultiNoiseBiomeSource;
    let Some(base) = prepared() else {
        panic!("no prepared root: run tools/android_prepare.py first");
    };
    let scratch = std::env::temp_dir().join(format!("volt-biomes-android-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    // An Android-shaped copy: the real root minus the quantized tables.
    // (Links for the bulk, so the copy is cheap; the test only needs the
    // presets file GONE and the reports present.)
    let android_base = scratch.join("android-base");
    fs::create_dir_all(&android_base).unwrap();
    for entry in fs::read_dir(&base).unwrap().flatten() {
        std::os::unix::fs::symlink(entry.path(), android_base.join(entry.file_name())).unwrap();
    }
    // worldgen/ must be a real directory so presets.json can be absent.
    fs::remove_file(android_base.join("worldgen")).unwrap();
    fs::create_dir(android_base.join("worldgen")).unwrap();
    for entry in fs::read_dir(base.join("worldgen")).unwrap().flatten() {
        if entry.file_name() == "presets.json" {
            continue;
        }
        std::os::unix::fs::symlink(
            entry.path(),
            android_base.join("worldgen").join(entry.file_name()),
        )
        .unwrap();
    }
    assert!(
        android_base.join("worldgen/biome_parameters").exists(),
        "the prepared root ships no biome_parameters reports; the Android shape cannot be reproduced"
    );
    assert!(!android_base.join("worldgen/presets.json").exists());

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/biomes_unseen.hmod");
    let package = Package::read(&path).unwrap();
    let m = ContentMod {
        id: package.manifest.id.clone(),
        content: Content::read(&path, &package.manifest).unwrap(),
    };
    let root = resource_root(
        &android_base,
        std::slice::from_ref(&m),
        &scratch.join("cache"),
    )
    .unwrap();
    assert_ne!(root, android_base);
    let presets: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("worldgen/presets.json")).unwrap())
            .unwrap();
    for (preset, want) in [("minecraft:overworld", 39), ("minecraft:nether", 5)] {
        let table = presets[preset]
            .as_str()
            .unwrap_or_else(|| panic!("{preset}: no synthesized table"));
        let source = MultiNoiseBiomeSource::from_quantized_json(table).unwrap();
        let mut found: Vec<&str> = source
            .parameters()
            .entries()
            .iter()
            .map(|(_, biome)| biome.as_str())
            .filter(|b| b.starts_with("biomes_unseen:"))
            .collect();
        found.sort_unstable();
        found.dedup();
        assert_eq!(found.len(), want, "{preset}");
        // Vanilla survived the synthesis: plains is still in the table.
        if preset == "minecraft:overworld" {
            assert!(
                source
                    .parameters()
                    .entries()
                    .iter()
                    .any(|(_, b)| b.as_str() == "minecraft:plains"),
                "vanilla biomes lost in synthesis"
            );
        }
        println!(
            "android-shaped root {preset}: {} Biomes Unseen biome(s) placed without a base presets.json",
            found.len()
        );
    }
    let _ = fs::remove_dir_all(&scratch);
}
