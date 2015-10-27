var Coin = cc.Sprite.extend({
	ctor: function (world) {
		this._super();
		this._ccs = ccs.load(res.Coin_json);
		this.setScale(0.3);
		this.addChild(this._ccs.node);
		this.timeline = this._ccs.action;
		this.runAction(this.timeline);
		this.timeline.play("rotate", true);
		this.world = world;
		this.world._map.addChild(this, 1800);
		this.setCascadeOpacityEnabled(true);
		this.runAction(cc.repeatForever(cc.sequence(cc.jumpBy(2, cc.p(0,0), 15, 3),cc.delayTime(3))));
		this.space = this.world.space;
		this.body = new cp.StaticBody();		
		this.generatePosition();
		this.shape = cp.CircleShape(this.body, 25, cp.v(0,0));
		this.shape.group = 0;
		this.shape.setCollisionType(FM.TAGS.COLLECTIBLE);
		this.shape.setSensor(true);
		this.space.addStaticShape(this.shape);
		
		this.resetListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "successful_hatch",
			callback: this.reset.bind(this),
		});
		cc.eventManager.addListener(this.resetListener, this);
	},

	generatePosition: function () {
		var newX = (this.world.mapWidthPx-200)*cc.random0To1()+100;
		var newY = this.world.mapHeightPx-1500-cc.random0To1()*(this.world.mapHeightPx-3000);
		var newPos = cc.p(newX, newY);
		for (var i = 0; i < this.world.islands.length; i++) {
			if (cc.rectContainsPoint(this.world.islands[i].getBoundingBox(),newPos) ) {
				this.generatePosition();
				return;
			}
		}

		this.setPosition(newPos);
	},

	reset: function () {
		if (!this.collided) {return false};
		this.setScale(0.3);
		this.generatePosition();
		this.show();
	},
	
	setPosition: function (position) {
		this._super(position);
		if(this.shape) {this.space.removeShape(this.shape)};
		this.body.p = position;
		if(this.shape){this.space.addStaticShape(this.shape)};
	},
	
	hide: function () {
		this.collided = true;
		this.setVisible(false);
	},

	show: function () {
		this.setVisible(true);
		this.setOpacity(0);
		this.runAction(cc.fadeIn(0.3));
		this.collided = false;
	},
	
	collect: function () {
		if (this.collided) {return};
		this.collided = true;
		FM.COINS++;
		this.runAction(cc.Sequence(cc.scaleTo(0.1, 0.1, 0.1),cc.callFunc(this.hide,this)));
		if (FM.SOUND) {cc.audioEngine.playEffect(res.CoinCollection_mp3, false);}
		cc.eventManager.dispatchCustomEvent("coin_update");
	},
	
});