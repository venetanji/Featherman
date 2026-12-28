import {copyFileSync, mkdirSync, readFileSync, rmSync, readdirSync} from "node:fs";
import path from "node:path";
import {runInNewContext} from "node:vm";

const output = "dist/web";
const json = file => JSON.parse(readFileSync(file, "utf8"));
const config = json("project.json");
const engine = "frameworks/cocos2d-html5";
const files = new Set(["index.html", "main.js", "project.json", "fonts/nunito.woff2",
    "fonts/OFL.txt", "res/maps/tilesets/cliffs/cliff1.png", "res/maps/tilesets/STORE.png", engine+"/CCBoot.js", engine+"/moduleConfig.json"]);
const modules = json(engine+"/moduleConfig.json").module;
const seen = new Set();
function include(name) {
    if (seen.has(name)) return;
    seen.add(name);
    if (name.endsWith(".js")) files.add(engine+"/"+name);
    else for (const child of modules[name]) include(child);
}
["core", ...config.modules].forEach(include);
for (const name of readdirSync(engine+"/licenses")) files.add(engine+"/licenses/"+name);
for (const file of config.jsList) files.add(file);

// Only the root Studio exports named by the actual game and their dependencies.
// Never stage the checkout, native frameworks, signing data or alternate exports.
const manifest = {};
runInNewContext(readFileSync("src/resource.js","utf8"), manifest);
for (const file of manifest.g_resources) {
    files.add(file);
    if (file.endsWith(".json")) {
        for (const asset of json(file).Content.Content.UsedResources) {
            if (!asset.endsWith(".ttf")) files.add("res/"+asset);
        }
    }
}
for (const name of readdirSync("res/particles")) {
    if (name.endsWith(".png")) files.add("res/particles/"+name);
}
rmSync(output, {recursive:true,force:true});
for (const file of files) {
    if (!/^(index\.html|main\.js|project\.json|fonts\/(nunito\.woff2|OFL\.txt)|src\/[\w/]+\.js|frameworks\/cocos2d-html5\/(?:[\w/.-]+\.js|moduleConfig\.json|licenses\/LICENSE_[\w.-]+\.txt)|res\/(?:[\w/ .-]+\.(?:png|tmx|plist)|[\w-]+\.json|sound\/mp3\/[\w]+\.(?:mp3|wav)))$/.test(file)
        || /\.\.|sdkbox|coinshop|sunday|secret|credential|keystore/i.test(file)) throw Error("Unexpected asset "+file);
    mkdirSync(path.dirname(output+"/"+file), {recursive:true});
    copyFileSync(file, output+"/"+file);
}
console.log("Staged", files.size, "offline files");
