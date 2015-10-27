var QuestLayer = cc.Layer.extend({
	messages: [],
	cb: null,
	currentStep: 0,
	lastStep: 0,
	ctor: function (world) {
		this.world = world;
		this._super();
		var _ccs = ccs.load(res.Quest_json);
		this.questLayer = _ccs.node;
		this.questLayer.setAnchorPoint(cc.p(0.5,0));
		this.action = _ccs.action;
		this.messageLabel = this.questLayer.getChildByName("message");
		this.questLayer.runAction(this.action);
		this.questLayer.setPosition(cc.visibleRect.bottom.x, -1300);
		this.grayLayer = new cc.LayerColor(cc.color(0,0,0,0));
		this.addChild(this.questLayer, 7000);
		this.addChild(this.grayLayer, 6999);
		var that = this;
		this.nextListener = cc.EventListener.create({
			event: cc.EventListener.TOUCH_ONE_BY_ONE,
			swallowTouches: true,
			onTouchBegan: this.next.bind(that),
		})
		this.nextListener.setEnabled(false);
		cc.eventManager.addListener(this.nextListener, this);
	},
	
	show: function (messages, cb) {
		this.cb = cb;
		
		this.messages = messages;
		this.currentStep = 0;
		this.lastStep = messages.length;
		this.world.pause();
		FM.GAME_PAUSED = true;
		var action = cc.moveTo(0.5,cc.visibleRect.bottom);
		action.easing(cc.easeIn(1));
		this.questLayer.runAction(cc.sequence(action,cc.callFunc(function() {
			this.grayLayer.runAction(cc.fadeTo(0.1, 150));
			this.nextListener.setEnabled(true);
		},this)));
		this.next();
	},
	
	next: function () {
		this.messageLabel.setOpacity(0);
		if (this.currentStep == this.lastStep) {
			this.nextListener.setEnabled(false);
			this.hide();
			return true;
		}
		this.action.play("wave",false);
		this.messageLabel.setString(this.messages[this.currentStep]);
		this.messageLabel.runAction(cc.fadeIn(0.3));
		this.currentStep++;
		return true;
	},

	hide: function () {
		this.world.resume();
		FM.GAME_PAUSED = false;
		var action = cc.moveTo(0.5,cc.p(cc.visibleRect.bottom.x, -1300));
		action.easing(cc.easeOut(1));
		this.questLayer.runAction(cc.sequence(cc.callFunc(function() {
			this.grayLayer.runAction(cc.fadeTo(0.1, 0));
		},this),action));
		if (this.cb) {this.cb.call()}
	},
	
})
