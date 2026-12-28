var Stick = cc.Sprite.extend({
	collided: false,
	ctor: function (world) {
		this.world = world;
		this.bird = world.bird;
		var rand = Math.ceil(cc.random0To1()*3);
		this._super("#spritesheets/nest/sticks"+rand+".png");
		
		this.world._map.addChild(this, 200);

		this.space = this.world.space;
		this.body = new cp.StaticBody();
		this.generatePosition();
		this.body.p = this.getPosition();
		this.shape = new cp.CircleShape(this.body, 50, cp.v(0,0));
		this.shape.group = 0;
		this.shape.setCollisionType(FM.TAGS.COLLECTIBLE);
		this.shape.setSensor(true);
		//this.space.addBody(this.body);
		this.space.addStaticShape(this.shape);
		
		this.scheduleUpdate();
		
		var that = this;
		this.resetListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "max_winter",
			callback: this.reset.bind(that),
		});

		cc.eventManager.addListener(this.resetListener, this);
	},

	generatePosition: function () {
		var newX = (this.world.mapWidthPx-200)*cc.random0To1()+100;
		var newY = this.world.mapHeightPx-200-cc.random0To1()*600;
		var newPos = cc.p(newX, newY);
		for (var i = 0; i < this.world.cliffs.length; i++) {
			if (cc.rectContainsPoint(this.world.cliffs[i].getBoundingBox(),newPos) ) {
				this.generatePosition();
				return;
			}
		}

		this.place(newPos);
	},
	
	place: function (position) {
		this.setPosition(position);
		if(this.shape) {this.space.removeShape(this.shape)};
		this.body.p = position;
		if(this.shape){this.space.addStaticShape(this.shape)};
	},
	
	reset: function () {
		this.setScale(1, 1);
		this.generatePosition();
		this.setVisible(true);
		this.collided = false;
	},
	
	hide: function () {
		this.collided = true;
		this.setVisible(false);
	},
	
	collect: function (bird) {
		if (!this.collided && !FM.HATCHED && FM.STICKS < FM.STICKS_FOR_NEST) {
			FM.STICKS++;
			FM.SCORE += FM.STICK_POINTS;
			if (FM.SOUND) {cc.audioEngine.playEffect(res.FoodCollection_mp3, false);}
			this.collided = true;
			this.runAction(cc.sequence(cc.scaleTo(0.1, 0.1, 0.1),cc.callFunc(this.hide,this)));
			if (FM.STICKS == 3) {
				cc.eventManager.dispatchCustomEvent("sticks_collected");
			}
		};
	}
})