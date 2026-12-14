-- The three roles stay fixed while the editor switches skills or weapon sets.
-- Each snapshot uses an isolated CALCULATOR environment, including for previews.
local T = {}
local cached
local function context(build)
	local output = build.calcsTab.mainOutput
	if cached and cached.output == output and cached.rev == build.outputRevision then return cached end
	local groups = {}
	for index, group in ipairs(build.skillsTab.socketGroupList) do
		if group.enabled ~= false then
			for _, gem in ipairs(group.gemList) do
				local id = gem.enabled ~= false and gem.gemData and gem.gemData.grantedEffectId
				if id then groups[id] = groups[id] or index end
			end
		end
	end
	if not groups.MutewindTempestPlayer then return end
	cached = { output = output, rev = build.outputRevision, groups = groups, snapshots = {} }
	return cached
end

-- The mark's build-up curse precedes the freeze, the damage buff follows it.
-- PoB normally applies both globals simultaneously. Limit this change to these
-- snapshots and keep the engine's own curse effect and enemy threshold math.
local function phase(env, id, groups)
	local salvo = id == "FreezingSalvoPlayer"
	for _, skill in ipairs(env.player.activeSkillList) do
		if skill.activeEffect.grantedEffect.id == "FreezingMarkPlayer" then
			local buffs = {}
			for _, buff in ipairs(skill.buffList) do
				if salvo and buff.type == "Curse" then buffs[#buffs + 1] = buff end
			end
			skill.buffList = buffs
		end
	end
	if salvo then
		for _, name in ipairs({ "Condition:Frozen", "Condition:Immobilised" }) do
			local filtered = {}
			for _, mod in ipairs(env.enemyDB.mods[name] or {}) do
				if mod.source ~= "Config" then filtered[#filtered + 1] = mod end
			end
			env.enemyDB.mods[name] = filtered
		end
	elseif id == "SnipePlayer" then
		env.modDB:NewMod("DamageGainAsCold", "BASE", 30, "Freezing Mark")
		env.enemyDB:NewMod("Condition:Frozen", "FLAG", true, "Freezing Mark")
		env.enemyDB:NewMod("Condition:Immobilised", "FLAG", true, "Freezing Mark")
		if groups.BarragePlayer then env.modDB:NewMod("Condition:Empowered", "FLAG", true, "Barrage") end
	end
end

local function requirements(env, result)
	local o = env.player.output
	for _, attr in ipairs({ "Str", "Dex", "Int" }) do
		local req = 0
		for _, src in ipairs(env.requirementsTable) do
			if src.source == "Item" then
				req = math.max(req, o[attr .. "RequirementsOn" .. src.sourceSlot] or 0)
			end
		end
		result[attr] = req
		result[attr .. "Margin"] = (o[attr] or 0) - req
	end
end

local function snapshot(build, ctx, set, add, remove, itemChange)
	local groups, calcs = ctx.groups, build.calcsTab.calcs
	local result = {}
	local triggerOffHandType
	local function run(id, index, defence, onSlam)
		local group = groups[id]
		if not group then return {} end
		-- During a footstep the hurl supplies the attack weapon, while only
		-- shared and III passives apply. Also retain the original set I result
		-- so the two timing hypotheses can be compared without double dipping.
		local weapon = onSlam and 1 or set
		local opts = {
			mainSocketGroup = group, weaponSet = weapon, skipWeaponSetContexts = true,
			passiveWeaponSet = set,
			activeSkillIndex = index or 1, statSets = { SnipePlayer = 3 },
			addNodes = add, removeNodes = remove,
		}
		if onSlam then opts.conditionOffHandType = triggerOffHandType end
		if itemChange and (not itemChange.weaponSet or itemChange.weaponSet == weapon) then
			opts.repSlotName, opts.repItem = itemChange.repSlotName, itemChange.repItem
			opts.toggleFlask, opts.toggleCharm = itemChange.toggleFlask, itemChange.toggleCharm
		end
		local env = calcs.initEnv(build, "CALCULATOR", opts)
		if set == 3 and not onSlam then
			-- Use the resolved offhand, including shield swaps and removals.
			-- Carry only the condition into the hit, never the shield's stats.
			local offHand = env.player.itemList["Weapon 2"]
			triggerOffHandType = offHand and offHand.type or false
		end
		if onSlam then env.modDB:NewMod("Condition:Moving", "FLAG", true, "Stampede") end
		phase(env, id, groups)
		calcs.perform(env, not defence)
		local skill, o = env.player.mainSkill, env.player.output
		if not result.Str then
			requirements(env, result)
			-- Keep the signed balance. PoB caps SpiritReserved at the pool
			-- size, even when the enabled skills cost more than that.
			result["spirit" .. set] = o.SpiritUnreserved
			result["spirit" .. set .. "Capacity"] = o.Spirit
		end
		local wanted = index == 2 and "MutewindTempestSnowballPlayer" or id
		if skill.activeEffect.grantedEffect.id ~= wanted then return {} end
		return o, skill
	end
	if set == 1 then
		result.ice = run("MutewindTempestPlayer", 2).AverageDamage
		result.cooldown = run("MutewindTempestPlayer", 1).Cooldown
	elseif set == 2 then
		result.snipe = run("SnipePlayer").AverageDamage
		local o, skill = run("FreezingSalvoPlayer")
		if o.FreezeBuildupAvg and skill then
			-- One shot plus repeats per seal and additional projectile.
			result.shots = (o.ProjectileCount or 1) + skill.skillModList:Sum("BASE", skill.skillCfg, "SealCount")
			result.freeze = o.FreezeBuildupAvg * result.shots * (o.HitChance or 100) / 100
		end
	else
		local o = run("StampedePlayer", 1, true)
		result.speed = o.EffectiveMovementSpeedMod and (o.EffectiveMovementSpeedMod - 1) * 100
		result.ehp, result.block = o.TotalEHP, o.BlockChance
		result.blockTotal = o.BlockChance and o.BlockChance + (o.BlockChanceOverCap or 0)
		for _, element in ipairs({ "Fire", "Cold", "Lightning", "Chaos" }) do
			result[element] = o[element .. "Resist"]
			result[element .. "Total"] = o[element .. "ResistTotal"]
		end
		result.radius = run("MutewindTempestPlayer", 2).AreaOfEffectRadiusMetres
		result.iceOnSlam = run("MutewindTempestPlayer", 2, false, true).AverageDamage
	end
	return result
end

local function project(build, ctx, mode, add, remove, itemChange)
	local metrics = {}
	for set = 1, 3 do
		local row = ctx.snapshots[set]
		if not row or mode == 0 or mode == set then
			row = snapshot(build, ctx, set, add, remove, itemChange)
			if not add and not remove and not itemChange then ctx.snapshots[set] = row end
		end
		for key, value in pairs(row) do
			if metrics[key] then
				-- Requirements are maxima, headroom is the tightest set's.
				value = (key:find("Margin") and math.min or math.max)(metrics[key], value)
			end
			if value == value and math.abs(value) < math.huge then metrics[key] = value end
		end
	end
	return metrics
end

function T.values(build)
	local ctx = context(build)
	if not ctx then return end
	if not ctx.base then ctx.base = project(build, ctx) end
	return ctx.base
end

local function difference(base, nextValues)
	local delta = {}
	for k, v in pairs(base) do
		-- Removing a required weapon can leave its skill without a damage
		-- output. It no longer contributes a hit. A missing cooldown is not
		-- a zero-second cooldown, so don't report that as an improvement.
		local after = nextValues[k]
		if after then
			delta[k] = after - v
		elseif k ~= "cooldown" then
			delta[k] = -v
		end
	end
	return delta
end

function T.delta(build, node, mode, nodes, granted)
	local base = T.values(build)
	if not base then return end
	local cut = node.alloc or granted
	local affected = nodes or { [granted and node.id or node] = true }
	if cut then mode = nodes and 0 or node.allocMode or 0 end
	if node.ascendancyName then mode = 0 end
	local nextValues = project(build, cached, mode or 0, not cut and affected or nil, cut and affected or nil)
	-- Tree-granted gems remain in the editor during a hypothetical refund.
	-- Losing the granting node removes the burst completely.
	local group = build.skillsTab.socketGroupList[cached.groups.MutewindTempestPlayer]
	local source = tonumber((group.source or ""):match("^Tree:(%d+)$"))
	if cut and source and affected[build.spec.nodes[source]] then
		nextValues.ice, nextValues.iceOnSlam, nextValues.radius = 0, 0, 0
	end
	return difference(base, nextValues)
end

-- A main-hand replacement in I affects both Burst calculations. Supplying
-- repItem only in the relevant set prevents a two-hander from displacing
-- the bow's quiver or the Stampede shield in the other snapshots.
function T.itemDelta(build, change)
	local base = T.values(build)
	if not base then return end
	local slot = change.repSlotName and build.itemsTab.slots[change.repSlotName]
	change.weaponSet = slot and slot.weaponSet
	local mode = change.weaponSet
	if not mode or mode == 1 then mode = 0 end
	return difference(base, project(build, cached, mode, nil, nil, change))
end
-- Prefer the actual equipped slot, even if PoB is currently showing a
-- different skill/set. For loose weapons choose the matching role. PoB
-- still enumerates its valid comparison slots for rings, jewels, etc.
function T.comparisonSlot(build, item, requested)
	local tab = build.itemsTab
	if requested and tab.slots[requested] and tab:IsItemValidForSlot(item, requested) then
		return tab.slots[requested]
	end
	for _, slot in ipairs(tab.orderedSlots) do
		if tab.items[slot.selItemId] == item then return slot end
	end
	local name
	if item.type == "Bow" then name = "Weapon 1 Swap"
	elseif item.type == "Quiver" then name = "Weapon 2 Swap"
	elseif item.type == "Shield" then name = "Weapon 2 Set 3"
	elseif item.base.weapon then name = item.base.tags.onehand and "Weapon 1 Set 3" or "Weapon 1"
	end
	local slot = name and tab.slots[name]
	if slot and slot.weaponSet <= tab:GetWeaponSetCount() and tab:IsItemValidForSlot(item, name) then return slot end
end

function T.attachTooltip(build, tt, item, requested)
	if not T.values(build) then return end
	tt.tempestSlot = T.comparisonSlot(build, item, requested)
	tt.tempestCompare = function(change, header)
		local slot = change.repSlotName and build.itemsTab.slots[change.repSlotName]
		local removing = slot and not change.repItem
		local label = slot and (slot.label or slot.slotName)
		if slot and slot.weaponSet then
			label = (slot.slotName:match("^Weapon 1") and "Main hand " or "Off hand ") .. string.rep("I", slot.weaponSet)
		end
		tt:AddLine(14, header)
		local line = tt.lines[#tt.lines]
		line.metrics = T.itemDelta(build, change)
		line.metricLabel = label and ((removing and "Remove " or "Equip ") .. label)
			or (header:find("Deactivating") and "Deactivate" or "Activate")
	end
end
return T
