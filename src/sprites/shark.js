var Shark = cc.Sprite.extend({
    ctor: function (world) {
        this._super();
        this._ccs = ccs.load(res.Shark_json);
        this.addChild(this._ccs.node);
        this.timeline = this._ccs.action;
        this.runAction(this.timeline);
        this.space = world.space;
        this.world = world;
        this.world._map.addChild(this, 50);
        this.setCascadeOpacityEnabled(true);
        this.setScale(0.8);
        this.baseMass = 1;
        this.damping = this.baseDamping;
        this.body = new cp.Body(50, 10);
        this.body.p = cc.p(-100,-100);
        this.shape = cp.CircleShape(this.body, 3, cp.v(0,0));
        this.shape.setCollisionType(FM.TAGS.ENEMY);
        this.shape.group = 0;
        this.shape.setSensor(true);
        this.space.addBody(this.body);
        this.space.addShape(this.shape);
        this.scheduleUpdate();
        this.speed = 10;
        this.range = 1400;
        this.reposition();
        
        
    },
    
  	update: function (dt) {
  		this.setPosition(this.body.p);
  		if (cc.pDistance(this.body.p, this.world.bird.body.p) > this.range && !this.world.bird.currentAreas["breeding"]) {
  			this.reposition();
  		}
      cc.log(cc.pDistance(this.body.p, this.world.bird.body.p));
  	},
    
  	reposition: function () {
  		this.body.resetForces();
  		this.body.v = cp.vzero;
  		var birdPos = this.world.bird.body.p;
  		var newPos = cc.pAdd(birdPos, cc.pMult(cc.pNormalize(cc.p(cc.randomMinus1To1(),cc.randomMinus1To1())), 1000 + cc.random0To1()*100));	
  		var birdDirection = cc.pSub(birdPos,newPos);
  		this.body.p = newPos;
  		this.setPosition(newPos);
  		var popAction = cc.fadeIn(0.3);
  		this.runAction(popAction);
  		this.body.applyForce(cc.pMult(birdDirection, this.speed+this.speed*cc.randomMinus1To1()*0.1), cp.vzero);
      this.setRotation((180-cc.radiansToDegrees(cc.pToAngle(this.body.getForce())))%360);
      this.timeline.play('sharkswim',true);
  	},
    
    attack: function () {
        this.setRotation(0);
        this.body.resetForces();
        this.body.v = cp.vzero;
        this.timeline.play("sharkbite",false);
        this.timeline.setLastFrameCallFunc(function () {
          this.reposition();
          this.timeline.clearLastFrameCallFunc();
        }.bind(this));
        
    }
});