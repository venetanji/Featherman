var Seasons = cc.Node.extend({
	ctor: function (world) {
		this.snowSystems = []
		this._super();
		this.world = world;
			
		this.winter = new cc.Node();
		this.winterBaseLayer = new cc.LayerColor(cc.color(255,255,255,127),this.world.mapWidthPx, this.world.mapHeightPx);
		this.winter.addChild(this.winterBaseLayer, 7000);
		this.addChild(this.winter);
		
		var tilesCount = this.world.mapWidthPx / 512;
		
		for (var i = 0; i < tilesCount; i++) {
			var tile = new cc.Sprite(res.Winter_tile);
			tile.setAnchorPoint(0,0);
			tile.setPosition(i*512,-512);			
			this.winter.addChild(tile,7000);
			
		}
		
		for (var i = 0; i < 3; i++) {
			var tilesnow = new cc.ParticleSystem(res.Snow_plist);
			tilesnow.setPositionType(cc.ParticleSystem.TYPE_RELATIVE);
			tilesnow.setAnchorPoint(0.5,0);
			tilesnow.setPosition(i*512, 256);
			this.snowSystems.push(tilesnow);
			this.winter.addChild(tilesnow,6000);
		}
		
		this.offset = this.world.mapHeightPx/2-128;
	
		this.winterBody = new cp.Body(1,1);
		this.winterBody.p = cp.v(this.world.mapWidthPx/2,this.world.mapHeightPx*.5+FM.SEASON_GRACE);
		this.winterShape = new cp.BoxShape(this.winterBody, this.world.mapWidthPx, this.world.mapHeightPx);
		this.winterShape.setCollisionType(FM.TAGS.WINTER);
		this.winterShape.setSensor(true);
		this.winterShape.group = 0;
		this.world.space.addBody(this.winterBody);
		this.world.space.addShape(this.winterShape);
		this.world._map.addChild(this, 8000)
		
		this.scheduleUpdate();
		
	},
	
	updateSnow: function () {
		var x = this.world.bird.body.p.x;
		var diff = x - this.snowSystems[1].x;
		if (diff > 256) { // bird going right
			this.snowSystems[0].x += 1536;
			this.snowSystems = [this.snowSystems[1],this.snowSystems[2],this.snowSystems[0]];
		} else if (diff < -256) { //bird going left
			this.snowSystems[2].x -= 1536;
			this.snowSystems = [this.snowSystems[2],this.snowSystems[0],this.snowSystems[1]];
		}
	},
	
	pause: function () {
		this._super();
		this.winterBody.setVel(cp.vzero);
	},

	update: function (dt) {
		if (this.waitForLesson) return;
		this.winter.setPositionY(this.winterBody.p.y - this.offset);		
		
		// Waiting safely at the winter store after a hatch shortens downtime.
		var resting = FM.HATCHED && this.world.bird.isLanded() && this.world.bird.currentArea("store");
		var speed = resting ? this.world.mapHeightPx / 4 : FM.SEASON_SPEED;
		//winter moves down
		if (FM.SEASON == 0 && this.winterBody.p.y > FM.SEASON_GRACE+(this.world.mapHeightPx/2)) {
			this.winterBody.setVel(cp.v(0,-speed));
		} else if (FM.SEASON == 0) {   // winter reached the bottom
			FM.SEASON = 1;
			FM.SEASONS_PASSED++;
			FM.STICKS = 0;
			FM.HATCHED = false;
			var event = new cc.EventCustom("max_winter");			
			var seasonEvent = new cc.EventCustom("season_end");
			cc.eventManager.dispatchEvent(event);
			cc.eventManager.dispatchEvent(seasonEvent);  
		}
	
		//winter moves up
		if (FM.SEASON == 1 && this.winterBody.p.y < FM.SEASON_GRACE+(this.world.mapHeightPx*1.7) ) {
			this.winterBody.setVel(cp.v(0,speed));

		} else if (FM.SEASON == 1){  // winter reached the top
			this.winterBody.setVel(cp.vzero);
			FM.SEASON = 0; 
			FM.SEASONS_PASSED++;
			var event = new cc.EventCustom("min_winter");
			var seasonEvent = new cc.EventCustom("season_end");
			cc.eventManager.dispatchEvent(event);
			cc.eventManager.dispatchEvent(seasonEvent);
		}
		
		this.updateSnow()
	}
});