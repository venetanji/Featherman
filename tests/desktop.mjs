import {chromium} from "playwright";
import {spawn} from "node:child_process";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import {createInterface} from "node:readline";
const profile = fs.mkdtempSync(path.resolve("dist/profile-"));
fs.mkdirSync("evidence",{recursive:true});
const child = spawn(process.argv[2] || "./dist/Featherman/Featherman", [
    "--ozone-platform=headless", "--disable-gpu", "--remote-debugging-port=0",
    "--user-data-dir="+profile
], {env:{...process.env, XDG_CONFIG_HOME:profile, XDG_CACHE_HOME:profile}});
try {
    const endpoint=await new Promise((resolve,reject)=>{
        const timeout=setTimeout(()=>reject(Error("No local debugging endpoint")),20000);
        child.once("exit",code=>{clearTimeout(timeout);reject(Error("Launch failed "+code))});
        createInterface({input:child.stderr}).on("line",line=>{
            const match=line.match(/DevTools listening on (ws:\/\/127\.0\.0\.1:.+)/);
            if(match){clearTimeout(timeout);resolve(match[1])}
            if(/FATAL|Uncaught/.test(line)) console.error(line);
        });
    });
    const browser=await chromium.connectOverCDP(endpoint);
    const context=browser.contexts()[0];
    const page=context.pages()[0] || await context.waitForEvent('page');
    const errors=[];
    page.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
    page.on("requestfailed",r=>console.error("failed",r.url()));
    await page.waitForFunction(()=>window.cc?.director?.getRunningScene()?.lobby);
    assert.equal(page.url(),"featherman://play/index.html");
    assert.equal(await page.evaluate(()=>typeof window.require),"undefined");
    await page.setViewportSize({width:1280, height:800});
    await page.waitForTimeout(800);
    await page.screenshot({path:"evidence/linux-lobby.png"});
    await page.keyboard.press("Enter");
    await page.waitForFunction(()=>cc.director.getRunningScene().script);
    await page.waitForTimeout(900);
    await page.keyboard.down("ArrowUp");
    await page.waitForFunction(()=>cc.director.getRunningScene().gameLayer.bird.y>1070);
    await page.keyboard.up("ArrowUp");
    await page.keyboard.press("Space");
    await page.waitForFunction(()=>cc.director.getRunningScene().uiLayer.questWindow.open);
    await page.waitForTimeout(800);
    await page.screenshot({path:"evidence/linux-landing.png"});
    await page.reload();
    await page.waitForFunction(()=>window.cc?.director?.getRunningScene()?.lobby);
    await page.waitForTimeout(800);
    const canvas=await page.locator("#gameCanvas").boundingBox();
    const overlay=await page.locator("#overlay").boundingBox();
    for (const property of ["x","y","width","height"]) {
        assert.ok(Math.abs(canvas[property]-overlay[property])<2, "HUD alignment at 1280 × 800: "+property);
    }
    await page.evaluate(fs.readFileSync("tests/seed.js","utf8"));
    await page.keyboard.press("Enter");
    await page.waitForFunction(()=>cc.director.getRunningScene().script);
    await page.evaluate(fs.readFileSync("tests/pilot.js","utf8"));
    const result=await page.evaluate(()=>{
        pilot.tutorial();
        for (let i=0;i<3;i++) {
            pilot.north();
            pilot.hatch();
            pilot.south();
            if(i<2) pilot.shop();
        }
        return pilot.state();
    });
    assert.ok(result.victory && result.flock===5 && result.seasons>=4);
    await page.waitForTimeout(500);
    await page.screenshot({path:"evidence/linux-victory.png"});
    console.log("Linux tutorial",result);
    assert.deepEqual(errors,[]);
    console.log("Linux launcher reached the wetland dialogue offline");
    await browser.close();
} finally {
    child.kill();
}
