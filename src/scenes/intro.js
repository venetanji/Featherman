var IntroLayer = cc.Layer.extend({
	sprite:null,
	ctor:function () {
		this._super();
		this._ccs = ccs.load(res.Intro_json);
		this.addChild(this._ccs.node);		
		this.runAction(this._ccs.action);
		this._ccs.action.setLastFrameCallFunc(function () {
			this._ccs.action.clearLastFrameCallFunc();
			var next = new LobbyScene();
			var transition = new cc.TransitionFade(0.2, next , cc.color(255, 255, 255, 255));
			cc.director.runScene(transition);
			
		}.bind(this))
	},
	onEnterTransitionDidFinish: function () {
		this._ccs.action.gotoFrameAndPlay(0,false);
	}

});

var IntroScene = cc.Scene.extend({
	ctor: function() {
		this._super();
		this.introLayer = new IntroLayer();
		this.addChild(this.introLayer);
	}
});