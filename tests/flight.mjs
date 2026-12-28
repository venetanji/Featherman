import {interactions} from "./checks.mjs";
import {chromium} from 'playwright';
import fs from 'node:fs';
import assert from 'node:assert/strict';
import http from 'node:http';
import path from 'node:path';
fs.mkdirSync('evidence',{recursive:true});
const server=http.createServer((req,res)=>{
    const file=path.resolve('dist/web','.'+decodeURIComponent(new URL(req.url,'http://localhost').pathname));
    if(!file.startsWith(path.resolve('dist/web')+'/') || !fs.existsSync(file)) return res.writeHead(404).end();
    const mime={'.html':'text/html','.js':'text/javascript','.json':'application/json','.png':'image/png','.woff2':'font/woff2','.mp3':'audio/mpeg','.wav':'audio/wav'};
    res.setHeader('content-type',mime[path.extname(file)] || 'application/octet-stream');
    fs.createReadStream(file).pipe(res);
});
await new Promise(r=>server.listen(0,'127.0.0.1',r));
const browser=await chromium.launch({executablePath:process.env.CHROME || '/usr/bin/chromium'});
const errors=[];
const page=await browser.newPage({viewport:{width:500,height:800}});
page.on('pageerror',e=>{errors.push(e.message); console.error(e.stack.slice(0,500))})
    .on('response',r=>{if(r.status()>=400) errors.push(r.url())});
await page.addInitScript(()=>{let seed=123456; Math.random=()=>((seed=Math.imul(seed,1664525)+1013904223>>>0)/4294967296)});
await page.goto('http://127.0.0.1:'+server.address().port+'/index.html');
const shot = async name=>{
    await page.waitForTimeout(350);
    await page.screenshot({path:'evidence/'+name+'.png'});
};
const ready = ()=>page.waitForFunction(()=>window.cc?.director?.getRunningScene()?.lobby);
const key = k=>page.keyboard.press(k);
const pilot = async code=>{
    const state=await page.evaluate(code=>{window.pilot[code]();return window.pilot.state()},code);
    console.log(code,JSON.stringify(state));
    return state;
};
try {
    if(!process.argv[2] || process.argv[2]==="checks") await interactions(browser,page.url());
    for(const mode of (process.argv.slice(2).length?process.argv.slice(2).filter(x=>x!=="checks").map(Number):[0,1,2,3])) {
        await ready();await page.waitForTimeout(800);
        await shot('lobby');
        if(mode) {
            await key("ArrowDown");await key("Enter");await page.waitForTimeout(300);
            for(let i=1;i<mode;i++)await key("ArrowDown");
            await shot('levels');
        }
        await page.evaluate(fs.readFileSync('tests/seed.js','utf8'));
        await key('Enter');
        await page.waitForFunction(()=>cc.director.getRunningScene().script);
        await page.waitForTimeout(150);
        assert.equal(await page.evaluate(()=>FM.CURRENT_CHAPTER.N),mode+1);
        await page.evaluate(fs.readFileSync('tests/pilot.js','utf8'));
        await pilot('state');
        if(!mode) await pilot('tutorial');
        for(let i=0;i<7;i++) {
            await pilot('north');await shot(mode+'-nest');
            await pilot('hatch');
            const state=await pilot('south');
            if(state.victory) {
                assert.ok(state.flock >= [5,10,15,20][mode]);
                await shot(mode+'-victory');
                break;
            }
            await shot(mode+'-store');
            await pilot('shop');
            assert.ok(i<6);
        }
        await page.reload();
    }
    assert.deepEqual(errors,[]);
} catch(e){await shot('failed');throw e}
finally{server.close();await browser.close()}
