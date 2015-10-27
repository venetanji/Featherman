var Player  = Bird.extend({
	terrainStart: FM.TERRAIN.WINTERING,
	ctor: function(space, world) {
		this.world = world;
		this._super(space, FM.CURRENT_CHAPTER.START);
		this.shape.setCollisionType(FM.TAGS.BIRD);
		this.flock = [this];
		
		this.hatchingListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "successful_hatch",
			callback: this.onSuccessfulHatch.bind(this),
		});    
		cc.eventManager.addListener(this.hatchingListener, this);
		
		this.flockListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "flock_join",
			callback: this.onFlockJoin.bind(this),
		});    
		cc.eventManager.addListener(this.flockListener, this);
	},
	
	useFeather: function () {
		FM.FEATHER_COUNT--;
		FM.STAMINA = FM.MAXSTAMINA;
		this.scheduleUpdate();
	},
	
	update: function (dt) {
		this._super(dt);
		FM.STAMINA = cc.clampf(FM.STAMINA, 0, FM.MAXSTAMINA);
//		FM.STAMINA = 0;
//		FM.MAXSTAMINA = 0;
		

		if (FM.STAMINA == 0 ) {
			var stuck = true;
			for (var i = 0; i < this.flock.length; i++) {
				stuck = this.flock[i].isLanded() ? stuck && true : false;
			}
			if (stuck) {
				cc.eventManager.dispatchCustomEvent("no_stamina");
				this.unscheduleUpdate();
			}
		}
		
	},
	
	updateFlock: function () {
		FM.FLOCK = this.flock.length;
		var stamina = 0;
		for (var i = 0; i < this.flock.length; i++) {
			stamina +=  this.flock[i].stamina;
		}
		FM.MAXSTAMINA = stamina;
	},
	
	onFlockJoin: function () {
		this.updateFlock();
	},
	
	isInFlock: function (bird) {
		for (var i = 0; i < this.flock.length; i++) {
			if (this.flock[i] == bird) {
				return true;
			}
		}
		return false;
	},
	
	onSuccessfulHatch: function (event) {
		for (var i = 0; i < FM.CURRENT_CHAPTER.EGGS_PER_BATCH; i++) {
			var npc = new Bird(this.space, cc.pAdd(this.getPosition(), cc.p(80,0)), FM.TERRAIN.BREEDING);
			npc.setScale(0.4);
			npc.stamina = 10;
			this.world.addBird(npc);
			npc.joinBird(this);
			this.flock.push(npc);
			this.updateFlock();
		}
	}

});