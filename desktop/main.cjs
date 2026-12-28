const {app, BrowserWindow, protocol, session, net} = require("electron");
const path = require("node:path");
const {pathToFileURL} = require("node:url");

protocol.registerSchemesAsPrivileged([{
    scheme: "featherman",
    privileges: {standard: true, secure: true, supportFetchAPI: true}
}]);
const root = path.join(__dirname, "web");
const origin = "featherman://play/";
let game;
app.whenReady().then(() => {
    protocol.handle("featherman", request => {
        if (!request.url.startsWith(origin)) return new Response(null, {status:403});
        const resource = decodeURIComponent(new URL(request.url).pathname);
        const file = path.resolve(root, "." + resource);
        if (!file.startsWith(root + path.sep)) return new Response(null, {status:403});
        return net.fetch(pathToFileURL(file).href);
    });
    session.defaultSession.setPermissionRequestHandler((_, __, reply) => reply(false));
    session.defaultSession.webRequest.onBeforeRequest({urls:["http://*/*","https://*/*","ws://*/*","wss://*/*"]},
        (_, reply) => reply({cancel:true}));
    game = new BrowserWindow({
        width: 1100, height: 800, icon: path.join(__dirname, "../../../artwork/icon.png"), minWidth: 360, minHeight: 540,
        backgroundColor: "#193745", title:"Featherman", autoHideMenuBar:true,
        fullscreen: process.argv.includes("--fullscreen") || !!process.env.SteamGameId,
        webPreferences: {sandbox:true, contextIsolation:true, nodeIntegration:false}
    });
    game.removeMenu();
    game.webContents.setWindowOpenHandler(() => ({action:"deny"}));
    game.webContents.on("will-navigate", event => event.preventDefault());
    game.webContents.on("before-input-event", (event, key) => {
        if (key.type === "keyDown" && key.key === "F11") {
            event.preventDefault();
            game.setFullScreen(!game.isFullScreen());
        }
    });
    game.loadURL(origin + "index.html");
});
app.on("window-all-closed", () => app.quit());
