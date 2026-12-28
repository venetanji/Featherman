var Nest = cc.Sprite.extend({
	ctor: function (world) {
		this._super("#spritesheets/nest/nestfront.png");
		this.world = world;
		this.bird = world.bird;
		this.setScale(0.35);

		this.world._map.addChild(this, 2000);
		this.setVisible(false);
		
		var that = this;
		this.resetListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "max_winter",
			callback: this.reset.bind(that),
		});    
		cc.eventManager.addListener(this.resetListener, this);
		
		this.setupListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "bird_cliff_land",
			callback: this.setup.bind(that),
		});    
		cc.eventManager.addListener(this.setupListener, this);
		
		this.hideListener = cc.EventListener.create({
			event: cc.EventListener.CUSTOM,
			eventName: "exit_area",
			callback: this.hide.bind(that),
		});    
		cc.eventManager.addListener(this.hideListener, this);
		
	},
	
	setup: function (event) {
		var data = event.getUserData();
		if (FM.HATCHED || FM.STICKS < FM.STICKS_FOR_NEST || data.bird !== this.bird) return;
		this.area = data.area;

		FM.HAS_NEST = true;
		this.setPosition(cc.p(data.area.pos));
		this.setVisible(true);
		data.bird.hatch();
		cc.eventManager.dispatchCustomEvent('hatching');
		if (FM.SOUND) {cc.audioEngine.playEffect(res.Nest_mp3, false);}
	},
	
	reset: function () {

		FM.HAS_NEST = false;
		this.setVisible(false);
	},
	
	hide: function (event) {
		var data = event.getUserData();
		if (data.bird !== this.bird || data.area !== this.area) return;
		cc.eventManager.dispatchCustomEvent('hatching_exit');
	},
	
})