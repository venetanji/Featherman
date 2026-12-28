var Island = cc.Sprite.extend({
	ctor: function (world, position, set, islandShape, terrainCode) {
		this.world = world;
		this.set = set || this.randomSet();
		this.islandShape = islandShape || this.randomIslandShape();
		this.terrainCode = terrainCode || this.randomTerrain();
		this._super(this.setFolder()+"/set"+this.set+"island"+this.islandShape+".png");
		this.setPosition(position);
		this.setAnchorPoint(0,0);
		this.terrain = new cc.Sprite(this.setFolder()+"/set"+this.set+this.terrainCode+".png");
		this.terrain.setAnchorPoint(0,0);
		this.addChild(this.terrain);
		this.world.island
		this.world._map.addChild(this,100);
		//cc.log("set: "+this.set+" terrain: "+this.terrainCode+ " island: "+this.islandShape );
		this.shapeName = "set"+this.set+"island"+this.islandShape;
		this.uniqueName = this.shapeName + cc.rand();
		this.center = cc.p(this.x + this.width/2, this.y + this.height/2);
		this.area = {
				type: "island",
				terrain: FM.ISLAND_TERRAIN_CODE[this.terrainCode],
				name: this.uniqueName,
				pos: this.center
		}
		// create the physics shape
		var body = this.world.sc.createBodyWithName(this.shapeName, this.world.space, this.area, this.getPosition());
		var collectible = new Collectible(FM.COLLECTABLE_TYPES[this.area.terrain],this.center,this.world);
		this.world.collectibles.push(collectible);
		this.world._map.addChild(collectible, 500);                        
	},
	
	setFolder: function () {
		return "#maps/tilesets/island/set"+this.set;
	},
	
	randomSet: function () {
		return Math.ceil(cc.random0To1()*FM.ISLAND_SETS.length);
	},
	
	randomIslandShape: function () {
		return Math.ceil(cc.random0To1()*FM.ISLAND_SETS[this.set-1].ISLANDS);
	},
	
	randomTerrain: function () {
		var codeIdx = Math.ceil(cc.random0To1()*FM.ISLAND_SETS[this.set-1].TERRAINS.length);
		return FM.ISLAND_SETS[this.set-1].TERRAINS[codeIdx-1];
	}
});

Island.generateWorld = function (world) {

	var y = 1800;
	while(y < world.mapHeightPx - 1800) {
		var x = -100;
		while (x < world.mapWidthPx-200) {
			if (cc.random0To1()<0.2) {
				x += cc.random0To1()*200;
				continue;
			}
			var island = new Island(world, cc.p(x, y + cc.randomMinus1To1()*200))
			world.islands.push(island);
			x += cc.random0To1()*400 + island.width;
		}
		y += cc.random0To1()*400 + island.height;
	}

	var randOffset = parseInt(cc.random0To1()*2048);
	
	for (i = 0; i <= world.mapWidthPx/2048 ; i++ ) {
		var breeding  = new cc.Sprite(res.Breeding_png);
		var wintering = new cc.Sprite(res.Wintering_png);
	
		breeding.area = {
				type: "island",
				terrain: "breeding",
				name: "breeding"+i
		}
		
		wintering.area = {
				type: "island",
				terrain: "wintering",
				name: "wintering"+i
		}
		

		
		var xoffset = i*2048 - randOffset;
		
		wintering.setAnchorPoint(0,0);
		breeding.setAnchorPoint(0,1);
		
		wintering.setPosition(xoffset, 0);
		breeding.setPosition(xoffset,world.mapHeightPx);
		
		
		world._map.addChild(wintering, 100);
		world._map.addChild(breeding, 100);
		
		world.sc.createBodyWithName("breeding", world.space, breeding.area, breeding.getPosition());
		world.sc.createBodyWithName("wintering", world.space, wintering.area, wintering.getPosition());
		
	}
	
	world.cliffs = [];
	var x = 0;
	while (x < world.mapWidthPx) {

		var cliffType = Math.ceil(cc.random0To1()*8);
		var cliff = new cc.Sprite(res["Cliff_"+cliffType]);
		var posX = x + cc.random0To1()*200;
		var posY = world.mapHeightPx - 300 - cc.random0To1()*600;
		var pos = cc.p(posX, posY);
		var nestArea = {
				type: "cliff",
				terrain: FM.TERRAIN.BREEDING,
				name: "cliff"+x,
				pos: pos
		}
		var body = world.sc.createBodyWithName("cliff"+cliffType, world.space, nestArea, pos);
		x =  posX + cliff.width + cc.random0To1()*100;
		cliff.setAnchorPoint(world.sc.anchorPointForShape("cliff"+cliffType));
		cliff.setPosition(pos);
		world.cliffs.push(cliff);
		world._map.addChild(cliff, 101);
		
	}
	
	for (var i = 0; i < FM.STICKS_PER_SEASON*(world.mapWidthPx/2048); i++) {
		world.collectibles.push(new Stick(world));
	}
	for (var i = 0; i < FM.COINS_PER_SEASON*(world.mapHeightPx/4096); i++) {
		world.collectibles.push(new Coin(world));
	}
	
	var storePos = cc.p(900,500);
	var storeArea = {
			type: "store",
			terrain: FM.TERRAIN.WINTERING,
			name: "store",
			pos: storePos
	}
	
	world.store = new cc.Sprite("#maps/tilesets/STORE.png");

	world.store.setAnchorPoint(0,0);
	world.store.setPosition(storePos);
	world.storeTarget = cc.pAdd(storePos, cc.p(world.store.width/2, world.store.height/2));
	// The PhysicsEditor STORE polygon covers only the lower left of the sign.
	// Match the entire visible winter stopover.
	var shopBody = new cp.StaticBody();
	shopBody.p = world.storeTarget;
	var shopShape = new cp.BoxShape(shopBody, world.store.width, world.store.height);
	shopShape.setSensor(true);
	shopShape.setCollisionType(FM.TAGS.AREA);
	shopShape.data = storeArea;
	world.space.addStaticShape(shopShape);
	world._map.addChild(world.store, 200);
	
	
}

