// Fixed scheduler ticks and virtual standard gamepad. Observe the actual map,
// flying the same course a player can follow, without setting game state.
(() => {
    const scene = cc.director.getRunningScene();
    const {gameLayer:w, uiLayer:ui, script} = scene;
    const player = w.bird;
    const pad = {axes:[0,0],buttons:Array.from({length:16}, () => ({pressed:false}))};
    Object.defineProperty(navigator, "getGamepads", {value:()=>[pad], configurable:true});
    cc.director.pause();
    const scheduler = cc.director.getScheduler();
    let time = 0;
    function tick(frames=1) {
        while (frames--) {
            scheduler.update(1/60);
            time++;
            if (!Number.isFinite(player.body.p.x + player.body.p.y + FM.STAMINA)) throw Error("non-finite flight");
        }
    }
    function press(i=0, frames=1) {
        pad.buttons[i].pressed = true;
        tick(frames);
        pad.buttons[i].pressed = false;
        tick();
    }
    function state() {
        return {t:Math.floor(time/60), x:Math.round(player.x),y:Math.round(player.y),
            step:script.nextTutArea, stamina:Math.floor(FM.STAMINA),feathers:FM.FEATHER_COUNT,
            flock:FM.FLOCK, sticks:FM.STICKS, seasons:FM.SEASONS_PASSED, hatch:FM.HATCHED,
            score:Math.floor(FM.SCORE),area:Object.keys(player.currentAreas), state:player.state,
            frozen:FM.GAME_PAUSED, dialog:ui.questWindow.open && ui.questWindow.messageLabel.getString(),
            store:ui.featherStore.rootNode.visible, victory:ui.victory.rootNode.visible};
    }
    function fail(msg) {throw Error(msg+" "+JSON.stringify(state()))}
    function dismiss() {
        for (let i=0; i<20 && ui.questWindow.open; i++) {
            tick(36);
            press();
        }
        tick(32);
    }
    function recover() {
        if (ui.questWindow.open) dismiss();
        if (ui.revive.rootNode.visible) { tick(50); press(); tick(32); }
        if (ui.nofeathers.rootNode.visible) fail("exhausted");
        if (ui.featherStore.rootNode.visible) {tick(50); press(); tick(10)}
    }
    function fly(point, radius=36) {
        if (!point) fail("missing destination");
        for (let i=0;i<7200;i++) {
            if (w.incubating || ui.featherStore.rootNode.visible || ui.victory.rootNode.visible) {
                pad.axes = [0,0];
                return;
            }
            if (FM.GAME_PAUSED) recover();
            const p = player.body.p;
            const dx = point.x-p.x, dy=point.y-p.y, d=Math.hypot(dx,dy);
            if (d < radius && !player.isConfused()) {
                pad.axes = [0,0];
                press();
                tick(5);
                return;
            }
            pad.axes = [dx/d,-dy/d];
            tick();
        }
        fail("could not reach "+JSON.stringify(point));
    }
    const nearest = list => list.sort((a,b)=>cc.pDistance(a,player.body.p)-cc.pDistance(b,player.body.p))[0];
    function tutorial() {
        for (let name of ["tut1","tut2","rescue","tut3","tut4"]) {
            if (script.nextTutArea !== name) fail("expected "+name);
            const target = name === "rescue" ? script.rescue.body.p : script.areas.find(a=>a.name===name).centroid;
            fly(target);
            if (name!=="rescue" && !ui.questWindow.open) fail("no dialogue "+name);
            dismiss();
        }
        if (FM.FLOCK !== 2 || script.nextTutArea !== "sticks") fail("guide");
    }
    function north() {
        while (FM.HATCHED) {
            tick(60);
            if (time > 60*2000) fail("winter stalled");
        }
        tick(180);
        if (!w.islands.length && script.nextTutArea === "store") {
            while (w.seasons.winterBody.p.y-w.mapHeightPx/2 < 2800 && FM.SEASON) tick(30);
            fly(script.areas.find(a=>a.name==="tut3").centroid);
            recover();
            tick(210);
        }
        // Keep pace with the receding snow and feed at actual islands.
        const limit=time+60*240;
        while (player.y < w.mapHeightPx - 2000) {
            if (time > limit) fail("northbound migration stalled");
            const stops = w.islands.map(a=>a.center).filter(p=>p.y > player.y+500 && p.y < player.y+2400);
            if (!stops.length) break;
            const target = nearest(stops.filter(p=>p.y>player.y+1300)) || nearest(stops);
            while (w.seasons.winterBody.p.y-w.mapHeightPx/2 < target.y-350 && FM.SEASON) tick(30);
            fly(target);
            recover();
            tick(180);
        }
        for (let i=0;i<9 && FM.STICKS<3 && !w.incubating;i++) {
            const sticks = w.collectibles.filter(a=>a instanceof Stick && !a.collided).map(a=>a.body.p);
            fly(nearest(sticks));
            dismiss();
            recover();
        }
        if (FM.STICKS<3) fail("sticks");
        for (let i=0;i<4 && !w.incubating;i++) {
            fly(nearest([...w.cliffs]), 24);
            dismiss();
        }
        if (!w.incubating) fail("no nest");
        if (w._map.y > 1500 - w.mapHeightPx) fail("camera did not follow the northbound flock");
    }
    function hatch() {
        const before = FM.FLOCK, sticks = FM.STICKS;
        press(0,20);
        tick(20);
        if (FM.FLOCK!==before) fail("early hatch");
        press(0,240);
        if (FM.FLOCK!==before+FM.CURRENT_CHAPTER.EGGS_PER_BATCH || FM.STICKS!==sticks-3) fail("hatch "+ui.hatchingUi.timeline.getCurrentFrame());
        dismiss();
    }
    function south() {
        const limit=time+60*240;
        while (player.y > 3200 && w.islands.length) {
            if (time > limit) fail("southbound migration stalled");
            const stops = w.islands.map(a=>a.center).filter(p=>p.y < player.y-1500 && p.y > player.y-3000);
            if (!stops.length) break;
            fly(nearest(stops));
            recover();
            tick(180);
        }
        if (!w.islands.length && FM.STAMINA < 0.8*FM.MAXSTAMINA) {
            fly(script.areas.find(a=>a.name==="tut3").centroid);
            recover();
            tick(180);
        }
        fly(w.storeTarget);
        dismiss();
        tick(70);
        if (!ui.victory.rootNode.visible && !ui.featherStore.rootNode.visible) fail("store");
    }
    function shop() {
        if (FM.COINS >= 10) {
            const count = FM.FEATHER_COUNT, coins=FM.COINS;
            press(15); press();
            if (FM.COINS!==coins-10 || FM.FEATHER_COUNT!==count+1) fail("exchange");
        }
        press(1);
        tick(20);
        if (FM.GAME_PAUSED) fail("store stuck");
    }
    window.pilot={tick,press,fly,tutorial,state,north,hatch,south,shop,dismiss};
    tick(20);
})();
