// Lay out original Studio layers as optional Steam library artwork.
import {chromium} from "playwright";
import {copyFileSync,readFileSync,mkdirSync} from "node:fs";
const out="dist/Featherman/artwork";
mkdirSync(out,{recursive:true});
const src="cocosstudio/spritesheets/nonGameUi/lobby/";
const image = file => "data:image/"+(file.endsWith(".png")?"png":"jpeg")+";base64,"+readFileSync(src+file,"base64");
copyFileSync(src+"text.png",out+"/logo.png");
copyFileSync("cocosstudio/spritesheets/newicon/icon72x72.png",out+"/icon.png");
const browser=await chromium.launch({executablePath:process.env.CHROME || "/usr/bin/chromium"});
try {
    for (const [name,width,height] of [["cover",600,900],["grid",920,430],["hero",1920,620]]) {
        const portrait=name==="cover", hero=name==="hero";
        const page=await browser.newPage({viewport:{width,height}});
        await page.setContent(`<style>
            body {margin:0; overflow:hidden; background:#184152 url(${image("feathermanbg.jpg")}) center 46%/cover}
            img {position:absolute; transform:translate(-50%,-50%)}
            .pair {width:${portrait?"118vw":"126vh"}; top:${portrait?"45%":"56%"}; left:${portrait?"50%":hero?"70%":"75%"}}
            .title {width:${portrait?"124vw":"73vw"};top:${portrait?"73%":"49%"};left:${portrait?"53%":"33%"}}
            </style>
            <img class="pair" src="${image("bird.png")}">
            <img class="pair" src="${image("featherman.png")}">
            ${hero?"":'<img class="title" src="'+image("text.png")+'">'}`);
        await page.screenshot({path:out+"/"+name+".png"});
        await page.close();
    }
} finally { await browser.close(); }
