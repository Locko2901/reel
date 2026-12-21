Trigger.prototype.SamScoutLog = function()
{
	let cmpTimer = Engine.QueryInterface(SYSTEM_ENTITY, IID_Timer);
	let cmpRange = Engine.QueryInterface(SYSTEM_ENTITY, IID_RangeManager);
	let t = Math.round(cmpTimer.GetTime() / 1000);
	let parts = [];
	for (let player of [1, 2])
	{
		let fighting = 0, units = 0, buildings = 0, x = 0, z = 0;
		for (let ent of cmpRange.GetEntitiesByPlayer(player))
		{
			let cmpIdentity = Engine.QueryInterface(ent, IID_Identity);
			if (!cmpIdentity)
				continue;
			let classes = cmpIdentity.GetClassesList();
			if (classes.indexOf("Structure") != -1)
				++buildings;
			if (classes.indexOf("Unit") == -1)
				continue;
			++units;
			let cmpUnitAI = Engine.QueryInterface(ent, IID_UnitAI);
			let cmpPosition = Engine.QueryInterface(ent, IID_Position);
			if (cmpUnitAI && cmpUnitAI.GetCurrentState().indexOf("COMBAT") != -1 && cmpPosition && cmpPosition.IsInWorld())
			{
				++fighting;
				let p = cmpPosition.GetPosition2D();
				x += p.x;
				z += p.y;
			}
		}
		parts.push("p" + player + " units " + units + " buildings " + buildings + " fighting " + fighting +
			(fighting ? " at " + Math.round(x / fighting) + "," + Math.round(z / fighting) : ""));
	}
	print("samscout t=" + t + " " + parts.join(" | ") + "\n");
};

{
	let cmpTrigger = Engine.QueryInterface(SYSTEM_ENTITY, IID_Trigger);
	cmpTrigger.RegisterTrigger("OnInterval", "SamScoutLog", { "enabled": true, "delay": 10000, "interval": 10000 });
}
