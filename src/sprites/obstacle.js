var Obstacle = cc.Sprite.extend({
	range: 2000,
	speed: 30,
	ctor: function (type, world, size) {
		this._super();
		this.size = size;
		this.setMagnitude();
		this.id = world.obstacles.length;
		this.world = world;
		this.space = world.space;
		this._ccs = ccs.load(type);
		this.timeline = this._ccs.action;
		if (this.timeline) {this._ccs.node.runAction(this.timeline);}
		this.addChild(this._ccs.node, 2000);
		this.body = new cp.Body(1, 1);
		this.shape = new cp.CircleShape(this.body, this.size*this.magnitude, cp.v(0,0));
		this.body.p = cc.p(-100,-100);
		this.space.addBody(this.body);
		this.shape.setCollisionType(FM.TAGS.OBSTACLE);
		this.shape.setSensor(true);
		this.shape.group = 0;
		this.space.addShape(this.shape);
		this.world._map.addChild(this,2000);
		this.world.obstacles.push(this);
		this.scheduleUpdate();
		this.reposition();
	},


	update: function (dt) {
		this.setPosition(this.body.p);
		if (cc.pDistance(this.body.p, this.world.bird.body.p) > this.range && !this.world.bird.currentAreas["breeding"]) {
			this.reposition();
		}
	},
	
	setMagnitude: function () {
		this.magnitude = 1+cc.randomMinus1To1()*0.3;
	},
	
	reposition: function () {
		this.body.resetForces();
		this.body.setVel(cp.vzero);
		var birdPos = this.world.bird.body.p;
		var newPos = cc.pAdd(birdPos, cc.pMult(cc.pNormalize(cc.p(cc.randomMinus1To1(),cc.randomMinus1To1())), 500 + cc.random0To1()*1000));	
		var randomDirection = cc.p(cc.randomMinus1To1(),cc.randomMinus1To1());
		this.setScale(0.1);
		this.body.p = newPos;
		this.setPosition(newPos);
		var popAction = cc.scaleTo(0.3,this.magnitude);
		this.runAction(popAction);
		this.body.applyForce(cc.pMult(randomDirection, this.speed+this.speed*cc.randomMinus1To1()*0.1), cp.vzero);
		this.didReposition();
	},
	
	didReposition: function () {
		
	},

	onBirdExit: function (bird) {

	}

});


var Rain = Obstacle.extend({
	ctor: function (world) {
		this._super(res.Rain_json, world, 170);
	},
	
	onBirdEnter: function (bird) {
		this.timeline.play("hit", true);
		bird.modifiers[this.id]= {damping: 0.93};
	},
		
	onBirdExit: function (bird) {
		delete bird.modifiers[this.id];
	}
})


var Typhoon = Obstacle.extend({
	ctor: function (world) {
		this._super(res.Typhoon_json, world, 300);
		
	},

	onBirdEnter: function (bird) {
		this.timeline.play("hit", false);
		if (bird.isLanded() || bird.state === SM.BIRD.HATCHING) return;
		var randomDirection = cc.p(cc.randomMinus1To1(),cc.randomMinus1To1());
		bird.body.applyImpulse(cc.pMult(randomDirection, 1000), cp.vzero);
		FM.STAMINA -= .30*bird.stamina;
		bird.confuse();
	},

})

var Spaceship = Obstacle.extend({
	ctor: function (world) {
		this._super(res.Spaceship_json, world, 200);
		this.timeline.play("fly", true);
	},

	onBirdEnter: function (bird) {
		if (bird.isLanded() || bird.state === SM.BIRD.HATCHING) return;
		this._ccs.node.getChildByName("Particle_1").resetSystem();
		var randomDirection = cc.p(cc.randomMinus1To1(),cc.randomMinus1To1());
		bird.body.applyImpulse(cc.pMult(randomDirection, 1500), cp.vzero);
		FM.STAMINA -= .40*bird.stamina;
		bird.confuse();
	
	},
	
	onBirdExit: function () {
		this._ccs.node.getChildByName("Particle_1").stopSystem();
	}
})

var Airplane = Obstacle.extend({
	ctor: function (world) {
		this.speed = 400;
		this._super(res.Airplane_json, world, 100);
		this.timeline.play("loop", true);
	},
	
	onBirdEnter: function (bird) {
		if (bird.isLanded() || bird.state === SM.BIRD.HATCHING) return;
		var randomDirection = cc.p(cc.randomMinus1To1(),cc.randomMinus1To1());
		bird.body.applyImpulse(cc.pMult(randomDirection, 1000), cp.vzero);
		bird.confuse();
	},
	
	didReposition: function () {
		this.setRotation((90-cc.radiansToDegrees(cc.pToAngle(this.body.f)))%360);
	}
})

var Storm = Obstacle.extend({
	ctor: function (world) {
		this._super(res.Storm_json, world, 170);
	},

	onBirdEnter: function (bird) {
		if (bird.isLanded() || bird.state === SM.BIRD.HATCHING) return;
		this.timeline.play("hit", false);
		var randomDirection = cc.p(cc.randomMinus1To1(),cc.randomMinus1To1());
		bird.body.applyImpulse(cc.pMult(randomDirection, 1500), cp.vzero);
		FM.STAMINA -= .20*bird.stamina;
		bird.confuse();
	},
	
})


