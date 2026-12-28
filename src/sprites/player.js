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
		this.setState(SM.BIRD.SOARING);
	},
	
	update: function (dt) {
		this._super(dt);
		FM.STAMINA = cc.clampf(FM.STAMINA, 0, FM.MAXSTAMINA);
		if (FM.STAMINA > 0 || FM.GAME_PAUSED || !this.isLanded()) return;
		// An exhausted flock on safe ground can still recover naturally.
		if (this.currentArea() && !this.inWinter) return;
		cc.eventManager.dispatchCustomEvent("no_stamina");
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
		this.setState(SM.BIRD.LANDED);
		for (var i = 0; i < FM.CURRENT_CHAPTER.EGGS_PER_BATCH; i++) {
			var npc = new Bird(this.space, cc.pAdd(this.getPosition(), cc.p(80, (i - 1) * 65)), FM.TERRAIN.BREEDING);
			npc.setScale(0.4);
			npc.stamina = 10;
			this.world.addBird(npc);
			npc.land();
			npc.joinBird(this);
			this.flock.push(npc);
			this.updateFlock();
		}
	}

});