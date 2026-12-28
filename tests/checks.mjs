import assert from "node:assert/strict";
import fs from "node:fs";

// Isolated interaction and collision fixtures. The subsequent complete flights
// use separate pages and never set stamina, position or progression.
export async function interactions(browser, url) {
    const page=await browser.newPage({viewport:{width:500,height:800},hasTouch:true});
    const errors=[];
    page.on("pageerror", e=>errors.push(e.message));
    const key=k=>page.keyboard.press(k);
    const lobby=async()=>{
        await page.goto(url);
        await page.waitForFunction(()=>window.cc?.director?.getRunningScene()?.lobby);
        await page.waitForTimeout(800);
    };
    await lobby();
    await page.touchscreen.tap(480,770);
    await page.waitForFunction(()=>cc.director.getRunningScene().lobby.infoPage.visible);
    await page.waitForTimeout(350);
    await page.screenshot({path:"evidence/about.png"});
    await key("Escape");
    await page.touchscreen.tap(40,760);
    await page.waitForFunction(()=>cc.director.getRunningScene().lobby.settingPop.visible);
    await key("ArrowDown"); await key("Enter"); await key("ArrowDown"); await key("Enter");
    await lobby();
    assert.deepEqual(await page.evaluate(()=>[FM.GUIDE,FM.SOUND]),[false,false]);
    await page.touchscreen.tap(250,570);
    await page.waitForFunction(()=>cc.director.getRunningScene().script);
    const client=await page.context().newCDPSession(page);
    const touch=(type,y)=>client.send("Input.dispatchTouchEvent",{type,touchPoints:y?[{x:250,y}]:[]});
    await touch("touchStart",600);
    await touch("touchMove",490);
    await page.waitForFunction(()=>cc.director.getRunningScene().gameLayer.bird.y>1070);
    await touch("touchEnd");
    await page.touchscreen.tap(250,590);
    await page.waitForFunction(()=>cc.director.getRunningScene().uiLayer.questWindow.open);
    await page.waitForTimeout(700);
    await page.screenshot({path:"evidence/wetland.png"});
    for(let i=0;i<3;i++) await page.touchscreen.tap(250,410);
    await page.waitForFunction(()=>!FM.GAME_PAUSED);
    await page.waitForTimeout(500);
    await key("ArrowRight");
    await key("Escape");
    const snapshot=()=>page.evaluate(()=>{
        const world=cc.director.getRunningScene().gameLayer;
        return [FM.GAME_PAUSED,world.bird.body.p,world.seasons.winterBody.p,FM.STAMINA,FM.TOTAL_FLAPS];
    });
    const frozen=await snapshot();
    assert.equal(frozen[0],true);
    await page.waitForTimeout(700);
    assert.deepEqual(await snapshot(),frozen);
    await page.screenshot({path:"evidence/pause.png"});
    await key("Escape");
    assert.equal((await snapshot())[0],false);
    await key("Escape");
    await page.evaluate(()=>{window.oldScene=cc.director.getRunningScene()});
    await key("r");
    await page.waitForFunction(()=>cc.director.getRunningScene()!==oldScene && cc.director.getRunningScene().script);
    assert.deepEqual(await page.evaluate(()=>[FM.SEASONS_PASSED,FM.STICKS,FM.TOTAL_FLAPS,FM.FLOCK,FM.SCORE,FM.FEATHER_COUNT,FM.COINS,FM.GAME_PAUSED]),
        [0,0,0,1,0,3,10,false]);
    await page.evaluate(fs.readFileSync("tests/pilot.js","utf8"));
    await page.evaluate(()=>{
        const {gameLayer:w,uiLayer:ui}=cc.director.getRunningScene();
        const bird=w.bird;
        function check(value,msg){if(!value)throw Error(msg)}
        pilot.tick(420);
        const rain=new Rain(w);
        rain.body.p=cc.p(bird.body.p);
        pilot.tick(2);
        check(bird.damping<1,"rain contact");
        rain.body.p=cc.p(0,0);
        pilot.tick(2);
        check(bird.damping===1,"rain exit");
        FM.STAMINA=10;
        const food=new Collectible(["fish"],cc.p(bird.body.p),w);
        food.collided=false;
        w.collectibles.push(food);
        w._map.addChild(food);
        pilot.tick(2);
        check(food.collided && FM.STAMINA===410 && FM.SCORE===FM.COLLECTIBLE_POINTS,"food and score");
        bird.setState(SM.BIRD.FLYING);
        const storm=new Storm(w);
        FM.randomSigned=()=>-0.18; // fixed impact away from the guide trigger
        storm.body.p=cc.p(bird.body.p);
        pilot.tick(2);
        check(bird.isConfused() && FM.STAMINA<410,"storm impact");
        storm.body.p=cc.p(0,0);
        pilot.tick(50);
        check(!bird.isConfused(),"recovery");
        bird.body.p=cc.p(1350,970);
        bird.body.setVel(cp.vzero);
        pilot.tick(50);
        bird.land();
        FM.STAMINA=0;
        pilot.tick(60);
        check(ui.revive.rootNode.visible,"revive "+JSON.stringify(pilot.state()));
        pilot.press();
        pilot.tick(25);
        check(FM.FEATHER_COUNT===2 && FM.STAMINA===FM.MAXSTAMINA,"feather use");
        FM.FEATHER_COUNT=0;
        FM.STAMINA=0;
        pilot.tick(60);
        check(ui.nofeathers.rootNode.visible && !ui.victory.rootNode.visible,"exhaustion cannot win");
    });
    await page.waitForTimeout(400);
    await page.screenshot({path:"evidence/exhaustion.png"});
    assert.deepEqual(errors,[]);
    await page.close();
    console.log("Touch, settings, pause, restart, collision and exhaustion checks passed");
}
