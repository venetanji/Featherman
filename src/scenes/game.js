var GameScene = cc.Scene.extend({
	
	onEnter: function () {
		this._super();
		var _ccs = ccs.load(res.Loading_json);
		this.bg = new cc.LayerColor(cc.hexToColor("ede5da"));
		
		this.loading = _ccs.node;
		this.loading.setPosition(cc.visibleRect.center);
		this.loadingTimeline = _ccs.action;
		this.loadingTimeline.setTimeSpeed(0.3);
		this.loading.runAction(this.loadingTimeline);
		this.loadingEndFrame = 40;
		this.addChild(this.bg,10000);	
		this.bg.addChild(this.loading);
		this.spritesheets = ["Collectible_png","Nest_png","BirdSheet_png","InGameUi_png","Islands_png"];
		this.loadingPercent = 0;
		this.scheduleUpdate();
		this.scheduleOnce(this.startLoading,0.3);
		
	},
	
	onExit: function () {
		this.script.removeAllListeners();
		this._super();
	},

	startLoading: function () {		
		for (var i = 0; i < this.spritesheets.length; i++) {
			cc.textureCache.addImageAsync(res[this.spritesheets[i]],this.incrementLoading, this);
		}
	},	
	
	incrementLoading: function () {
		this.loadingPercent += 50/this.spritesheets.length
	},
	
	update: function () {
		var currentFrame = this.loadingTimeline.getCurrentFrame() || 0;
		var loadedFrame = Math.ceil(this.loadingPercent*this.loadingEndFrame/100);
		if (currentFrame < loadedFrame ) {
			if (this.loadingTimeline.isPlaying()) {return}
			this.loadingTimeline.gotoFrameAndPlay(0,loadedFrame,currentFrame,false);
		} else {
			this.loadingTimeline.gotoFrameAndPause(loadedFrame);
		} 
		
		
		switch (this.loadingPercent) {
		case 50:
			cc.async.series([this.loadGameLayer.bind(this), this.loadUiLayer.bind(this), this.loadScript.bind(this)])
			break;
		case 100:
			this.unscheduleUpdate();
			this.loadingTimeline.gotoFrameAndPlay(0,loadedFrame,currentFrame,false);
			this.loadingTimeline.setLastFrameCallFunc(function () {
				this.startGame();
			}.bind(this))
			break;
		}
	},
	
	loadUiLayer: function (next) {
		cc.log("Loading Ui...");
    this.uiLayer = new UILayer(this.gameLayer);
		this.addChild(this.uiLayer, 2000);
    cc.log("Ui Loaded");
		this.loadingPercent += 15;
		next();
	},
	
	loadScript: function (next) {
		this.script = new Script(this);		
		this.loadingPercent += 15;
		next();
	},
	
	loadGameLayer: function (next) {
    cc.log("Loading GameLayer...");
		cc.spriteFrameCache.addSpriteFrames(res.Nest_plist);
		cc.spriteFrameCache.addSpriteFrames(res.Collectible_plist);
		
		this.gameLayer = new WorldMapLayer();
		this.gameLayer.pause();
		this.addChild(this.gameLayer,1000);
		this.loadingPercent += 20;
    cc.log("GameLayer Loaded");
		next();
	},
	
	startGame: function () {
		this.bg.runAction(cc.FadeTo(0.2,0));
		this.bg.removeFromParent();
		this.gameLayer.resume();
	}
    
});

