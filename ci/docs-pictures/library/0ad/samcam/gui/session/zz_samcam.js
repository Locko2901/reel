/**
 * Recording helper, set by -conf: samcam.from (game seconds played at samcam.rate times speed
 * before it), samcam.end (the game seconds at which the game quits), samcam.mode (pan: the view
 * moves in a straight line from samcam.pan's x1,z1 to x2,z2 over the window, at the player's own
 * angle and zoom; army: follows the local player's soldier nearest the middle of their fighting,
 * picked again every four game seconds; free: leaves the camera), samcam.log (prints each ten game seconds the battle state and the own units fighting).
 * While it fast forwards, the camera waits over the map's empty corner, which draws quickly. The
 * version label of the top panel and the chat lines (the AIs' talk to their allies) stay hidden.
 */
var g_SamCam = {
	"from": +Engine.ConfigDB_GetValue("user", "samcam.from") || 0,
	"end": +Engine.ConfigDB_GetValue("user", "samcam.end") || 0,
	"rate": +Engine.ConfigDB_GetValue("user", "samcam.rate") || 20,
	"mode": Engine.ConfigDB_GetValue("user", "samcam.mode") || "free",
	"pan": (Engine.ConfigDB_GetValue("user", "samcam.pan") || "").split(",").map(Number),
	"log": Engine.ConfigDB_GetValue("user", "samcam.log") == "true",
	"lastLog": -1,
	"parked": false,
	"time": 0,
	"panStart": 0,
	"picked": -100
};

function samcamFighting()
{
	let fighting = [];
	for (let ent of Engine.GuiInterfaceCall("GetPlayerEntities") || [])
	{
		let state = GetEntityState(ent);
		if (state && state.unitAI && state.unitAI.state && state.unitAI.state.indexOf("COMBAT") != -1 && state.position &&
			state.identity && state.identity.classes.some(c => c == "Soldier" || c == "Siege" || c == "Champion" || c == "Hero"))
			fighting.push(state);
	}
	return fighting;
}

/** The soldier nearest the middle of the fight, so the camera sits where most of it is. */
function samcamMiddle(fighting)
{
	let x = 0, z = 0;
	for (let s of fighting)
	{
		x += s.position.x;
		z += s.position.z;
	}
	x /= fighting.length;
	z /= fighting.length;
	let best = fighting[0], dist = Infinity;
	for (let s of fighting)
	{
		let d = (s.position.x - x) ** 2 + (s.position.z - z) ** 2;
		if (d < dist)
		{
			dist = d;
			best = s;
		}
	}
	return best;
}

registerSimulationUpdateHandler(() => {
	let t = GetSimState().timeElapsed / 1000;
	g_SamCam.time = t;
	if (g_SamCam.end && t >= g_SamCam.end)
		Engine.Exit();
	Engine.SetSimRate(t < g_SamCam.from ? g_SamCam.rate : 1);
	if (g_SamCam.log && Math.floor(t / 10) != g_SamCam.lastLog)
	{
		g_SamCam.lastLog = Math.floor(t / 10);
		let battle = Engine.GuiInterfaceCall("GetBattleState", Engine.GetPlayerID());
		print("samcam t=" + Math.round(t) + " battle=" + battle + " fighting=" + samcamFighting().length + "\n");
	}
	if (t < g_SamCam.from - 3)
	{
		if (!g_SamCam.parked)
		{
			Engine.CameraMoveTo(24, 24);
			g_SamCam.parked = true;
		}
		return;
	}
	if (g_SamCam.mode == "army")
	{
		let followed = Engine.GetFollowedEntity();
		if (followed > 0 && GetEntityState(followed) && t < g_SamCam.picked + 4)
			return;
		let fighting = samcamFighting();
		if (fighting.length)
		{
			let middle = samcamMiddle(fighting);
			if (middle.id != followed)
				Engine.CameraFollow(middle.id);
			g_SamCam.picked = t;
		}
	}
});

var samcamOnTick = onTick;
onTick = function()
{
	samcamOnTick();
	Engine.GetGUIObjectByName("buildLabel").hidden = true;
	Engine.GetGUIObjectByName("chatLines").hidden = true;
	let p = g_SamCam.pan;
	if (g_SamCam.mode != "pan" || p.length != 4 || g_SamCam.time < g_SamCam.from - 3)
		return;
	if (!g_SamCam.panStart)
		g_SamCam.panStart = Date.now();
	let k = Math.min(1, (Date.now() - g_SamCam.panStart) / 1000 / Math.max(1, g_SamCam.end - g_SamCam.from + 3));
	Engine.CameraMoveTo(p[0] + (p[2] - p[0]) * k, p[1] + (p[3] - p[1]) * k);
};
