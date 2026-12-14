# Tempest Snipe in PoB Redux

Key Metrics replaces the sidebar skill picker when a build has an enabled Tempest of the Snowy Peaks. Other builds retain the skill picker. The regular Offence and Defence cards still follow the editor selection and global configuration. They can differ from the role-specific values above them.

## Ranking supports

In Skills, select the group you want to edit. **Sort by** and the gem picker's **DPS** button control the same setting. Support rankings and socketed gem values use that group's selected skill part, assigned weapons and the normal PoB configuration. The main skill stays selected for the sidebar. **Full DPS** uses the groups you marked for inclusion and falls back to the edited group's Combined DPS when the list is empty.

## Reading hover comparisons

Use **Ctrl+D** to toggle stat differences on the Items or Tree tab. The tooltip and sidebar show the signed amount and the percentage change relative to the magnitude of the current value. A dash means the starting value is zero or unavailable. For stats measured in percentages, the amount uses percentage points (`pp`). Going from 50% to 55% is +5 pp (+10%).

When a hover highlights several nodes, **Add path** or **Remove branch** and the sidebar show the average change per point (`/pt`). A six-point path that adds 12% overall shows +2%/pt. The arrow shows the resulting value after the entire change. The **Add node** or **Remove node** row still isolates the hovered passive. The usual selected-skill comparison follows. Loose rings may have multiple replacement choices, displayed separately in the tooltip.

Equipped items are compared in their actual slots. For a loose weapon with no destination selected, the default comparison uses set I for two-handed melee, set II for bows and quivers, and set III for one-handed melee and shields.

## Burst timing

The [Tempest skill text](https://poe2db.tw/us/Tempest_of_the_Snowy_Peaks) identifies the thrown weapon as the source of damage. It does not specify when a new burst reads weapon-set passives. The [weapon set glossary](https://poe2db.tw/us/Weapon_Sets) describes most lingering effects as tied to their original set. This leaves a question about the separate triggered hit.

The **Ice Burst · hurl** and **Ice Burst · slam** entries are alternative predictions for a single burst. Do not add them together.

- **Hurl** uses the throwing weapon and set I passives, with movement taken from Configuration.
- **Slam** keeps the set I attack weapon, uses shared and set III passives, and assumes movement during a Stampede footstep. Offhand conditions use the item held in set III, so Combatant and Shield Damage apply while a shield is equipped there. The estimate excludes set I passives and the shield's own offensive modifiers. The final stationary impact may behave differently.

## Using the tree

Hover a node to preview its individual effect. The active tree allocation mode determines which weapon sets a new node affects. For an existing node, its assignment determines which sets lose it.

Enable **Power** and open **Report** on the tree. The shortcuts are **P**, then **R**. The metric dropdown defaults to **Ice Burst · slam**. The point limit defaults to **≤10** for both tabs. Ascendancy nodes, campaign rewards, free allocations and actions that leave the selected metric unchanged are excluded. Changing the metric reuses the calculated rows. **Standard** switches to PoB's original stats and rankings.

- **Cut** puts improvements first, then the smallest sacrifice per refunded point. Each refund includes the dependent nodes that would also come off the tree.
- **Add** puts the largest gain per point first. The calculation includes all travel nodes. The tree highlights paths according to this same score.
- **Anoint** ranks up to 20 additional Megalomaniac notables by their individual gain for the selected metric. It keeps your current anoint and jewels, skips passives you already have, and ignores travel, point limits and the selected weapon set. The gain reflects one extra notable across all three sets. It excludes the cost of a jewel socket and any jewel you might replace. If no notable improves the metric, the report says so.
- The right column gives the full point count. **1 pt only** limits results to single-point actions. Ties favour fewer points, then alphabetical order. Results fill in as the engine finishes each batch.
- Hover an entry for the sidebar comparison. Click it to locate the node.

The report measures the selected metric. Myriad Flurry changes how many Tempests you can deploy. One with Winter changes freeze consumption. Neither needs to increase average damage per hit to be important. Check the build's uncounted modifiers before cutting a node. A weapon-specific refund only frees a shared point if it brings down the largest weapon set.

## Fixed roles

**Spirit · reserved / total** shows the cost of enabled skills on each checked weapon set. Each set applies its own reservation efficiency to each gem. A red balance shows how much extra Spirit you need. The planner keeps the gems enabled so you can compare fixes. Hover comparisons and the power report measure Spirit left after reservations.

| Set | Calculation |
| --- | --- |
| I | The hurl estimate and cooldown of the parent Tempest skill. Mountain's Favour reads the local cold range on the set I weapon before physical conversion. The clear combo assumes the target stands on Unstable Ground if linked. |
| II | Snipe uses one Icy Blast on a frozen enemy with 30% extra cold once. Barrage enables the empowered condition. The number of repeats and freeze consumptions are outside this average. |
| II | Freezing Salvo uses the configured enemy and the active Freezing Mark curse before the freeze. Overwhelming Presence lowers the enemy's ailment threshold when enabled on set II and the configured enemy distance is within your Presence radius. The projected percentage assumes full seals, all impact areas cover one enemy, and normal hit chance. It excludes the post-freeze damage buff. |
| III | The slam estimate, Stampede movement speed, Ice Burst radius, effective hit pool, block and resistances. Parentheses on defences show totals before caps. |
| All | Each attribute shows the largest item requirement across the three sets. Parentheses show the smallest surplus or largest deficit against each set's own requirements. Gems are excluded. |

## Development

The calculation changes live in the PoE2 sync patches and the engine bridge. Reapply the checkout's patches with `cargo run -p pob-sync -- --source target/upstream/PathOfBuilding-PoE2` when the pinned upstream checkout is available locally. Test with `cargo test -p pob-engine --test tempest`, `bun run check` and `bun test src/lib`. The locale tests use the compressed packs in `target/locales`.
