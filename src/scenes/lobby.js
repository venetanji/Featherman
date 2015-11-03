var LobbyLayer = cc.Layer.extend({
	ctor:function () {
		this._super();
    cc.log('Loading intro')
		this._ccs = ccs.load(res.Lobby_json);
    cc.log('Loading level select')
    cc.textureCache.addImageAsync(res.Loading_png);
		this.levelSelect = ccs.load(res.LevelSelect_json).node;
		this.levelSelect.setVisible(false);
		this.levelSelect.setPosition(cc.visibleRect.center);
		this.addChild(this._ccs.node);		
		this.runAction(this._ccs.action);
		this.addChild(this.levelSelect, 20);
		this._ccs.action.gotoFrameAndPlay(0,false);
		var levelUi = this.levelSelect.getChildByName("Sprite_1");
		this.shadeLayer = cc.LayerColor(cc.color(0,0,0,0));
		this.addChild(this.shadeLayer,10);
		
		this.infoPage = ccs.load(res.InfoPage_json).node;
		this.infoPage.setVisible(false);
		this.infoPage.getChildByName("people").getChildByName('logo_hagao_1').setAnchorPoint(0.5,0.5);
		this.infoPage.setPosition(cc.visibleRect.center.x, cc.visibleRect.center.y+75 );
		this.addChild(this.infoPage, 30);
		
		this.settingPop = ccs.load(res.SettingPop_json).node;
		this.settingPop.setPosition(cc.visibleRect.center);
		this.settingPop.setVisible(false);
		
		MusicToggle(this.settingPop.getChildByName("Sprite_1"));
		
		this.addChild(this.settingPop, 30);
		
		levelUi.getChildByName("close").addTouchEventListener(this.hideLevelSelect, this);
		this.settingPop.getChildByName("Sprite_1").getChildByName('close').addTouchEventListener(this.hideSettings, this);
		this.infoPage.getChildByName("people").getChildByName('back').setPosition(this.infoPage.getChildByName("people").convertToNodeSpace(cc.visibleRect.topLeft));
		this.infoPage.getChildByName("people").getChildByName('back').addTouchEventListener(this.hideInfo, this);
		this.infoPage.getChildByName("people").getChildByName('support').addTouchEventListener(function () {
			if(cc.sys.os == cc.sys.OS_ANDROID){
				jsb.reflection.callStaticMethod("org/cocos2dx/javascript/AppActivity", "openUrl", "(Ljava/lang/String;)V", "https://www.indiegogo.com/projects/featherman-game-for-mobile#/story");
			}else if(cc.sys.os == cc.sys.OS_IOS || cc.sys.os == cc.sys.OS_OSX){
				jsb.reflection.callStaticMethod("NativeOcClass","openWebView:","https://www.indiegogo.com/projects/featherman-game-for-mobile#/story");
			}
		});

		
		this._ccs.node.getChildByName("tutorial").addTouchEventListener(this.loadChapter, this);
		levelUi.getChildByName("aviator").addTouchEventListener(this.loadChapter, this);
		levelUi.getChildByName("juvenile").addTouchEventListener(this.loadChapter, this);
		levelUi.getChildByName("hatching").addTouchEventListener(this.loadChapter, this);
		
		var settings = this._ccs.node.getChildByName("setting");
		settings.setPosition(cc.visibleRect.bottomLeft);
		settings.addTouchEventListener(this.showSettings, this);
		
		var info = this._ccs.node.getChildByName("info");
		info.setPosition(cc.visibleRect.bottomRight);
		info.addTouchEventListener(this.showInfo, this);
		
		this._ccs.node.getChildByName("arcade").addTouchEventListener(this.showLevelSelect, this);
		
		if (FM.MUSIC){cc.audioEngine.playMusic(res.Sunday_mp3, true)};
		return true;
	},
	
	dialogOpen: function () {
		return this.infoPage.isVisible() || this.settingPop.isVisible()
	},
	
	showInfo: function (button, event) {
		if (event != 0 || this.dialogOpen()) {return}
		this.shadeLayer.runAction(cc.fadeTo(0.2,220));
		this.infoPage.setScale(0.01);
		this.infoPage.setVisible(true);
		this.infoPage.runAction(cc.scaleTo(0.2,1));
	},

	hideInfo: function (button, event) {
		if (event != 0) {return}
		this.resume();
		this.shadeLayer.runAction(cc.fadeTo(0.2,0));
		this.infoPage.runAction(cc.scaleTo(0.2,0.01));
		this.infoPage.setVisible(false);
	},
	
	showSettings: function (button, event) {
		if (event != 0 || this.dialogOpen()) {return}
		this.shadeLayer.runAction(cc.fadeTo(0.2,180));
		this.settingPop.setScale(0.01);
		this.settingPop.setVisible(true);
		this.settingPop.runAction(cc.scaleTo(0.2,1));
	},
	
	hideSettings: function (button, event) {
		if (event != 0) {return}
		this.shadeLayer.runAction(cc.fadeTo(0.2,0));
		this.settingPop.runAction(cc.scaleTo(0.2,0.01));
		this.settingPop.setVisible(false);
	},
	
	showLevelSelect: function (button, event) {
		if (event != 0 || this.dialogOpen()) {return}
		this.shadeLayer.runAction(cc.fadeTo(0.2,180));
		this.levelSelect.setScale(0.01);
		this.levelSelect.setVisible(true);
		this.levelSelect.runAction(cc.scaleTo(0.2,1));
	},
	
	hideLevelSelect: function (button, event) {
		if (event != 0) {return}
		this.shadeLayer.runAction(cc.fadeTo(0.2,0));
		this.levelSelect.runAction(cc.scaleTo(0.2,0.01));
		this.levelSelect.setVisible(false);
	},

	loadChapter: function (button, event) {
		if (event != 0 || this.dialogOpen()) {return}
		switch (button.getName()) {
		case "tutorial":
			FM.CURRENT_CHAPTER = FM.CHAPTERS[0];
			break;
		case "aviator":
			FM.CURRENT_CHAPTER = FM.CHAPTERS[3];
			break;
		case "juvenile":
			FM.CURRENT_CHAPTER = FM.CHAPTERS[2];
			break;
		case "hatching":
			FM.CURRENT_CHAPTER = FM.CHAPTERS[1];
			break;
		default:
			break;
		}
		var next = new GameScene();
		
		cc.log(button.getUserData());
		var transition = cc.TransitionFade(0.2, next , cc.color(255, 255, 255, 255));
		cc.director.replaceScene(transition);
	}

});



var LobbyScene = cc.Scene.extend({
	onEnter:function () {
		this._super();
		var layer = new LobbyLayer();
		this.addChild(layer);
	}
});