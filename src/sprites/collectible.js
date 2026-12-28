var Collectible = cc.Sprite.extend({
	collided: true,
	ctor: function (type, spawnpoint, world) {
		var pFrame = cc.spriteFrameCache.getSpriteFrame("spritesheets/collectibles/circle/circle__00000.png");
		this._super(pFrame);
		this.collectibleType = type[Math.floor(type.length*cc.random0To1())];
		this.setPosition(spawnpoint); 
		this.bird = world.bird;
		this.world = world;
		this.width = 90;
		this.height = 100;
		this.setAnchorPoint(cc.p(0.5,0.5));
		this.food = new cc.Sprite(pFrame);
		this.food.setAnchorPoint(cc.p(0.5,0.5));
		this.food.setPosition(cc.p(56,56));
		this.addChild(this.food);
		this.runAction(cc.repeatForever(cc.sequence(cc.scaleTo(0.5,1.2),cc.scaleTo(0.5, 1))));
		this.space = this.world.space;
		this.body = new cp.StaticBody();
		this.body.p = spawnpoint;
		this.shape = new cp.CircleShape(this.body, 50, cp.v(0,0));
		this.shape.group = 0;
		this.shape.setCollisionType(FM.TAGS.COLLECTIBLE);
		this.shape.setSensor(true);
		this.space.addStaticShape(this.shape);

		this.resetListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "season_end",
			callback: this.show.bind(this),
		});
  
		cc.eventManager.addListener(this.resetListener, this);
		this.show();
	},
	
	hide: function () {
		this.collided = true;
		this.setVisible(false);
		this.food.setVisible(false);
		this.stopAllActions();
		this.food.stopAllActions();
	},
	
	show: function () {
		if (cc.random0To1() > 0.4) {this.hide(); return}
		this.stopAllActions();
		this.food.stopAllActions();
		this.setVisible(true);
		this.setScale(1, 1);
		this.collided = false;
		this.runAction(cc.repeatForever(cc.sequence(cc.scaleTo(0.5,1.2),cc.scaleTo(0.5, 1))));
		this.runAction(cc.sequence(
				cc.animate(cc.animationCache.getAnimation("circle")),
				cc.callFunc(this.animateFood, this))
		);
	},
	
	animateFood: function () {
		this.food.setVisible(true);
		this.food.runAction(cc.repeatForever(cc.animate(cc.animationCache.getAnimation(this.collectibleType))));
	},
	
	collect: function (bird) {
		if (this.collided) {return};
		this.collided = true;
		this.runAction(cc.sequence(cc.scaleTo(0.1, 0.1, 0.1),cc.callFunc(this.hide,this)));
		if (FM.SOUND) {cc.audioEngine.playEffect(res.FoodCollection_mp3, false);}
    // var chargeEffect = new cc.ParticleSystem(res.Collect_plist);
    // chargeEffect.setPosition(this.getPosition());
    // this.world._map.addChild(chargeEffect,6000);
		if (this.collectibleType == "feather") {
			FM.FEATHER_COUNT++;
			FM.SCORE += FM.FEATHER_POINTS;
		} else {
			FM.SCORE += FM.COLLECTIBLE_POINTS;
			FM.STAMINA = cc.clampf(FM.STAMINA+(FM.MAXSTAMINA*FM.COLLECTIBLE_STAMINA_RECHARGE), 0, FM.MAXSTAMINA);
		}
	},

});

Collectible.fillCache = function () {

	for ( var animationKey in FM.COLLECTIBLE_ANIMATION) {
		var animFrames = [];
		var str = "";
		for (var i = 0; i <= FM.COLLECTIBLE_ANIMATION[animationKey]; i++) {
			str = "spritesheets/collectibles/"+animationKey+"/"+animationKey+"__000" + (i < 10 ? ("0" + i) : i) + ".png";
			var frame = cc.spriteFrameCache.getSpriteFrame(str);
			animFrames.push(frame);
		}
		var animation = new cc.Animation(animFrames, 0.04);
		cc.animationCache.addAnimation(animation, animationKey);
	}

}