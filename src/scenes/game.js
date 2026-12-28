var GameScene = cc.Scene.extend({
    onEnter: function () {
        this._super();
        var loading = ccs.load(res.Loading_json);
        var background = new cc.LayerColor(cc.hexToColor("ede5da"));
        this.addChild(background, 10000);
        loading.node.setPosition(cc.visibleRect.center);
        background.addChild(loading.node);
        loading.node.runAction(loading.action);
        loading.action.setLastFrameCallFunc(function () {
            loading.action.clearLastFrameCallFunc();
            background.removeFromParent();
            // The browser preloader has resolved all atlases and shape data.
            cc.spriteFrameCache.addSpriteFrames(res.Nest_plist);
            cc.spriteFrameCache.addSpriteFrames(res.Collectible_plist);
            this.gameLayer = new WorldMapLayer();
            this.addChild(this.gameLayer, 1000);
            this.uiLayer = new UILayer(this.gameLayer);
            this.addChild(this.uiLayer, 2000);
            this.script = new Script(this);
        }.bind(this));
        loading.action.gotoFrameAndPlay(0, 40, 0, false);
    },

    onExit: function () {
        if (this.script) this.script.removeAllListeners();
        this._super();
    }
});
