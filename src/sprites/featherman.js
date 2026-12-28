var Featherman = cc.Sprite.extend({
    ctor: function (world, position) {
        this._super();
        this._ccs = ccs.load(res.Featherman_json);
        this.moveEffect = new cc.ParticleSystem(res.FMMove_plist);
        this.moveEffect.stopSystem();
        this.addChild(this.moveEffect);
        this.setPosition(position);
        this.addChild(this._ccs.node);
        this.sprinkle = this._ccs.node.getChildByName("sprinkle");
        this.timeline = this._ccs.action;
        this.runAction(this.timeline);
        this.timeline.play("wave", true);
        this.world = world;
        this.world._map.addChild(this, 950);
        this.setCascadeOpacityEnabled(true);
        this.activate();
    },
    
    seekAttention: function () {
    	return cc.repeatForever(cc.sequence(
    			cc.callFunc(this.sprinkleUp,this),
    			cc.jumpBy(0.5, cc.p(0,0), 15, 3),
    			cc.delayTime(5)));
    },
    
    sprinkleUp: function () {
    	this.sprinkle.resetSystem();
    },
    
    activate: function () {
    	this.isSeekingAttention = true;
    	this.moveEffect.stopSystem();
    	this.currentAction = this.seekAttention()
    	this.runAction(this.currentAction);
    },
    
    deactivate: function () {
    	if (!this.isSeekingAttention) {return}
    	this.isSeekingAttention = false;
    	this.stopAction(this.currentAction);
    },

    teleport: function (position) {
    	this.deactivate();
    	this.sprinkle.stopSystem();
    	this.moveEffect.resetSystem();
        var sequence = cc.sequence(cc.fadeOut(.5),cc.moveTo(1,position), cc.fadeIn(1),cc.callFunc(this.activate.bind(this), this));
        this.runAction(sequence);
    },

    disappear: function () {
        this.runAction(cc.fadeOut(0.5));
    }
});