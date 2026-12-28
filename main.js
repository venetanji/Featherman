cc.game.onStart = function () {
    cc.view.enableRetina(true);
    cc.view.adjustViewPort(true);
    cc.view.setDesignResolutionSize(800, 1280, cc.ResolutionPolicy.SHOW_ALL);
    cc.view.resizeWithBrowserSize(true);
    // Keep the Studio exports intact. CSS maps their font names to bundled Nunito.
    cc.loader.register(['ttf'], {
        load: function (realUrl, url, res, done) { done(null, true); }
    });
    cc.LoaderScene.preload(g_resources, function () {
        Controls.init();
        cc.director.runScene(new IntroScene());
    }, this);
};
cc.game.run();
